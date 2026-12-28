//! The integration of a fragment (`Edit::replace`).

use super::*;

/// A network document: two stations with a thermometer each, and one zone (revision 1).
struct Network {
    document: Document,
    n: Names,
    stations: Vec<ObjectId>,
    thermometers: Vec<ObjectId>,
    zone: ObjectId,
}

fn network() -> Network {
    let model = network_model();
    let n = Names::new(&model);
    let mut document = Document::new(model, n.class("Reseau")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let mut stations = Vec::new();
    let mut thermometers = Vec::new();
    for name in ["Brest", "Quimper"] {
        let station = edit
            .create_child(
                root,
                n.reference("Reseau", "stations"),
                Position::End,
                n.class("Station"),
            )
            .expect("station");
        edit.set(station, n.attr("Station", "nom"), Value::Str(name))
            .expect("nom");
        let thermometer = edit
            .create_child(
                station,
                n.reference("Station", "equipements"),
                Position::End,
                n.class("Thermometre"),
            )
            .expect("thermometer");
        stations.push(station);
        thermometers.push(thermometer);
    }
    let zone = edit
        .create_child(
            root,
            n.reference("Reseau", "zones"),
            Position::End,
            n.class("ZoneAlerte"),
        )
        .expect("zone");
    drop(edit);
    Network {
        document,
        n,
        stations,
        thermometers,
        zone,
    }
}

/// A fragment for the branch `stations`: one station per name, each with a camera.
fn stations_fragment(model: &Arc<Model>, n: &Names, names: &[&str]) -> Fragment {
    let shape = Shape::of(model, n.reference("Reseau", "stations"));
    let mut builder = Builder::new(model.clone(), shape, branch_path(&["stations"]));
    for name in names {
        assert!(builder.begin_head(n.class("Station")));
        builder.set_text(n.attr("Station", "nom"), name);
        builder.begin_reference(n.reference("Station", "equipements"));
        assert!(builder.begin_object(n.class("Camera")));
        builder.end_object();
        builder.end_reference();
        builder.end_object();
    }
    fragment_of(builder)
}

fn name_of(store: &Store, n: &Names, station: ObjectId) -> String {
    match store.get(station, n.attr("Station", "nom")) {
        Value::Str(text) => text.to_owned(),
        other => panic!("{other:?}"),
    }
}

/// Scenario "Remplacement d'une liste", then a second integration in the same branch.
#[test]
fn replace_a_list() {
    let Network {
        mut document,
        n,
        stations: old_stations,
        thermometers,
        zone,
    } = network();
    // A fragment must be built with the document's model: the same `Arc`.
    let model = document.store().model_arc().clone();
    let stations = n.reference("Reseau", "stations");
    let root = document.root();
    let target = Target::Reference {
        parent: root,
        reference: stations,
    };
    let fragment = stations_fragment(&model, &n, &["A", "B", "C"]);
    let revision = document.revision();
    document.edit().replace(target, fragment).expect("replace");

    let store = document.store();
    store.assert_consistent(&[root]);
    let new_stations = store.children(root, stations).to_vec();
    let names: Vec<String> = new_stations
        .iter()
        .map(|&s| name_of(store, &n, s))
        .collect();
    assert_eq!(names, ["A", "B", "C"]);
    for old in old_stations.iter().chain(&thermometers) {
        assert!(!store.is_alive(*old), "{old:?}");
    }
    assert!(store.is_alive(zone));
    assert_eq!(store.children(root, n.reference("Reseau", "zones")), [zone]);
    assert_eq!(document.revision(), revision + 1);
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target,
            objects: new_stations.clone()
        }]
    );

    // A second integration in the same branch replaces the first one.
    let fragment = stations_fragment(&model, &n, &["D"]);
    document.edit().replace(target, fragment).expect("replace");
    let store = document.store();
    store.assert_consistent(&[root]);
    let last = store.children(root, stations);
    assert_eq!(last.len(), 1);
    assert_eq!(name_of(store, &n, last[0]), "D");
    assert!(new_stations.iter().all(|&s| !store.is_alive(s)));
    assert!(last[0] > *new_stations.last().expect("station"));
}

/// A fragment of one station named `name`, for the end of the branch `stations`.
fn one_station(model: &Arc<Model>, n: &Names, name: &str) -> Fragment {
    let shape = Shape {
        class: n.class("Station"),
        many: false,
    };
    let mut builder = Builder::new(model.clone(), shape, branch_path(&["stations"]));
    assert!(builder.begin_head(n.class("Station")));
    builder.set_text(n.attr("Station", "nom"), name);
    builder.end_object();
    fragment_of(builder)
}

