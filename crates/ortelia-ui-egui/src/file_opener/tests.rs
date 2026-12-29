//! Tests of the module `file_opener`.

use super::*;

/// Without request, the opener of the system has nothing to tell.
#[test]
fn nothing_opened() {
    assert!(SystemOpener::default().poll().is_none());
}
