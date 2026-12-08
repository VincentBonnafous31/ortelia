//! The file chooser dialog of the system, for the file requests of the presentation
//! ([`ortelia_presentation::FileRequest`]): opened once per request, without blocking the
//! window, its answer given back as [`Intent::FileChosen`].
//!
//! The dialog is behind a trait, so that the tests replace it (in Java: an interface injected
//! into the application). [`RfdChooser`] opens the real dialog by `rfd`: the dialog is built on
//! the thread of the window, attached to it, and its future is awaited on a thread of its own,
//! which sends the answer by a channel and wakes the window up. On Linux, without a desktop
//! portal nor `zenity`, no dialog opens and the answer is a cancellation.

use std::path::PathBuf;
use std::sync::mpsc;

use ortelia_presentation::{FileMode, FileRequest, Intent};

/// The answer of a dialog: the identifier of its request, and the path chosen, `None` if the
/// dialog was cancelled.
pub(crate) type Answer = (u64, Option<PathBuf>);

/// A file chooser dialog.
pub(crate) trait FileChooser {
    /// Starts the dialog of `request`, without blocking.
    fn start(&mut self, request: &FileRequest, frame: &eframe::Frame, ctx: &egui::Context);
    /// The answer of a dialog started, once it came.
    fn poll(&mut self) -> Option<Answer>;
}

/// The dialog of the system, by `rfd`.
#[derive(Debug)]
pub(crate) struct RfdChooser {
    sender: mpsc::Sender<Answer>,
    receiver: mpsc::Receiver<Answer>,
}

impl Default for RfdChooser {
    fn default() -> Self {
        let (sender, receiver) = mpsc::channel();
        RfdChooser { sender, receiver }
    }
}

impl FileChooser for RfdChooser {
    fn start(&mut self, request: &FileRequest, frame: &eframe::Frame, ctx: &egui::Context) {
        let mut dialog = rfd::AsyncFileDialog::new()
            .add_filter(request.filter_name.as_str(), &request.extensions)
            // Attached to the window: modal on Windows, above it on Linux.
            .set_directory(&request.folder)
            .set_parent(frame);
        if let Some(name) = &request.file_name {
            dialog = dialog.set_file_name(name.as_str());
        }
        // A path and a mode, never data of the user.
        tracing::info!(
            mode = ?request.mode,
            folder = ?request.folder,
            "file dialog opened"
        );
        // Created here, on the thread of the window, and awaited on another one: the case that
        // the trial checked in the sources of rfd 0.18.
        let future: std::pin::Pin<Box<dyn Future<Output = Option<rfd::FileHandle>> + Send>> =
            match request.mode {
                FileMode::Open => Box::pin(dialog.pick_file()),
                FileMode::Save => Box::pin(dialog.save_file()),
            };
        let id = request.id;
        let sender = self.sender.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let path = pollster::block_on(future).map(|handle| handle.path().to_owned());
            // The window may be closed already: the answer is then lost, as it should.
            let _ = sender.send((id, path));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) -> Option<Answer> {
        self.receiver.try_recv().ok()
    }
}

/// The dialogs of the requests, for the application: each request started once, whatever the
/// time its answer takes.
pub(crate) struct Dialogs {
    chooser: Box<dyn FileChooser>,
    /// The identifier of the last request started.
    started: Option<u64>,
}

impl Dialogs {
    pub(crate) fn new(chooser: Box<dyn FileChooser>) -> Dialogs {
        Dialogs {
            chooser,
            started: None,
        }
    }

    /// Starts the dialog of `request` if it was not started yet.
    pub(crate) fn start(
        &mut self,
        request: Option<&FileRequest>,
        frame: &eframe::Frame,
        ctx: &egui::Context,
    ) {
        if let Some(request) = request
            && self.started != Some(request.id)
        {
            self.chooser.start(request, frame, ctx);
            self.started = Some(request.id);
        }
    }

    /// The intent of the answer of a dialog, once it came.
    pub(crate) fn answer(&mut self) -> Option<Intent> {
        self.chooser
            .poll()
            .map(|(id, path)| Intent::FileChosen { id, path })
    }
}

/// A dialog replaced by the tests: it records the requests started, and gives the answers that
/// the test puts in [`Script::answers`]. Shared with the test, which keeps a clone.
#[cfg(test)]
#[derive(Debug, Clone, Default)]
pub(crate) struct ScriptedChooser(pub(crate) std::rc::Rc<std::cell::RefCell<Script>>);

#[cfg(test)]
#[derive(Debug, Default)]
pub(crate) struct Script {
    pub(crate) started: Vec<FileRequest>,
    pub(crate) answers: std::collections::VecDeque<Answer>,
}

#[cfg(test)]
impl FileChooser for ScriptedChooser {
    fn start(&mut self, request: &FileRequest, _frame: &eframe::Frame, _ctx: &egui::Context) {
        self.0.borrow_mut().started.push(request.clone());
    }

    fn poll(&mut self) -> Option<Answer> {
        self.0.borrow_mut().answers.pop_front()
    }
}
