//! Tests of the module `coverage`.

use super::*;
use serde_json::json;

fn file(name: &str, lines: (u64, u64), functions: (u64, u64), regions: (u64, u64)) -> Value {
    let measure = |(covered, count): (u64, u64)| json!({ "covered": covered, "count": count });
    json!({
        "filename": name,
        "summary": {
            "lines": measure(lines),
            "functions": measure(functions),
            "regions": measure(regions),
        }
    })
}

fn crates() -> Vec<(String, PathBuf)> {
    vec![
        ("a".to_owned(), PathBuf::from("/w/crates/a")),
        ("ab".to_owned(), PathBuf::from("/w/crates/ab")),
    ]
}

#[test]
fn adds_up_the_src_files_of_each_crate() {
    let export = json!({ "data": [{ "files": [
        file("/w/crates/a/src/lib.rs", (6, 10), (1, 2), (3, 4)),
        file("/w/crates/a/src/sub/mod.rs", (4, 10), (1, 1), (1, 4)),
        // A crate whose name starts like another one is not mixed with it.
        file("/w/crates/ab/src/lib.rs", (1, 1), (1, 1), (1, 1)),
        // The tests, the examples and the dependencies are left out.
        file("/w/crates/a/tests/it.rs", (5, 5), (1, 1), (1, 1)),
        file("/w/crates/a/examples/demo.rs", (5, 5), (1, 1), (1, 1)),
        file("/home/u/.cargo/registry/src/x/lib.rs", (5, 5), (1, 1), (1, 1)),
    ]}]});
    let rows = summarize(&export, &crates()).unwrap();
    assert_eq!(rows[0].name, "a");
    assert_eq!(
        rows[0].lines,
        Counts {
            covered: 10,
            count: 20
        }
    );
    assert_eq!(
        rows[0].functions,
        Counts {
            covered: 2,
            count: 3
        }
    );
    assert_eq!(
        rows[0].regions,
        Counts {
            covered: 4,
            count: 8
        }
    );
    assert_eq!(
        rows[1].lines,
        Counts {
            covered: 1,
            count: 1
        }
    );
}

#[test]
fn renders_one_row_per_crate_and_the_total() {
    let export = json!({ "data": [{ "files": [
        file("/w/crates/a/src/lib.rs", (7, 8), (1, 2), (0, 3)),
    ]}]});
    let rows = summarize(&export, &crates()).unwrap();
    let table = render(&rows);
    assert!(table.contains("| a | 87.5 % (7/8) | 50.0 % (1/2) | 0.0 % (0/3) |\n"));
    // A crate without code has nothing to cover.
    assert!(table.contains("| ab | – | – | – |\n"));
    assert!(table.ends_with("| **total** | 87.5 % (7/8) | 50.0 % (1/2) | 0.0 % (0/3) |\n"));
}

#[test]
fn rejects_a_file_that_is_not_a_summary() {
    assert!(summarize(&json!({ "type": "other" }), &crates()).is_err());
    let missing = json!({ "data": [{ "files": [
        { "filename": "/w/crates/a/src/lib.rs", "summary": {} },
    ]}]});
    assert!(summarize(&missing, &crates()).is_err());
}
