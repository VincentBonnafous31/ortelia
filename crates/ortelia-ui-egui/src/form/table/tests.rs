//! Tests of the module `table`.

use super::*;

/// Scenario "Colonnes dans la largeur".
#[test]
fn widths_fitted_to_the_width_available() {
    let (natural, least) = ([300.0, 100.0, 200.0], [80.0, 100.0, 60.0]);
    // Enough room, up to the limit of a column.
    assert_eq!(fit(&natural, &least, 600.0), natural);
    assert_eq!(fit(&natural, &least, 5000.0), [WIDE; 3]);
    let widened = fit(&natural, &least, 800.0);
    assert!((widened.iter().sum::<f32>() - 800.0).abs() < 0.01);
    // Each one narrowed in proportion of what it can give, never below its least width.
    let narrowed = fit(&natural, &least, 420.0);
    assert!((narrowed.iter().sum::<f32>() - 420.0).abs() < 0.01);
    assert_eq!(narrowed[1], 100.0);
    assert!(narrowed[0] < 300.0 && narrowed[2] < 200.0);
    assert_eq!(fit(&natural, &least, 10.0), least);
    // A column wider than the limit, by the user, is not narrowed when there is room.
    assert_eq!(fit(&[500.0], &[80.0], 900.0), [500.0]);
}
