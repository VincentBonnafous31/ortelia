//! Tests of the module `fragment`.

use super::*;

/// Compiles only if `T` can be sent to another thread.
fn assert_send<T: Send>() {}

#[test]
fn fragment_is_send() {
    assert_send::<Fragment>();
}
