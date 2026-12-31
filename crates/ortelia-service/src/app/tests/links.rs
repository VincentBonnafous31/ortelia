//! Tests of the non-containment references of an application (specification
//! `object-references`), and of its sources in read-only mode (`read-only-sources`): an
//! application of two sources, the types and the items that designate them.

use ortelia_model::store::{LinkRef, Position};
use ortelia_model::validation::{ProblemKind, validate};

use super::*;

/// A `Root` holds the `types` (identified by `name`, with the subclass `Special`) and the
/// `items` (identified by `code`), and a single `config`; an item designates its `type` and the
/// types it `uses`.
const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p",
    "classes": [
        { "name": "Root", "references": [
            { "name": "types", "type": "Type", "upperBound": -1 },
            { "name": "items", "type": "Item", "upperBound": -1 },
            { "name": "config", "type": "Config" } ] },
        { "name": "Config", "attributes": [ { "name": "title", "type": "String" } ] },
        { "name": "Type", "attributes": [
            { "name": "name", "type": "String", "identifier": true } ] },
        { "name": "Special", "superClass": "Type" },
        { "name": "Item", "attributes": [
            { "name": "code", "type": "String", "identifier": true } ],
          "references": [
            { "name": "type", "type": "Type", "containment": false },
            { "name": "uses", "type": "Type", "upperBound": -1, "containment": false } ] } ] } ] }"#;

/// The application: the sources `types` (read-only if `read_only`), `items` and `config`.
fn links_app(types: &str, items: &str, read_only: bool) -> TempDir {
    let app = format!(
        r#"{{ "formatVersion": "0.64", "id": "test", "name": "Test", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "actions": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
             "model": {{ "file": "links.model.json", "root": "Root" }},
             "sources": [
                 {{ "_type_": "File", "id": "types", "format": "json", "file": "types.json", "target": "/types",
                    "readOnly": {read_only} }},
                 {{ "_type_": "File", "id": "items", "format": "json", "file": "items.json", "target": "/items" }},
                 {{ "_type_": "File", "id": "config", "format": "json", "file": "config.json", "target": "/config" }} ],
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Table", "data": "/items" }} }} }} }}"#
    );
    folder(&[
        ("app.json", &app),
        ("links.model.json", MODEL),
        ("types.json", types),
        ("items.json", items),
        ("config.json", r#"{ "title": "t" }"#),
    ])
}

const TYPES: &str = r#"[ { "name": "String" }, { "_type_": "Special", "name": "Texte" },
                         { "name": "Double" }, { "name": "Double" } ]"#;

/// A target in the other source, a target of a subclass, an identifier not found and an
/// ambiguous one, left to the validation; no source modified by the resolution.
#[test]
fn references_resolved_at_opening() {
    let _lock = lock();
    let items = r#"[ { "code": "a", "type": "String", "uses": [ "Texte", "Inconnu" ] },
                     { "code": "b", "type": "Double" } ]"#;
    let dir = links_app(TYPES, items, false);
    let context = open(&dir);
    let store = context.document().store();
    let root = context.document().root();
    let types = children(store, root, "types");
    let items = children(store, root, "items");
    let reference = |obj, name| {
        store
            .model()
            .class(store.class_of(obj))
            .reference(name)
            .expect(name)
    };
    assert_eq!(
        store.link(items[0], reference(items[0], "type")),
        Some(LinkRef::Object(types[0]))
    );
    assert_eq!(
        store.links(items[0], reference(items[0], "uses")),
        [LinkRef::Object(types[1]), LinkRef::Unresolved("Inconnu")]
    );
    assert_eq!(
        store.link(items[1], reference(items[1], "type")),
        Some(LinkRef::Unresolved("Double"))
    );
    // The validation reports the two references left, and the two types named `Double`.
    let problems: Vec<(ObjectId, ProblemKind)> = validate(store)
        .into_iter()
        .map(|p| (p.object, p.kind))
        .collect();
    let unresolved = |identifier: &str| ProblemKind::Unresolved {
        target: "Type".into(),
        identifier: identifier.into(),
    };
    assert_eq!(
        problems,
        [
            (types[2], ProblemKind::DuplicateIdentifier),
            (types[3], ProblemKind::DuplicateIdentifier),
            (items[0], unresolved("Inconnu")),
            // Two types of the same full name: the name is ambiguous.
            (
                items[1],
                ProblemKind::AmbiguousReference {
                    target: "Type".into(),
                    identifier: "Double".into(),
                    candidates: vec!["Double".into(), "Double".into()],
                }
            ),
        ]
    );
    assert!(context.modified_sources().is_empty());
}

