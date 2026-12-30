//! What the tests of tabs read of their drawing: the line under their titles, and the outline of a
//! title.

use egui::{Color32, Rangef, Rect, Shape, Stroke};
use egui_kittest::Harness;

/// The parts of the line under the title drawn at `title`, from left to right.
pub(crate) fn line_under<S>(harness: &Harness<'_, S>, title: Rect) -> Vec<Rangef> {
    let bottom = title.bottom();
    let mut parts: Vec<Rangef> = (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            Shape::LineSegment { points, .. } => Some((points[0], points[1])),
            _ => None,
        })
        .filter(|(from, to)| from.y == to.y && (bottom - 1.5..=bottom).contains(&from.y))
        .map(|(from, to)| Rangef::new(from.x, to.x))
        .collect();
    parts.sort_by(|a, b| a.min.total_cmp(&b.min));
    parts
}

/// The background and the outline of the title drawn at `title`.
pub(crate) fn outline<S>(harness: &Harness<'_, S>, title: Rect) -> (Color32, Stroke) {
    let outline = (harness.output().shapes.iter()).find_map(|clipped| match &clipped.shape {
        Shape::Rect(rect) if rect.corner_radius.nw > 0 && rect.rect.min == title.min => {
            Some((rect.fill, rect.stroke))
        }
        _ => None,
    });
    outline.expect("the outline of a title")
}

/// Checks that the line `parts` goes from `left` to `right`, and stops at `current` if any.
pub(crate) fn assert_line(parts: &[Rangef], across: Rangef, current: Option<Rect>) {
    let mut expected = match current {
        Some(title) => vec![
            Rangef::new(across.min, title.left()),
            Rangef::new(title.right(), across.max),
        ],
        None => vec![across],
    };
    // None before a title at the edge.
    expected.retain(|part| part.span() > 0.0);
    let near = |a: f32, b: f32| (a - b).abs() < 1.0;
    let same = (parts.iter().zip(&expected)).all(|(a, b)| near(a.min, b.min) && near(a.max, b.max));
    assert!(
        parts.len() == expected.len() && same,
        "{parts:?} {expected:?}"
    );
}
