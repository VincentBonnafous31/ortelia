//! Tests of the conversions of the cursors; the field itself is tested in a form
//! (`form::tests::colors`).

use ortelia_presentation::Color;

use super::{color_of, hsv_of};

#[test]
fn hue_of_a_color() {
    for (color, hsv) in [
        ([255, 0, 0], [0.0, 1.0, 1.0]),
        ([255, 255, 0], [1.0 / 6.0, 1.0, 1.0]),
        ([0, 255, 255], [0.5, 1.0, 1.0]),
        ([0, 0, 255], [2.0 / 3.0, 1.0, 1.0]),
        ([0, 0, 0], [0.0, 0.0, 0.0]),
        ([255, 255, 255], [0.0, 0.0, 1.0]),
    ] {
        for (found, expected) in hsv_of(Color(color)).into_iter().zip(hsv) {
            assert!((found - expected).abs() < 1e-5, "{color:?}: {found}");
        }
        assert_eq!(color_of(hsv), Color(color));
    }
    // Every colour comes back, and red has two hues.
    for part in 0..=255_u8 {
        let color = Color([part, part / 2, 255 - part]);
        assert_eq!(color_of(hsv_of(color)), color);
    }
    assert_eq!(color_of([1.0, 1.0, 1.0]), Color([255, 0, 0]));
}
