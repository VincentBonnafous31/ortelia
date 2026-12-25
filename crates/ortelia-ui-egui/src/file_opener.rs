//! The opening of an image in another program, for the requests of the presentation
//! ([`ortelia_presentation::OpenRequest`]): once per request, without blocking the window nor
//! waiting for the end of the program. Only a failure is told, as
//! [`Intent::OpenFailed`].
//!
//! The system is behind a trait, as for the file chooser (`file_dialog`): no test ever launches
//! a program. On Windows, the program by default of an SVG file is often a browser, which only
//! shows it: the user chooses theirs in the dialog « Ouvrir avec » of the system. Elsewhere, the
//! program by default opens it.

use std::io;
use std::path::Path;
use std::sync::mpsc;

use ortelia_presentation::{AppState, Intent, OpenRequest};

/// The opening of a request that failed: its identifier, and why.
pub(crate) type Failure = (u64, io::Error);

/// What opens a file in another program.
pub(crate) trait FileOpener {
    /// Opens the file of `request`, without blocking.
    fn open(&mut self, request: &OpenRequest, ctx: &egui::Context);
    /// The failure of an opening, once it is known.
    fn poll(&mut self) -> Option<Failure>;
}

/// The programs of the system.
#[derive(Debug)]
pub(crate) struct SystemOpener {
    sender: mpsc::Sender<Failure>,
    receiver: mpsc::Receiver<Failure>,
}

impl Default for SystemOpener {
    fn default() -> Self {
        let (sender, receiver) = mpsc::channel();
        SystemOpener { sender, receiver }
    }
}

impl FileOpener for SystemOpener {
    fn open(&mut self, request: &OpenRequest, ctx: &egui::Context) {
        tracing::info!(file = ?request.path, "image opened in another program");
        let OpenRequest { id, path } = request.clone();
        let sender = self.sender.clone();
        let ctx = ctx.clone();
        // On a thread of its own: the launch may take a while, to see whether it fails.
        std::thread::spawn(move || {
            // Absolute, with the separators of the system: another program does not know the
            // folder that Ortelia was started from.
            let opened = std::path::absolute(&path).and_then(|path| launch(&path));
            if let Err(error) = opened {
                tracing::warn!(file = ?path, %error, "image not opened in another program");
                // The window may be closed already.
                let _ = sender.send((id, error));
                ctx.request_repaint();
            }
        });
    }

    fn poll(&mut self) -> Option<Failure> {
        self.receiver.try_recv().ok()
    }
}

/// Opens the dialog « Ouvrir avec » of Windows on the file `path`.
#[cfg(windows)]
fn launch(path: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    let mut arguments = std::ffi::OsString::from("shell32.dll,OpenAs_RunDLL ");
    arguments.push(path);
    // `raw_arg`: rundll32 gives the function all that follows its name, spaces included, and
    // quotes would be part of the path.
    let mut command = std::process::Command::new("rundll32.exe");
    command.raw_arg(arguments).spawn().map(drop)
}

/// Opens the file `path` in the program of the system for its kind.
#[cfg(not(windows))]
fn launch(path: &Path) -> io::Result<()> {
    open::that_detached(path)
}

/// The openings of the requests, for the application: each request once.
pub(crate) struct Openings {
    opener: Box<dyn FileOpener>,
    /// The identifier of the last request opened; they are numbered from 1 in the program.
    opened: u64,
}

impl Openings {
    pub(crate) fn new(opener: Box<dyn FileOpener>) -> Openings {
        Openings { opener, opened: 0 }
    }

    /// Opens the files asked by `state` and by its application of design, once.
    pub(crate) fn start(&mut self, state: &AppState, ctx: &egui::Context) {
        let design = state.design().and_then(AppState::open_request);
        let last = self.opened;
        for request in [state.open_request(), design].into_iter().flatten() {
            if request.id > last {
                self.opener.open(request, ctx);
                self.opened = self.opened.max(request.id);
            }
        }
    }

    /// The intent of an opening that failed. Never wrapped for the window of design: the main
    /// state hands it over.
    pub(crate) fn failure(&mut self) -> Option<Intent> {
        let (id, error) = self.opener.poll()?;
        let error = error.into();
        Some(Intent::OpenFailed { id, error })
    }
}

/// An opener replaced by the tests: it records the requests, and gives the failures that the
/// test puts in [`Script::failures`]. Shared with the test, which keeps a clone.
#[cfg(test)]
#[derive(Debug, Clone, Default)]
pub(crate) struct ScriptedOpener(pub(crate) std::rc::Rc<std::cell::RefCell<Script>>);

#[cfg(test)]
#[derive(Debug, Default)]
pub(crate) struct Script {
    pub(crate) opened: Vec<OpenRequest>,
    pub(crate) failures: std::collections::VecDeque<Failure>,
}

#[cfg(test)]
impl FileOpener for ScriptedOpener {
    fn open(&mut self, request: &OpenRequest, _ctx: &egui::Context) {
        self.0.borrow_mut().opened.push(request.clone());
    }

    fn poll(&mut self) -> Option<Failure> {
        self.0.borrow_mut().failures.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without request, the opener of the system has nothing to tell.
    #[test]
    fn nothing_opened() {
        assert!(SystemOpener::default().poll().is_none());
    }
}