/// Scenario "Identifiants absents du journal": the log counts the references not resolved,
/// without their identifiers.
#[test]
fn identifiers_not_logged() {
    let _lock = lock();
    let items = r#"[ { "code": "a", "type": "Introuvable" } ]"#;
    let dir = links_app(TYPES, items, false);
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let context = tracing::subscriber::with_default(subscriber, || open(&dir));
    assert_eq!(context.document().store().unresolved_count(), 1);
    let log = String::from_utf8(buffer.0.lock().expect("log").clone()).expect("UTF-8");
    for part in ["application opened", "unresolved=1"] {
        assert!(log.contains(part), "{part}:\n{log}");
    }
    assert!(!log.contains("Introuvable"), "{log}");
}

/// Sets the `name` of the type of index `index` to `name`, in one transaction.
fn rename_type(context: &mut AppContext, index: usize, name: &str) {
    let store = context.document().store();
    let obj = children(store, context.document().root(), "types")[index];
    let attr = store
        .model()
        .class(store.class_of(obj))
        .attribute("name")
        .expect("name");
    let mut edit = context.document_mut().edit();
    edit.set(obj, attr, Value::Str(name)).expect("set");
}

/// Scenarios "Liste de liens" (written by the current identifiers, an unresolved one by its
/// text) and "Cible et référence dans deux sources" (renaming a type modifies the source of the
/// items too).
#[test]
fn links_written_by_the_current_identifiers() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "type": "String", "uses": [ "Texte", "Inconnu", "String" ] },
                     { "code": "b" } ]"#;
    let dir = links_app(types, items, false);
    let mut context = open(&dir);
    rename_type(&mut context, 1, "Chaîne");
    assert_eq!(context.modified_sources(), [0, 1]);
    assert_eq!(context.save(1), Ok(2));
    let written = std::fs::read_to_string(dir.path().join("items.json")).expect("read");
    let expected = r#"[
  {
    "code": "a",
    "type": "String",
    "uses": [
      "Chaîne",
      "Inconnu",
      "String"
    ]
  },
  {
    "code": "b"
  }
]"#;
    assert_eq!(written.trim_end(), expected);
    assert_eq!(context.modified_sources(), [0]);
}

/// A `Root` holds `groups` (identified by `name`, with a `note`), which hold `members`
/// (identified by `name`), and `items` that designate a `member`: the members have qualified
/// names, `p.x`.
const GROUPS_MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "g",
    "classes": [
        { "name": "Root", "references": [
            { "name": "groups", "type": "Group", "upperBound": -1 },
            { "name": "items", "type": "Item", "upperBound": -1 } ] },
        { "name": "Group", "attributes": [
            { "name": "name", "type": "String", "identifier": true },
            { "name": "note", "type": "String" } ],
          "references": [ { "name": "members", "type": "Member", "upperBound": -1 } ] },
        { "name": "Member", "attributes": [
            { "name": "name", "type": "String", "identifier": true } ] },
        { "name": "Item", "attributes": [
            { "name": "code", "type": "String", "identifier": true } ],
          "references": [
            { "name": "member", "type": "Member", "containment": false } ] } ] } ] }"#;