/// `Edit::append`: the objects of a fragment go at the end of a list, the others stay, and
/// the transaction records one `Change::Appended`; a fragment of a list is refused.
#[test]
fn append_to_a_list() {
    let Network {
        mut document,
        n,
        stations: old_stations,
        ..
    } = network();
    let model = document.store().model_arc().clone();
    let stations = n.reference("Reseau", "stations");
    let root = document.root();
    let revision = document.revision();
    let appended = {
        let mut edit = document.edit();
        edit.append(root, stations, one_station(&model, &n, "Z"))
            .expect("append")
    };
    let store = document.store();
    store.assert_consistent(&[root]);
    let children = store.children(root, stations);
    assert_eq!(&children[..old_stations.len()], &old_stations[..]);
    assert_eq!(&children[old_stations.len()..], &appended[..]);
    assert_eq!(name_of(store, &n, appended[0]), "Z");
    assert_eq!(document.revision(), revision + 1);
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Appended {
            parent: root,
            reference: stations,
            objects: appended,
        }]
    );

    // A fragment of a list is not one object of the list: nothing changes.
    let list = stations_fragment(&model, &n, &["A"]);
    let before = document.store().children(root, stations).len();
    let error = document.edit().append(root, stations, list);
    assert!(
        matches!(error, Err(IntegrateError::WrongShape { .. })),
        "{error:?}"
    );
    assert_eq!(document.store().children(root, stations).len(), before);
}

/// Scenario "Valeurs intactes après intégration": every base type, a text longer than a block
/// of the string arena, children, and identifiers never given before.
#[test]
fn values_are_intact_after_integration() {
    let Network {
        mut document, n, ..
    } = network();
    let model = document.store().model_arc().clone();
    let root = document.root();
    // Identifiers are indexes in creation order: all those given so far are below this one.
    let next_id = document
        .store()
        .descendants(root)
        .iter()
        .max()
        .expect("root")
        .index()
        + 1;
    let long = "é".repeat(600_000); // 1.2 MB: a block of its own
    let shape = Shape::of(&model, n.reference("Reseau", "stations"));
    let mut builder = Builder::new(model.clone(), shape, branch_path(&["stations"]));
    assert!(builder.begin_head(n.class("Station")));
    let texts = [
        ("nom", "Brest-Guipavas"),
        ("latitude", "48.44"),
        ("altitude", "94"),
        ("mise_en_service", "1985-03-12"),
        ("active", "true"),
        ("categorie", "SYNOPTIQUE"),
        ("description", long.as_str()),
    ];
    for (attr, text) in texts {
        builder.set_text(n.attr("Station", attr), text);
    }
    builder.begin_reference(n.reference("Station", "equipements"));
    assert!(builder.begin_object(n.class("Thermometre")));
    builder.begin_reference(n.reference("Capteur", "mesures"));
    assert!(builder.begin_object(n.class("Releve")));
    builder.set_text(n.attr("Mesure", "instant"), "2026-03-12T10:15:00.123456Z");
    for _ in 0..2 {
        builder.end_object();
        builder.end_reference();
    }
    builder.end_object();
    let fragment = fragment_of(builder);
    // What the fragment holds, read before the integration.
    let expected = dump(fragment.store(), fragment.heads()[0]);

    let target = Target::Reference {
        parent: root,
        reference: n.reference("Reseau", "stations"),
    };
    document.edit().replace(target, fragment).expect("replace");
    let store = document.store();
    store.assert_consistent(&[root]);
    let station = store.children(root, n.reference("Reseau", "stations"))[0];
    assert_eq!(dump(store, station), expected);
    assert!(
        store
            .descendants(station)
            .iter()
            .all(|id| id.index() >= next_id),
        "identifiers reused"
    );
    assert_eq!(
        store.get(station, n.attr("Station", "description")),
        Value::Str(&long)
    );
}

/// The classes and values of a subtree, depth first.
fn dump(store: &Store, obj: ObjectId) -> Vec<String> {
    let model = store.model();
    store
        .descendants(obj)
        .into_iter()
        .map(|id| {
            let class = model.class(store.class_of(id));
            let values: Vec<String> = class
                .attributes()
                .iter()
                .map(|a| format!("{}={:?}", a.name(), store.get(id, a.id())))
                .collect();
            format!("{} {}", class.name(), values.join(" "))
        })
        .collect()
}

/// Scenario "Remplacement de la racine".
#[test]
fn replace_the_root() {
    let Network {
        mut document,
        n,
        stations,
        zone,
        ..
    } = network();
    let model = document.store().model_arc().clone();
    let old_root = document.root();
    let shape = Shape::root(n.class("Reseau"));
    let mut builder = Builder::new(model.clone(), shape, DataPath::default());
    assert!(builder.begin_head(n.class("Reseau")));
    builder.set_text(n.attr("Reseau", "nom"), "Bretagne");
    builder.begin_reference(n.reference("Reseau", "stations"));
    assert!(builder.begin_object(n.class("Station")));
    builder.end_object();
    builder.end_reference();
    builder.end_object();
    document
        .edit()
        .replace(Target::Root, fragment_of(builder))
        .expect("replace");

    let root = document.root();
    let store = document.store();
    store.assert_consistent(&[root]);
    assert_ne!(root, old_root);
    assert_eq!(store.root(), Some(root));
    assert_eq!(
        store.get(root, n.attr("Reseau", "nom")),
        Value::Str("Bretagne")
    );
    assert_eq!(
        store
            .children(root, n.reference("Reseau", "stations"))
            .len(),
        1
    );
    for old in stations.iter().chain([&old_root, &zone]) {
        assert!(!store.is_alive(*old), "{old:?}");
    }
    assert_eq!(
        document.journal().last().expect("transaction").changes,
        [Change::Replaced {
            target: Target::Root,
            objects: vec![root]
        }]
    );
}

