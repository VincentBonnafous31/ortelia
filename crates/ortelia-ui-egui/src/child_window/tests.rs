//! Tests of the module `child_window`.

use super::*;

/// A position kept on a monitor unplugged since is not used: the window would not be seen.
#[test]
fn position_on_a_monitor() {
    let main = Rect::from_min_size(Pos2::ZERO, egui::vec2(1920.0, 1080.0));
    let left = Rect::from_min_size(Pos2::new(-1280.0, 0.0), egui::vec2(1280.0, 1024.0));
    let on_the_left = Pos2::new(-1000.0, 100.0);
    assert!(on_a_monitor(on_the_left, 800.0, &[main, left]));
    assert!(!on_a_monitor(on_the_left, 800.0, &[main]));
    assert!(on_a_monitor(Pos2::new(-8.0, 0.0), 800.0, &[main]));
    assert!(!on_a_monitor(Pos2::new(1900.0, 100.0), 800.0, &[main]));
    assert!(!on_a_monitor(Pos2::ZERO, 800.0, &[]));
}