/// The application of [`GROUPS_MODEL`]: the sources `groups` (the groups `p`, with a member
/// `x`, and `q`) and `items` (an item that designates `x`).
fn groups_app() -> TempDir {
    let app = r#"{ "formatVersion": "0.64", "id": "test", "name": "Test", "presentations": {}, "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
         "model": { "file": "groups.model.json", "root": "Root" },
         "sources": [
             { "_type_": "File", "id": "groups", "format": "json", "file": "groups.json", "target": "/groups" },
             { "_type_": "File", "id": "items", "format": "json", "file": "items.json", "target": "/items" } ],
         "window": { "content": { "_type_": "View", "id": "v",
             "widget": { "_type_": "Table", "data": "/items" } } } }"#;
    folder(&[
        ("app.json", app),
        ("groups.model.json", GROUPS_MODEL),
        (
            "groups.json",
            r#"[ { "name": "p", "members": [ { "name": "x" } ] }, { "name": "q" } ]"#,
        ),
        ("items.json", r#"[ { "code": "a", "member": "x" } ]"#),
    ])
}

/// Scenario "Homonyme créé dans une autre source": a member `x` created in `q` makes the item,
/// in the other source, write `p.x`; its source is modified, and written so.
#[test]
fn homonym_created_in_another_source() {
    let _lock = lock();
    let dir = groups_app();
    let mut context = open(&dir);
    assert!(context.modified_sources().is_empty());
    let store = context.document().store();
    let groups = children(store, context.document().root(), "groups").to_vec();
    let model = store.model().clone();
    let group = model.class(store.class_of(groups[1]));
    let members = group.reference("members").expect("members");
    let member = model.class_id("Member").expect("Member");
    let name = model.class(member).attribute("name").expect("name");
    {
        let mut edit = context.document_mut().edit();
        let x = edit
            .create_child(groups[1], members, Position::End, member)
            .expect("member");
        edit.set(x, name, Value::Str("x")).expect("name");
    }
    assert_eq!(context.modified_sources(), [0, 1]);
    assert_eq!(context.save(1), Ok(1));
    let written = std::fs::read_to_string(dir.path().join("items.json")).expect("read");
    assert!(written.contains(r#""member": "p.x""#), "{written}");
    assert_eq!(context.modified_sources(), [0]);
}

/// A transaction that touches no name (a value that is no identifier) modifies only its own
/// source, whatever the links of the others.
#[test]
fn a_transaction_without_names_modifies_its_source_only() {
    let _lock = lock();
    let dir = groups_app();
    let mut context = open(&dir);
    let store = context.document().store();
    let groups = children(store, context.document().root(), "groups").to_vec();
    let note = store
        .model()
        .class(store.class_of(groups[0]))
        .attribute("note")
        .expect("note");
    context
        .document_mut()
        .edit()
        .set(groups[0], note, Value::Str("n"))
        .expect("note");
    assert_eq!(context.modified_sources(), [0]);
    // The group of the target renamed: the item writes `x` still, its source is not modified.
    rename_group(&mut context, 1, "r");
    assert_eq!(context.modified_sources(), [0]);
}

/// Sets the `name` of the group of index `index` to `name`, in one transaction.
fn rename_group(context: &mut AppContext, index: usize, name: &str) {
    let store = context.document().store();
    let obj = children(store, context.document().root(), "groups")[index];
    let attr = store
        .model()
        .class(store.class_of(obj))
        .attribute("name")
        .expect("name");
    let mut edit = context.document_mut().edit();
    edit.set(obj, attr, Value::Str(name)).expect("set");
}

/// A change of identifier of a type that no item designates leaves the items unmodified.
#[test]
fn renaming_an_undesignated_target() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "type": "String" } ]"#;
    let dir = links_app(types, items, false);
    let mut context = open(&dir);
    rename_type(&mut context, 1, "Chaîne");
    assert_eq!(context.modified_sources(), [0]);
}