/// A single reference is replaced too, here twice in a row.
#[test]
fn replace_a_single_reference() {
    let (mut document, n, annuaire, persons) = directory(2);
    let model = document.store().model_arc().clone();
    let root = document.root();
    let reference = n.reference("Racine", "annuaire");
    let target = Target::Reference {
        parent: root,
        reference,
    };
    for _ in 0..2 {
        let shape = Shape::of(&model, reference);
        let mut builder = Builder::new(model.clone(), shape, branch_path(&["annuaire"]));
        assert!(builder.begin_head(n.class("Annuaire")));
        builder.begin_reference(n.reference("Annuaire", "personnes"));
        assert!(builder.begin_object(n.class("Personne")));
        builder.end_object();
        builder.end_reference();
        builder.end_object();
        document
            .edit()
            .replace(target, fragment_of(builder))
            .expect("replace");
        document.store().assert_consistent(&[root]);
    }
    let store = document.store();
    assert!(!store.is_alive(annuaire));
    assert!(persons.iter().all(|&p| !store.is_alive(p)));
    let new = store.children(root, reference);
    assert_eq!(new.len(), 1);
    assert_eq!(
        store
            .children(new[0], n.reference("Annuaire", "personnes"))
            .len(),
        1
    );
}

/// Scenario "Fragment d'un autre type".
#[test]
fn fragment_of_another_type_is_refused() {
    let Network {
        mut document,
        n,
        stations,
        ..
    } = network();
    let model = document.store().model_arc().clone();
    let shape = Shape::of(&model, n.reference("Reseau", "zones"));
    let fragment = fragment_of(Builder::new(model, shape, branch_path(&["zones"])));
    let root = document.root();
    let revision = document.revision();
    let target = Target::Reference {
        parent: root,
        reference: n.reference("Reseau", "stations"),
    };
    let error = document
        .edit()
        .replace(target, fragment)
        .expect_err("other type");
    assert_eq!(
        error,
        IntegrateError::WrongShape {
            expected: "a list of `Station`".into(),
            found: "a list of `ZoneAlerte`".into()
        }
    );
    assert_eq!(
        document
            .store()
            .children(root, n.reference("Reseau", "stations")),
        stations
    );
    assert_eq!(document.revision(), revision);
    assert_eq!(document.journal().len(), 1);
}

/// Scenario "Liste pour une référence simple".
#[test]
fn list_for_a_single_reference_is_refused() {
    let (mut document, n, annuaire, _) = directory(1);
    let model = document.store().model_arc().clone();
    let shape = Shape {
        class: n.class("Annuaire"),
        many: true,
    };
    let fragment = fragment_of(Builder::new(model, shape, DataPath::default()));
    let root = document.root();
    let reference = n.reference("Racine", "annuaire");
    let target = Target::Reference {
        parent: root,
        reference,
    };
    let error = document.edit().replace(target, fragment).expect_err("list");
    assert!(
        matches!(error, IntegrateError::WrongShape { .. }),
        "{error}"
    );
    assert_eq!(document.store().children(root, reference), [annuaire]);
}

/// Scenario "Racine vide".
#[test]
fn empty_root_fragment_is_refused() {
    let (mut document, n, annuaire, _) = directory(1);
    let model = document.store().model_arc().clone();
    let shape = Shape::root(n.class("Racine"));
    let fragment = fragment_of(Builder::new(model, shape, DataPath::default()));
    let root = document.root();
    let error = document
        .edit()
        .replace(Target::Root, fragment)
        .expect_err("empty");
    assert_eq!(error, IntegrateError::EmptyRoot);
    assert_eq!(document.root(), root);
    assert!(document.store().is_alive(annuaire));
}

/// A fragment built with another model (even compiled from the same file) is refused.
#[test]
fn fragment_of_another_model_is_refused() {
    let (mut document, n, _, _) = directory(1);
    let other = directory_model();
    let shape = Shape::root(n.class("Racine"));
    let fragment = fragment_of(Builder::new(other, shape, DataPath::default()));
    let error = document
        .edit()
        .replace(Target::Root, fragment)
        .expect_err("other model");
    assert_eq!(error, IntegrateError::OtherModel);
}

/// Scenario "Fragment lu dans un autre thread".
#[test]
fn fragment_read_in_another_thread() {
    let Network {
        mut document, n, ..
    } = network();
    let model = document.store().model_arc().clone();
    let names = n.clone();
    let handle = std::thread::spawn(move || stations_fragment(&model, &names, &["Lointaine"]));
    let fragment = handle.join().expect("thread");
    let root = document.root();
    let stations = n.reference("Reseau", "stations");
    let target = Target::Reference {
        parent: root,
        reference: stations,
    };
    document.edit().replace(target, fragment).expect("replace");
    let store = document.store();
    let station = store.children(root, stations)[0];
    assert_eq!(name_of(store, &n, station), "Lointaine");
}
