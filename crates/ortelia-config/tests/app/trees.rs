//! The trees: the label and the children of a presentation, the tree widget.

use super::*;

/// A split of the given identifier, vertical, with the given children.
fn split_with_id(id: &str, children: &[&str]) -> String {
    format!(
        r#"{{ "_type_": "Split", "id": "{id}", "direction": "vertical",
             "children": [ {} ] }}"#,
        children.join(", ")
    )
}

/// Scenario "Vue arbre".
#[test]
fn tree_view() {
    let app = with_content(&tree_content(r#", "data": "/", "expandLevels": 2"#));
    let Some(Content::View(view)) = &app.window.content else {
        panic!("a view")
    };
    assert_eq!(
        view.widget,
        Widget::Tree(TreeWidget {
            data: "/".into(),
            expand_levels: Some(2),
            send: None,
            receive: vec![],
            follow_selection: None,
            expand_all: false,
            collapse_all: false,
            filter: false,
            context_menu: vec![],
            presentations: None
        })
    );
    let model = directory_model();
    let checked = app.check(&model).expect("check");
    assert_eq!(
        checked.window.views()[0],
        &CheckedView::Tree(CheckedTreeView {
            id: "arbre".into(),
            data: vec![],
            class: model.class_id("Racine").expect("Racine"),
            expand_levels: 2,
            follow_selection: None,
            expand_all: false,
            collapse_all: false,
            filter: false,
            context_menu: vec![],
            set: SetId::DEFAULT
        })
    );
}

/// Scenario "Arbre sans données".
#[test]
fn tree_without_data() {
    let message = content_parse_error(&tree_content(""));
    assert!(message.contains("`data`"), "{message}");
}

/// Scenario "Arbre qui envoie et reçoit".
#[test]
fn tree_sends_and_receives() {
    let tree = tree_content(r#", "data": "/", "send": "personne", "receive": ["personne"]"#);
    let checked = with_channels(&["personne"], &tree)
        .check(&directory_model())
        .expect("check");
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "personne".into(),
            senders: vec!["arbre".into()],
            receivers: vec!["arbre".into()]
        }]
    );
}

