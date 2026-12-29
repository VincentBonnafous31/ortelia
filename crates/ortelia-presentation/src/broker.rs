//! The broker of the events between widgets: a widget sends an event on a channel, and the
//! widgets that receive this channel get it. No widget knows the others: `app.json` declares
//! the channels and, for each widget, the channel on which it sends and those it receives.
//!
//! The broker keeps nothing: it routes. There are no observers either: the presentation delivers
//! each event while it applies the intent (or the revision of the document) that produced it,
//! by a call to the widgets it owns. In Java, it would be a synchronous event bus whose
//! subscribers come from the configuration, not from calls to `addListener`.
//!
//! A widget that applies an event it received sends none: `receive` only tells whether it shows
//! one of the objects. So there is no loop between two widgets that send and receive the same
//! channel, and no "notifications suspended" flag.

use ortelia_config::CheckedChannel;
use ortelia_model::store::{ObjectId, Store};

use crate::layout::WindowLayout;

/// What an event says. Only `Select` for now; `CenterOn` and `ZoomTo` will come with the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// The whole selection of the widget that sends it; no object: nothing selected.
    Select,
}

/// An event between widgets: its kind, and the objects it is about, without duplicate. It does
/// not name its source: a widget that receives need not know who sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub kind: EventKind,
    pub objects: Vec<ObjectId>,
}

impl Event {
    /// A `Select` of `objects`.
    pub fn select(objects: Vec<ObjectId>) -> Event {
        Event {
            kind: EventKind::Select,
            objects,
        }
    }
}

/// The routes of the events: for each channel, the widgets that send on it and those that
/// receive it, by the identifier of their view. Built once, at the opening.
#[derive(Debug)]
pub(crate) struct Broker {
    channels: Vec<CheckedChannel>,
}

impl Broker {
    pub(crate) fn new(channels: &[CheckedChannel]) -> Broker {
        Broker {
            channels: channels.to_vec(),
        }
    }

    /// The channel on which the widget of the view `view` sends, if any. A linear search: a few
    /// channels, once per event.
    pub(crate) fn sent_by(&self, view: &str) -> Option<&CheckedChannel> {
        self.channels
            .iter()
            .find(|channel| channel.senders.iter().any(|s| s == view))
    }

    /// The channel `id`, for the tests that deliver events no widget produces.
    #[cfg(test)]
    pub(crate) fn channel(&self, id: &str) -> Option<&CheckedChannel> {
        self.channels.iter().find(|channel| channel.id == id)
    }
}

/// Delivers `event`, sent by the widget of the view `source`, to the widgets that receive its
/// channel; then the tab stacks that follow the selection show the tab of its objects. Without
/// channel, the event stops there: its selection concerns only its widget.
pub(crate) fn publish(
    layout: &mut WindowLayout,
    broker: &Broker,
    store: &Store,
    source: &str,
    event: &Event,
) {
    if let Some(channel) = broker.sent_by(source) {
        let showing = deliver(layout, store, channel, Some(source), event);
        layout.show_selected(&showing, source, store);
    }
}

/// Delivers `event` to each widget that receives `channel`, in the order of the window, except
/// to the widget of the view `source`. Gives the views that show one of its objects.
pub(crate) fn deliver<'a>(
    layout: &mut WindowLayout,
    store: &Store,
    channel: &'a CheckedChannel,
    source: Option<&str>,
    event: &Event,
) -> Vec<&'a str> {
    // No identifier of object, no value of data in the log: counts only.
    tracing::debug!(
        channel = %channel.id,
        source = %source.unwrap_or("-"),
        kind = ?event.kind,
        objects = event.objects.len(),
        "event sent"
    );
    let mut showing = Vec::new();
    for receiver in &channel.receivers {
        if Some(receiver.as_str()) == source {
            continue;
        }
        if let Some(view) = layout.view_mut(receiver)
            && view.receive(event, store)
        {
            showing.push(receiver.as_str());
        }
    }
    showing
}

/// Delivers `event`, which no widget sent, once to each widget that receives a channel.
pub(crate) fn deliver_to_all(
    layout: &mut WindowLayout,
    broker: &Broker,
    store: &Store,
    event: &Event,
) {
    tracing::debug!(
        kind = ?event.kind,
        objects = event.objects.len(),
        "event sent to every receiver"
    );
    for view in layout.views_mut() {
        let id = view.id();
        let receives = |channel: &CheckedChannel| channel.receivers.iter().any(|r| r == id);
        if broker.channels.iter().any(receives) {
            view.receive(event, store);
        }
    }
}

#[cfg(test)]
mod tests;
