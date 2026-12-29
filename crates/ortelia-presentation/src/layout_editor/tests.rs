//! Tests of the module `layout_editor`.

use super::percentages;

#[test]
fn whole_percentages() {
    assert_eq!(percentages(&[0.5472, 0.4528]), Some(vec![55, 45]));
    assert_eq!(percentages(&[1.0 / 3.0; 3]), Some(vec![34, 33, 33]));
    assert_eq!(percentages(&[0.999, 0.001]), Some(vec![99, 1]));
    assert_eq!(percentages(&[0.99, 0.005, 0.005]), Some(vec![98, 1, 1]));
    assert_eq!(percentages(&[0.01; 100]), Some(vec![1; 100]));
    assert_eq!(percentages(&[0.005; 200]), None);
}
