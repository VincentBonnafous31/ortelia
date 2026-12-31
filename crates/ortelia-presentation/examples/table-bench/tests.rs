//! Tests of the measures of `table-bench`.

use super::*;

/// The measure runs on `test-data/annuaire` (the times of a debug build mean nothing).
#[test]
fn measure_of_the_directory_example() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data/annuaire");
    let steps = measure(&app_file(&folder)).unwrap_or_else(|errors| panic!("{errors:?}"));
    let rows: Vec<usize> = steps.iter().filter_map(|step| step.rows).collect();
    let tree_filters = [rows[6], rows[7]];
    assert!(
        tree_filters[1] > 2 && tree_filters[1] < tree_filters[0],
        "{rows:?}"
    );
    // 10 persons; `d` is in `Dupont`, `Durand`, `Richard`… and `dup` only in `Dupont`. Then the
    // tree unfolded (the root, the directory and its 10 persons), by a node then whole, then
    // filtered, no validation problem, the 10 persons written, one problem per person once their
    // names emptied, the 10 persons with their icons, with their styles after a change then for a
    // page, then exported in the three formats, then in a form for two images, then with the filter of their names, one left out then kept again, the 3 married ones, and the 10 persons after each of the two changes
    // followed by the preview.
    assert_eq!(
        rows,
        [
            10,
            10,
            rows[2],
            1,
            12,
            12,
            tree_filters[0],
            tree_filters[1],
            0,
            10,
            10,
            10,
            10,
            10,
            10,
            10,
            10,
            10,
            10,
            10,
            9,
            10,
            3,
            10,
            10
        ]
    );
    assert!(rows[2] < 10, "{rows:?}");
    let report = report(&steps);
    assert_eq!(report.lines().count(), 2 + steps.len(), "{report}");
    assert!(report.contains("filter \"dup\""), "{report}");
}

#[test]
fn opening_errors_are_returned() {
    let dir = tempfile::tempdir().expect("temp dir");
    let errors = measure(&dir.path().join("app.json")).err().expect("errors");
    assert!(errors[0].contains("app.json"), "{errors:?}");
}
