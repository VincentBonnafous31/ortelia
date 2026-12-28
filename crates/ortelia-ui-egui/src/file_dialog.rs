//! The file chooser dialog of the system, for the file requests of the presentation
//! ([`ortelia_presentation::FileRequest`]): opened once per request, without blocking the
//! window, its answer given back as [`Intent::FileChosen`].
//!
//! The dialog is behind a trait, so that the tests replace it (in Java: an interface injected
//! into the application). [`RfdChooser`] opens the real dialog by `rfd`: the dialog is built on
//! the thread of the window, attached to it, and its future is awaited on a thread of its own,
//! which sends the answer by a channel and wakes the window up. On Linux, without a desktop
//! portal nor `zenity`, no dialog opens and the answer is a cancellation.

use std::path::{Path, PathBuf};
use std::sync::mpsc;

use ortelia_presentation::{AppState, FileMode, FileRequest, Intent};

/// The answer of a dialog: the identifier of its request, and the path chosen, `None` if the
/// dialog was cancelled.
pub(crate) type Answer = (u64, Option<PathBuf>);

/// A file chooser dialog.
pub(crate) trait FileChooser {
    /// Starts the dialog of `request`, without blocking, attached to the window of `parent` if
    /// it is given.
    fn start(&mut self, request: &FileRequest, parent: Option<&eframe::Frame>, ctx: &egui::Context);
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
    fn start(
        &mut self,
        request: &FileRequest,
        parent: Option<&eframe::Frame>,
        ctx: &egui::Context,
    ) {
        let mut dialog = rfd::AsyncFileDialog::new().set_directory(start_folder(&request.folder));
        if let Some(filter) = &request.filter {
            dialog = dialog.add_filter(filter.name.as_str(), &spellings(&filter.extension));
        }
        if let Some(frame) = parent {
            // Attached to the window: modal on Windows, above it on Linux.
            dialog = dialog.set_parent(frame);
        }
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

/// The folder `folder` as Windows accepts it, without `/` nor `..`: a path written in a
/// configuration has them, and the dialog would start elsewhere, without an error.
fn start_folder(folder: &Path) -> PathBuf {
    std::path::absolute(folder).unwrap_or_else(|_| folder.to_owned())
}

/// The extension `extension` as the names of the files may write it. The filters of Linux
/// distinguish `pdf` from `PDF`, those of Windows do not.
fn spellings(extension: &str) -> Vec<String> {
    let mut spellings = vec![extension.to_owned()];
    if cfg!(target_os = "linux") {
        for other in [extension.to_lowercase(), extension.to_uppercase()] {
            if !spellings.contains(&other) {
                spellings.push(other);
            }
        }
    }
    spellings
}

/// The dialogs of the requests, for the application: each request started once, whatever the
/// time its answer takes.
pub(crate) struct Dialogs {
    chooser: Box<dyn FileChooser>,
    /// The identifier of the last request started; they are numbered from 1 in the program.
    started: u64,
}

impl Dialogs {
    pub(crate) fn new(chooser: Box<dyn FileChooser>) -> Dialogs {
        Dialogs {
            chooser,
            started: 0,
        }
    }

    /// Starts the dialogs of the requests of `state` and of its application of design, those
    /// not started yet. That of the window of design is not attached to it: eframe only gives
    /// the handle of the main window, which may be behind.
    pub(crate) fn start(&mut self, state: &AppState, frame: &eframe::Frame, ctx: &egui::Context) {
        let design = state.design().and_then(AppState::file_request);
        let last = self.started;
        let requests = [(state.file_request(), Some(frame)), (design, None)];
        for (request, parent) in requests {
            if let Some(request) = request.filter(|request| request.id > last) {
                self.chooser.start(request, parent, ctx);
                self.started = self.started.max(request.id);
            }
        }
    }

    /// The intent of the answer of a dialog, once it came. Never wrapped for the window of
    /// design: the main state hands it over.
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
    fn start(
        &mut self,
        request: &FileRequest,
        _parent: Option<&eframe::Frame>,
        _ctx: &egui::Context,
    ) {
        self.0.borrow_mut().started.push(request.clone());
    }

    fn poll(&mut self) -> Option<Answer> {
        self.0.borrow_mut().answers.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of several levels, written with `/` in a configuration, then one above.
    #[test]
    fn folder_of_the_dialog() {
        let here = std::env::current_dir().expect("a folder");
        let written = start_folder(&here.join("donnees/2026"));
        // Compared as texts: two paths are equal whatever their separators.
        let expected = here.join("donnees").join("2026");
        assert_eq!(written.as_os_str(), expected.as_os_str());
        #[cfg(windows)]
        assert_eq!(
            start_folder(&here.join("a/../b")).as_os_str(),
            here.join("b").as_os_str()
        );
    }

    #[test]
    fn extension_in_every_case() {
        let expected: &[&str] = if cfg!(target_os = "linux") {
            &["pdf", "PDF"]
        } else {
            &["pdf"]
        };
        assert_eq!(spellings("pdf"), expected);
        assert_eq!(spellings("7"), ["7"]);
    }
}
