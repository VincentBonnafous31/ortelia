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

use std::collections::BTreeSet;

use ortelia_config::CheckedChannel;
use ortelia_model::store::{ObjectId, Store};

use crate::layout::{ViewNode, WindowLayout};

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
    /// The object received whose list the sender shows, if it shows one: without object selected,
    /// the views of the same list keep it. Set when the event is delivered.
    pub(crate) list_of: Option<ObjectId>,
}

impl Event {
    /// A `Select` of `objects`.
    pub fn select(objects: Vec<ObjectId>) -> Event {
        Event {
            kind: EventKind::Select,
            objects,
            list_of: None,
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

/// Sends `obj`, the object of a row that the form of the view `source` opens, on its channel; then
/// this form shows it too, if it receives this channel and has a form for it: unlike a table or a
/// tree, whose selection is already what it sends.
pub(crate) fn open(
    layout: &mut WindowLayout,
    broker: &Broker,
    store: &Store,
    source: &str,
    obj: ObjectId,
) {
    let event = Event::select(vec![obj]);
    publish(layout, broker, store, source, &event);
    let channel = broker.sent_by(source);
    if channel.is_some_and(|channel| channel.receivers.iter().any(|r| r == source)) {
        layout.receive(source, &event, store);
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
    let sender = source.and_then(|source| layout.view(source));
    let event = &Event {
        list_of: sender.and_then(ViewNode::list_of),
        ..event.clone()
    };
    let mut showing = Vec::new();
    for receiver in &channel.receivers {
        if Some(receiver.as_str()) == source {
            continue;
        }
        if layout.receive(receiver, event, store) {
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
    let receivers = broker.channels.iter().flat_map(|c| &c.receivers);
    // Once each, even those of several channels.
    let receivers: BTreeSet<&str> = receivers.map(String::as_str).collect();
    for id in receivers {
        layout.receive(id, event, store);
    }
}

/// Gives the selection of its channel to each table or chart that shows the list of an object
/// received and has none: a view just added, or whose data changed. No event is kept: the selection
/// is that of the first widget that has one, among those that send on the channel.
pub(crate) fn deliver_starts(layout: &mut WindowLayout, broker: &Broker, store: &Store) {
    for channel in &broker.channels {
        for receiver in &channel.receivers {
            if !(layout.view(receiver)).is_some_and(ViewNode::waits_for_start) {
                continue;
            }
            let event = (channel.senders.iter().filter(|sender| *sender != receiver))
                .filter_map(|sender| layout.view(sender)?.selection_event(store))
                .find(|event| !event.objects.is_empty());
            if let Some(event) = event {
                layout.receive(receiver, &event, store);
            }
        }
    }
}

#[cfg(test)]
mod tests;
