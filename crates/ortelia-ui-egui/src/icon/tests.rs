//! Tests of the module `icon`.

use egui::{Rect, pos2};
use ortelia_presentation::Corner;

use super::corner_rect;

/// Each corner holds a square of 9 points, against two sides of the icon.
#[test]
fn corners() {
    let icon = Rect::from_min_max(pos2(10.0, 20.0), pos2(26.0, 36.0));
    let min = |corner| corner_rect(icon, corner).min;
    assert_eq!(min(Corner::TopLeft), pos2(10.0, 20.0));
    assert_eq!(min(Corner::TopRight), pos2(17.0, 20.0));
    assert_eq!(min(Corner::BottomLeft), pos2(10.0, 27.0));
    assert_eq!(min(Corner::BottomRight), pos2(17.0, 27.0));
    assert_eq!(corner_rect(icon, Corner::TopLeft).width(), 9.0);
}
