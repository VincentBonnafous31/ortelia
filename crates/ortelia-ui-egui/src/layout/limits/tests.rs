//! Tests of the limits of a separator, on shares of one per point.

use super::limit;

/// The nearest gives first, then pushes the next one; the sum of the shares does not change.
#[test]
fn neighbours_pushed() {
    let least = [100.0, 100.0, 100.0];
    let before = [200.0, 180.0, 220.0];
    // The separator above the third, to the top: the first child was not reached yet.
    let after = [200.0, 32.0, 368.0];
    assert_eq!(limit(&before, &after, &least, true), [132.0, 100.0, 368.0]);
    // Further than both can give.
    let after = [32.0, 32.0, 536.0];
    assert_eq!(limit(&before, &after, &least, true), [100.0, 100.0, 400.0]);
    // The separator under the first, to the bottom.
    let after = [536.0, 32.0, 32.0];
    assert_eq!(limit(&before, &after, &least, true), [400.0, 100.0, 100.0]);
}

/// Scenario "Double-clic sans place": the view beyond the two neighbours does not change.
#[test]
fn next_view_not_pushed() {
    let shares = limit(
        &[120.0, 60.0, 220.0],
        &[90.0, 90.0, 220.0],
        &[100.0, 50.0, 50.0],
        false,
    );
    assert_eq!(shares, [100.0, 80.0, 220.0]);
}

/// A view already too low, in a window made lower, can grow, not shrink.
#[test]
fn view_already_too_low() {
    let least = [100.0, 100.0];
    assert_eq!(
        limit(&[80.0, 220.0], &[60.0, 240.0], &least, true),
        [80.0, 220.0]
    );
    assert_eq!(
        limit(&[80.0, 220.0], &[90.0, 210.0], &least, true),
        [90.0, 210.0]
    );
}