/// Scenarios "Départ à la racine" and "Départ sur l'annuaire".
#[test]
fn start_of_a_tree() {
    let model = directory_model();
    let racine = model.class_id("Racine").expect("Racine");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    let checked = with_content(&tree_content(r#", "data": "/""#))
        .check(&model)
        .expect("root");
    assert!(checked_tree(&checked).data.is_empty());
    assert_eq!(checked_tree(&checked).class, racine);
    let checked = with_content(&tree_content(r#", "data": "/annuaire""#))
        .check(&model)
        .expect("annuaire");
    let reference = model.class(racine).reference("annuaire").expect("ref");
    assert_eq!(checked_tree(&checked).data, [reference]);
    assert_eq!(checked_tree(&checked).class, annuaire);
}

/// Scenarios "Départ sur une liste" and "Segment inconnu"; a tree view nested in the splits is
/// checked too.
#[test]
fn wrong_start_of_a_tree() {
    let list = tree_content(r#", "data": "/annuaire/personnes""#);
    let errors = content_errors(&split(&[TABLE_CONTENT, &list]));
    assert_eq!(
        errors,
        [ConfigError::TreeDataList {
            view: "arbre".into(),
            segment: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`arbre`") && message.contains("`personnes` is a list"),
        "{message}"
    );
    let unknown = tree_content(r#", "data": "/anuaire""#);
    let nested = split(&[
        TABLE_CONTENT,
        &split_with_id("droite", &[EMPTY_CONTENT, &unknown]),
    ]);
    let errors = content_errors(&nested);
    assert!(
        matches!(&errors[..], [ConfigError::UnknownDataSegment { view, segment, .. }]
            if view == "arbre" && segment == "anuaire"),
        "{errors:?}"
    );
}

/// Scenarios "Trop de niveaux" and "Valeur par défaut".
#[test]
fn levels_of_a_tree() {
    let errors = content_errors(&tree_content(r#", "data": "/", "expandLevels": 11"#));
    assert_eq!(
        errors,
        [ConfigError::ExpandLevels {
            view: "arbre".into(),
            value: 11
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`arbre`") && message.contains("`expandLevels` 11"),
        "{message}"
    );
    let checked = with_content(&tree_content(r#", "data": "/", "expandLevels": 10"#))
        .check(&directory_model())
        .expect("10 levels");
    assert_eq!(checked_tree(&checked).expand_levels, 10);
    let checked = with_content(&tree_content(r#", "data": "/""#))
        .check(&directory_model())
        .expect("default");
    assert_eq!(checked_tree(&checked).expand_levels, 1);
    // Both errors of a tree are reported.
    let errors = content_errors(&tree_content(r#", "data": "/anuaire", "expandLevels": 12"#));
    assert_eq!(errors.len(), 2, "{errors:?}");
}

/// The children of a tree, as paths of reference names.
fn child_paths(model: &Model, tree: Option<&Vec<CheckedTreeChild>>) -> Vec<Vec<String>> {
    tree.expect("tree")
        .iter()
        .map(|child| {
            assert!(!child.inline && child.when.is_none());
            child
                .links
                .iter()
                .map(|&link| model.reference(link).name().to_owned())
                .collect()
        })
        .collect()
}

/// Scenario "Présentation avec arbre seul", and the presentations of the directory.
#[test]
fn presentation_with_a_tree_only() {
    let model = directory_model();
    let checked = with_presentations(
        r#"[ { "class": "Racine", "tree": { "children": [ { "path": "annuaire" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    let presentation = &checked.presentations()[&racine];
    assert_eq!(
        child_paths(&model, presentation.tree.as_ref()),
        [["annuaire"]]
    );
    assert_eq!(presentation.label, None);
    assert_eq!(presentation.table, None);
    assert_eq!(presentation.form, None);

    let checked = AppFile::parse(&test_file("annuaire/app.json"))
        .expect("parse")
        .check(&model)
        .expect("check");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(
        child_paths(&model, checked.presentations()[&annuaire].tree.as_ref()),
        [["personnes"]]
    );
    assert_eq!(
        checked.tree_children(&model, SetId::DEFAULT, annuaire),
        [model.class(annuaire).reference("personnes").expect("ref")]
    );
    assert_eq!(
        checked.presentations()[&personne].label,
        model
            .class(personne)
            .attribute("nom")
            .map(|attr| CheckedLabel::Value(Shown::Attribute(attr)))
    );
}

/// Scenario "Aucun enfant".
#[test]
fn tree_without_children() {
    let model = directory_model();
    let checked = with_presentations(r#"[ { "class": "Annuaire", "tree": { "children": [] } } ]"#)
        .check(&model)
        .expect("check");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    assert_eq!(checked.presentations()[&annuaire].tree, Some(vec![]));
}

/// Scenarios "Référence inconnue", "Attribut cité comme enfant" and "Référence en double".
#[test]
fn wrong_children_of_a_tree() {
    let errors = presentation_errors(
        r#"[ { "class": "Annuaire", "tree": { "children": [ { "path": "personne" } ] } },
             { "class": "Personne", "tree": { "children": [ { "path": "nom" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [
            ConfigError::UnknownTreeChild {
                class: "Annuaire".into(),
                path: "personne".into(),
                segment: "personne".into(),
                owner: "Annuaire".into()
            },
            ConfigError::UnknownTreeChild {
                class: "Personne".into(),
                path: "nom".into(),
                segment: "nom".into(),
                owner: "Personne".into()
            }
        ]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Annuaire`") && message.contains("`personne`"),
        "{message}"
    );
    let errors = presentation_errors(
        r#"[ { "class": "Annuaire", "tree": { "children": [
               { "path": "personnes" }, { "path": "personnes" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::DuplicateTreeChild {
            class: "Annuaire".into(),
            path: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Annuaire`") && message.contains("`personnes`"),
        "{message}"
    );
}

/// Scenario "Liste avant le dernier maillon", then a path of several links, and a link unknown
/// in the class reached.
#[test]
fn path_of_a_tree_child() {
    let errors = presentation_errors(
        r#"[ { "class": "Racine", "tree": { "children": [
               { "path": "annuaire.personnes.nom" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::TreeChildList {
            class: "Racine".into(),
            path: "annuaire.personnes.nom".into(),
            segment: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Racine`") && message.contains("`annuaire.personnes.nom`"),
        "{message}"
    );

    // No tree view in `VALID`: a path of several links is accepted.
    let model = directory_model();
    let checked = with_presentations(
        r#"[ { "class": "Racine", "tree": { "children": [ { "path": "annuaire.personnes" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    assert_eq!(
        child_paths(&model, checked.presentations()[&racine].tree.as_ref()),
        [["annuaire", "personnes"]]
    );

    let errors = presentation_errors(
        r#"[ { "class": "Racine", "tree": { "children": [ { "path": "annuaire.personne" } ] } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::UnknownTreeChild {
            class: "Racine".into(),
            path: "annuaire.personne".into(),
            segment: "personne".into(),
            owner: "Annuaire".into()
        }]
    );
}

/// Scenario "Ancienne clé": the key `reference` of a child, as in format 0.20, is refused.
#[test]
fn old_key_of_a_tree_child() {
    let message = AppFile::parse(&VALID.replace(
        r#""presentations": {}, "labels""#,
        r#""presentations": { "items": [ { "class": "Annuaire",
               "tree": { "children": [ { "reference": "personnes" } ] } } ] }, "labels""#,
    ))
    .expect_err("reference")
    .to_string();
    assert!(message.contains("`reference`"), "{message}");
}

/// Scenarios "Attribut inconnu" and "Attribut booléen" of the label.
#[test]
fn wrong_label() {
    let errors = presentation_errors(
        r#"[ { "class": "Personne", "label": { "path": "nmo" } },
             { "class": "Annuaire", "label": { "path": "nom" } } ]"#,
    );
    assert_eq!(
        errors,
        [
            ConfigError::UnknownLabelAttribute {
                class: "Personne".into(),
                path: "nmo".into()
            },
            ConfigError::UnknownLabelAttribute {
                class: "Annuaire".into(),
                path: "nom".into()
            }
        ]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Personne`") && message.contains("`nmo`"),
        "{message}"
    );
    let errors = presentation_errors(
        r#"[ { "class": "Personne", "label": { "path": "contact_autorise" } } ]"#,
    );
    assert_eq!(
        errors,
        [ConfigError::BooleanLabel {
            class: "Personne".into(),
            path: "contact_autorise".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`Personne`") && message.contains("`contact_autorise`"),
        "{message}"
    );
}

/// Scenarios "Libellé sans attribut" and "Attribut et gabarit à la fois".
#[test]
fn label_without_attribute() {
    for label in ["{}", r#"{ "path": "nom", "text": "libelle-personne" }"#] {
        let errors = presentation_errors(&format!(
            r#"[ {{ "class": "Personne", "label": {label} }} ]"#
        ));
        assert_eq!(
            errors,
            [ConfigError::LabelPathOrText {
                class: "Personne".into()
            }],
            "{label}"
        );
        let message = errors[0].to_string();
        assert!(
            message.contains("`Personne`")
                && message.contains("`path`")
                && message.contains("`text`"),
            "{message}"
        );
    }
}

/// `VALID` in French and English, whose presentation of `Personne` has the label template
/// `libelle-personne`, of text `fr` in French and `en` in English (`None`: no text).
fn with_template(fr: Option<&str>, en: Option<&str>) -> AppFile {
    let texts: Vec<(&str, &str)> = [("fr", fr), ("en", en)]
        .into_iter()
        .filter_map(|(lang, text)| Some((lang, text?)))
        .collect();
    let mut app = with_text("libelle-personne", &texts);
    app.presentations = with_presentations(
        r#"[ { "class": "Personne", "label": { "text": "libelle-personne" } } ]"#,
    )
    .presentations;
    app
}

/// The errors of the check of [`with_template`], against the model of the directory.
fn template_errors(fr: Option<&str>, en: Option<&str>) -> Vec<ConfigError> {
    check_errors(&with_template(fr, en), &directory_model())
}

/// Scenario "Gabarit valide", and the template part of the scenario "Clé d'un gabarit et clé du
/// texte d'une valeur" of `labels`: the key of a template is free.
#[test]
fn valid_template() {
    let model = directory_model();
    let checked = with_template(Some("{prenom} {nom}"), Some("{prenom} {nom}"))
        .check(&model)
        .expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let personne = model.class_id("Personne").expect("Personne");
    let attr = |name| {
        CheckedPiece::Value(Shown::Attribute(
            model.class(personne).attribute(name).expect(name),
        ))
    };
    let expected = vec![CheckedPart {
        italic: false,
        pieces: vec![attr("prenom"), CheckedPiece::Text(" ".into()), attr("nom")],
    }];
    assert_eq!(
        checked.presentations()[&personne].label,
        Some(CheckedLabel::Template(CheckedTemplate {
            key: "libelle-personne".into(),
            by_language: vec![Some(expected.clone()), Some(expected)],
        }))
    );
    // Without a text in a language: nothing to check there, nothing to show.
    let checked = with_template(Some("{nom}"), None)
        .check(&model)
        .expect("check");
    let Some(CheckedLabel::Template(template)) = &checked.presentations()[&personne].label else {
        panic!("a template");
    };
    assert_eq!(template.by_language[1], None);
}

/// Scenario "Attribut inconnu dans une langue".
#[test]
fn unknown_attribute_in_a_language() {
    let errors = template_errors(Some("{prenom} {nom}"), Some("{first} {nom}"));
    assert_eq!(
        errors,
        [ConfigError::UnknownTemplateAttribute {
            class: "Personne".into(),
            key: "libelle-personne".into(),
            lang: "en".into(),
            path: "first".into(),
        }]
    );
    let message = errors[0].to_string();
    for cited in ["`Personne`", "`libelle-personne`", "(en)", "`first`"] {
        assert!(message.contains(cited), "{message}");
    }
}

/// Scenario "Attribut booléen cité".
#[test]
fn boolean_attribute_in_a_template() {
    let errors = template_errors(Some("{nom} {contact_autorise}"), None);
    assert_eq!(
        errors,
        [ConfigError::BooleanTemplateAttribute {
            class: "Personne".into(),
            key: "libelle-personne".into(),
            lang: "fr".into(),
            path: "contact_autorise".into(),
        }]
    );
    let message = errors[0].to_string();
    for cited in [
        "`Personne`",
        "`libelle-personne`",
        "(fr)",
        "`contact_autorise`",
    ] {
        assert!(message.contains(cited), "{message}");
    }
}

/// Scenarios "Accolade seule" and "Accolades doublées".
#[test]
fn braces_of_a_template() {
    let errors = template_errors(Some("{nom"), None);
    assert_eq!(
        errors,
        [ConfigError::InvalidTemplate {
            class: "Personne".into(),
            key: "libelle-personne".into(),
            lang: "fr".into(),
            text: "{nom".into(),
        }]
    );
    let message = errors[0].to_string();
    for cited in ["`Personne`", "`libelle-personne`", "(fr)", "`{nom`"] {
        assert!(message.contains(cited), "{message}");
    }
    // Each language is checked: both errors are reported.
    assert_eq!(template_errors(Some("}"), Some("{}")).len(), 2);
    with_template(Some("{{{nom}}}"), None)
        .check(&directory_model())
        .expect("doubled braces");
}

/// Scenarios "Partie en italique", "Balise non fermée", "Balise fermée sans être ouverte",
/// "Balises imbriquées" and "Attribut inconnu en italique".
#[test]
fn italics_of_a_template() {
    let checked = with_template(Some("{nom} <i><- {prenom}</i>"), None)
        .check(&directory_model())
        .expect("a part in italics");
    let personne = directory_model().class_id("Personne").expect("Personne");
    let Some(CheckedLabel::Template(template)) = &checked.presentations()[&personne].label else {
        panic!("a template");
    };
    let parts = template.by_language[0].as_ref().expect("a French text");
    assert!(!parts[0].italic && parts[1].italic, "{parts:?}");
    assert!(
        matches!(
            parts[1].pieces[..],
            [CheckedPiece::Text(_), CheckedPiece::Value(_)]
        ),
        "{parts:?}"
    );

    for (text, tag) in [
        ("{nom} <i>{prenom}", "<i>"),
        ("{nom}</i>", "</i>"),
        ("<i>{nom} <i>{prenom}</i></i>", "<i>"),
    ] {
        let errors = template_errors(Some(text), None);
        assert_eq!(
            errors,
            [ConfigError::InvalidTemplate {
                class: "Personne".into(),
                key: "libelle-personne".into(),
                lang: "fr".into(),
                text: tag.into(),
            }],
            "{text}"
        );
    }
    assert_eq!(
        template_errors(Some("{nom} <i>{first}</i>"), None),
        [ConfigError::UnknownTemplateAttribute {
            class: "Personne".into(),
            key: "libelle-personne".into(),
            lang: "fr".into(),
            path: "first".into(),
        }]
    );
}

/// Scenario "Attribut hérité" of the label.
#[test]
fn inherited_label() {
    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(r#"[ { "class": "Employe", "label": { "path": "nom" } } ]"#)
        .check(&model)
        .expect("check");
    let employe = model.class_id("Employe").expect("Employe");
    let personne = model.class_id("Personne").expect("Personne");
    let Some(CheckedLabel::Value(Shown::Attribute(label))) =
        checked.presentations()[&employe].label
    else {
        panic!("an attribute");
    };
    assert_eq!(label.owner(), personne);
}