/// A target renamed to the identifier an unresolved reference of another source keeps: the
/// reference is resolved at the end of the transaction, and the other source, whose file
/// holds that identifier already, is not modified; a later renaming modifies it.
#[test]
fn renamed_to_an_unresolved_identifier() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "type": "Chaîne" } ]"#;
    let dir = links_app(types, items, false);
    let mut context = open(&dir);
    rename_type(&mut context, 1, "Chaîne");
    let store = context.document().store();
    let item = children(store, context.document().root(), "items")[0];
    let types_of = children(store, context.document().root(), "types");
    let r#type = store
        .model()
        .class(store.class_of(item))
        .reference("type")
        .expect("type");
    assert_eq!(store.link(item, r#type), Some(LinkRef::Object(types_of[1])));
    assert_eq!(context.modified_sources(), [0]);
    rename_type(&mut context, 1, "Texte");
    assert_eq!(context.modified_sources(), [0, 1]);
}

/// A source in read-only mode: neither modified nor written, even after a change of its branch;
/// the predicates of the presentation.
#[test]
fn read_only_source() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "type": "String" } ]"#;
    let dir = links_app(types, items, true);
    let mut context = open(&dir);
    assert!(context.sources()[0].read_only && !context.sources()[1].read_only);
    // The document does not know the mode: a transaction can still change the branch.
    rename_type(&mut context, 0, "Chaîne");
    assert_eq!(context.modified_sources(), [1]);
    assert_eq!(context.save(0), Ok(0));
    let file = std::fs::read_to_string(dir.path().join("types.json")).expect("read");
    assert_eq!(file, types);

    let store = context.document().store();
    let root = context.document().root();
    let r#type = children(store, root, "types")[0];
    let item = children(store, root, "items")[0];
    let config = child(store, root, "config");
    let reference = |name| {
        store
            .model()
            .class(store.class_of(root))
            .reference(name)
            .expect(name)
    };
    assert!(context.is_read_only(r#type) && !context.is_read_only(item));
    assert!(!context.is_read_only(root) && !context.is_read_only(config));
    // The root holds the branch of the types, `config` is the object of a single source.
    assert!(
        !context.can_delete(root) && !context.can_delete(r#type) && !context.can_delete(config)
    );
    assert!(context.can_delete(item));
    assert!(!context.can_create_in(root, reference("types")));
    assert!(context.can_create_in(root, reference("items")));
}

/// A type renamed, then deleted: its links became unresolved references that keep the new
/// name, so the source of the items stays modified, and its file gets the new name.
#[test]
fn renamed_then_deleted_target() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "type": "Texte" } ]"#;
    let dir = links_app(types, items, false);
    let mut context = open(&dir);
    rename_type(&mut context, 1, "Chaîne");
    let texte = children(
        context.document().store(),
        context.document().root(),
        "types",
    )[1];
    context.document_mut().edit().delete(texte).expect("delete");
    assert_eq!(context.modified_sources(), [0, 1]);
    assert_eq!(context.save(1), Ok(1));
    let written = std::fs::read_to_string(dir.path().join("items.json")).expect("read");
    assert!(written.contains(r#""type": "Chaîne""#), "{written}");
}

/// Scenario "Type changé dans une autre source": changing the `type` of an item modifies the
/// source of the items only, and its file gets the new identifier; emptying it omits the key.
#[test]
fn link_changed_in_another_source() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "type": "String" }, { "code": "b", "type": "Texte" } ]"#;
    let dir = links_app(types, items, false);
    let mut context = open(&dir);
    let store = context.document().store();
    let root = context.document().root();
    let texte = children(store, root, "types")[1];
    let items = children(store, root, "items").to_vec();
    let reference = store
        .model()
        .class(store.class_of(items[0]))
        .reference("type")
        .expect("type");
    {
        let mut edit = context.document_mut().edit();
        edit.set_link(items[0], reference, Some(texte))
            .expect("link");
        edit.set_link(items[1], reference, None).expect("empty");
    }
    assert_eq!(context.modified_sources(), [1]);
    assert_eq!(context.save(1), Ok(2));
    let written = std::fs::read_to_string(dir.path().join("items.json")).expect("read");
    let expected = r#"[
  {
    "code": "a",
    "type": "Texte"
  },
  {
    "code": "b"
  }
]"#;
    assert_eq!(written.trim_end(), expected);
    assert!(context.modified_sources().is_empty());
}

