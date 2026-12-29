//! Tests of the command line of `s1`.

use super::*;

fn data_file() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data/reseau-meteo/reseau-exemple.json")
}

/// Settings small enough for a debug build, large enough to cover the data file.
fn small() -> Settings {
    Settings {
        passes: 3,
        a1_reads: 1_000,
        a5_walks: 100,
        a6_windows: 10,
        a7_edits: 10,
        e1_sets: 1_000,
        e2_list: 1_000,
        e2_objects: 10,
        e4_cells: 1_000,
    }
}

fn codes(measures: &[Measure]) -> Vec<&str> {
    measures.iter().map(|m| m.code.as_str()).collect()
}

fn assert_all_values(measures: &[Measure]) {
    for measure in measures {
        // The measures read in `/proc/self/status`: unavailable outside Linux.
        let from_proc = matches!(measure.code.as_str(), "M1" | "M2" | "M2r" | "E1m");
        let memory_unavailable = from_proc && !cfg!(target_os = "linux");
        assert_eq!(measure.value.is_some(), !memory_unavailable, "{measure:?}");
        if let Some(value) = measure.value {
            assert!(
                value.is_finite() && (value >= 0.0 || measure.code == "E1m"),
                "{measure:?}"
            );
        }
    }
}

/// Every loading case gives its measures on the data file (task 5.2).
#[test]
fn loading_cases() {
    let path = data_file();
    for implementation in ["floor", "v0"] {
        let stream = run_case(implementation, "stream", &path, &small()).expect(implementation);
        assert_eq!(codes(&stream), ["C1", "M1", "M2", "M2r"]);
        assert_all_values(&stream);
        let buffer = run_case(implementation, "buffer", &path, &small()).expect(implementation);
        assert_eq!(codes(&buffer), ["C0", "C1", "M1", "M2", "M2r"]);
        assert_all_values(&buffer);
    }
    let buffer = run_case("store", "buffer", &path, &small()).expect("store");
    assert_eq!(codes(&buffer), ["C0", "C1", "M1", "M2", "M2r"]);
    assert_all_values(&buffer);
    let count = run_case("store", "count", &path, &small()).expect("store");
    assert_eq!(codes(&count), ["M3", "M3o"]);
    assert_all_values(&count);
    assert!(count[0].value.expect("M3") > 0.0);
    assert!(run_case("nope", "stream", &path, &small()).is_err());
}

/// `--only` refuses a name that is not an implementation, instead of running nothing.
#[test]
fn unknown_implementation_in_only() {
    let error = run_all("unused.json", Some(vec!["store", "nope"])).expect_err("unknown");
    assert!(error.contains("`nope`"), "{error}");
}

/// The stream case of the store gives every measure (tasks 5.4 and 5.5).
#[test]
fn stream_case_gives_every_measure() {
    let measures = run_case("store", "stream", &data_file(), &small()).expect("store");
    assert_eq!(
        codes(&measures),
        [
            "C1", "M1", "M2", "M2r", "A1", "A2", "A3", "A4", "A5", "A6", "A7", "E1", "E1m", "E2",
            "E4", "E3"
        ]
    );
    assert_all_values(&measures);
}

fn loaded() -> (Document, Network, Inventory) {
    let model = network_model().expect("model");
    let root = model.class_id("Reseau").expect("Reseau");
    let file = File::open(data_file()).expect("data file");
    let fragment = read_json(file, model.clone(), Shape::root(root), DataPath::default())
        .unwrap_or_else(|e| panic!("{e}"))
        .fragment;
    let document = integrate(&model, root, fragment).expect("integrate");
    let net = Network::new(&model);
    let inventory = Inventory::new(document.store(), &net);
    (document, net, inventory)
}

/// A1 to A7 cover the data file (task 5.4).
#[test]
fn access_measures() {
    let (mut document, net, inventory) = loaded();
    assert_eq!((inventory.stations.len(), inventory.readings.len()), (2, 6));
    assert_eq!(
        (
            inventory.points.len(),
            inventory.corners.len(),
            inventory.zones.len()
        ),
        (17, 12, 2)
    );
    let measures = access::measure_all(&mut document, &net, &inventory, &small());
    assert_eq!(codes(&measures), ["A1", "A2", "A3", "A4", "A5", "A6", "A7"]);
    assert!(
        measures.iter().all(|m| m.value.is_some_and(|v| v > 0.0)),
        "{measures:?}"
    );
}

/// E1 to E4 cover the data file, and leave the document consistent (task 5.5), with one
/// transaction per pass of each measure.
#[test]
fn edit_measures() {
    let (mut document, net, inventory) = loaded();
    let settings = small();
    let revision = document.revision();
    let outcome = edit::measure_all(&mut document, &net, &inventory, &settings);
    // E1, E2 and E4: a transaction per pass, plus the setup and the end of E2; E3: one
    // per station.
    let passes = settings.passes as u64;
    let stations = inventory.stations.len().min(settings.passes) as u64;
    assert_eq!(document.revision(), revision + 3 * passes + 2 + stations);
    let store = document.store();
    assert_eq!(codes(&outcome.measures), ["E1", "E1m", "E2", "E4", "E3"]);
    assert!(
        outcome
            .measures
            .iter()
            .all(|m| m.code == "E1m" || m.value.is_some_and(|v| v > 0.0))
    );

    // The deleted stations are no longer alive, with their subtrees.
    assert_eq!(outcome.e3_deleted, inventory.stations);
    assert!(outcome.e3_deleted.iter().all(|&s| !store.is_alive(s)));
    assert!(inventory.readings.iter().all(|&r| !store.is_alive(r)));
    let root = store.root().expect("root");
    assert!(store.children(root, net.stations).is_empty());

    // The cells created are in their zone, with their 4 corners.
    let zone = outcome.e4_zone.expect("zone");
    assert_eq!(outcome.e4_cells.len(), settings.passes * settings.e4_cells);
    let cells = store.children(zone, net.cells);
    assert_eq!(cells.len(), 2 + outcome.e4_cells.len());
    assert_eq!(&cells[2..], outcome.e4_cells.as_slice());
    for &cell in &outcome.e4_cells {
        assert_eq!(store.container(cell).map(|c| c.0), Some(zone));
        assert_eq!(store.children(cell, net.corners).len(), 4);
    }
    // The zone of E2 is gone; the zones of the file remain.
    assert_eq!(store.children(root, net.zones), inventory.zones);
}