/// An entry removed from the `uses` of an item modifies the source of the items only, and its
/// file loses the identifier.
#[test]
fn entry_removed_in_another_source() {
    let _lock = lock();
    let types = r#"[ { "name": "String" }, { "name": "Texte" } ]"#;
    let items = r#"[ { "code": "a", "uses": [ "String", "Texte" ] } ]"#;
    let dir = links_app(types, items, false);
    let mut context = open(&dir);
    let store = context.document().store();
    let item = children(store, context.document().root(), "items")[0];
    let uses = store
        .model()
        .class(store.class_of(item))
        .reference("uses")
        .expect("uses");
    context
        .document_mut()
        .edit()
        .remove_link(item, uses, 0)
        .expect("remove");
    assert_eq!(context.modified_sources(), [1]);
    assert_eq!(context.save(1), Ok(1));
    let written = std::fs::read_to_string(dir.path().join("items.json")).expect("read");
    let expected = r#"[
  {
    "code": "a",
    "uses": [
      "Texte"
    ]
  }
]"#;
    assert_eq!(written.trim_end(), expected);
}

/// Scenario "Types de base relus" (`data-sources`), in small: reloading the types, in read-only
/// mode, gives new objects; the items designate them again at the end of the transaction, and
/// their source is not modified.
#[test]
fn references_resolved_again_after_a_reload() {
    let _lock = lock();
    let items = r#"[ { "code": "a", "type": "String", "uses": [ "Texte" ] } ]"#;
    let dir = links_app(
        r#"[ { "name": "String" }, { "name": "Texte" } ]"#,
        items,
        true,
    );
    let mut context = open(&dir);
    let old_types = children(
        context.document().store(),
        context.document().root(),
        "types",
    )
    .to_vec();
    assert_eq!(context.reload_source(0).expect("reload"), 2);
    let store = context.document().store();
    let root = context.document().root();
    let types = children(store, root, "types");
    assert!(old_types.iter().all(|&t| !store.is_alive(t)));
    let item = children(store, root, "items")[0];
    let reference = |name| {
        store
            .model()
            .class(store.class_of(item))
            .reference(name)
            .expect(name)
    };
    assert_eq!(
        store.link(item, reference("type")),
        Some(LinkRef::Object(types[0]))
    );
    assert_eq!(
        store.links(item, reference("uses")),
        [LinkRef::Object(types[1])]
    );
    assert_eq!(store.unresolved_count(), 0);
    assert!(context.modified_sources().is_empty());
}

/// Scenario "Déplacement dans une source": this source is modified, and no other.
#[test]
fn object_moved_in_a_source() {
    let _lock = lock();
    let dir = links_app(TYPES, r#"[ { "code": "a" } ]"#, false);
    let mut context = open(&dir);
    assert_eq!(context.modified_sources(), [0usize; 0]);
    let store = context.document().store();
    let root = context.document().root();
    let last = children(store, root, "types")[2];
    let reference = (store.model().class(store.class_of(root)))
        .reference("types")
        .expect("types");
    let mut edit = context.document_mut().edit();
    assert!(edit.move_to(last, root, reference, 0));
    drop(edit);
    assert_eq!(context.modified_sources(), [0]);
}

/// A member designated by its qualified name `p.x`, moved to the group `r`: the source that
/// designates it now writes `r.x`, and is modified too.
#[test]
fn designated_object_moved() {
    let _lock = lock();
    let dir = groups_app();
    let write = |file: &str, text: &str| {
        std::fs::write(dir.path().join(file), text).expect("written");
    };
    write(
        "groups.json",
        r#"[ { "name": "p", "members": [ { "name": "x" } ] },
             { "name": "q", "members": [ { "name": "x" } ] }, { "name": "r" } ]"#,
    );
    write("items.json", r#"[ { "code": "a", "member": "p.x" } ]"#);
    let mut context = open(&dir);
    assert_eq!(context.modified_sources(), [0usize; 0]);
    let store = context.document().store();
    let groups = children(store, context.document().root(), "groups");
    let target = groups[2];
    let x = children(store, groups[0], "members")[0];
    let members = (store.model().class(store.class_of(groups[0])))
        .reference("members")
        .expect("members");
    let mut edit = context.document_mut().edit();
    assert!(edit.move_to(x, target, members, 0));
    drop(edit);
    assert_eq!(context.modified_sources(), [0, 1]);
}
