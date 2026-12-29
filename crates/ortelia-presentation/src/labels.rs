//! The lookup of the labels in the current language, with the inheritance of the attributes and
//! the `#key#` form of a missing label.
//!
//! The labels shown by a table (headers, enum literals) are looked up once, when the table is
//! created: the missing keys are gathered there, once each, and logged at the `WARN` level.
//! They are names of the configuration, not data of the user.

use ortelia_config::{CheckedFeature, Labels, Shown};
use ortelia_model::document::OwnedValue;
use ortelia_model::elements::Element;
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, EnumId, Model, RefId};
use tracing::warn;

/// Looks labels up in one language, and gathers the keys it did not find.
#[derive(Debug)]
pub struct LabelLookup<'a> {
    labels: &'a Labels,
    model: &'a Model,
    lang: &'a str,
    missing: Vec<String>,
    /// `true`: a missing key is neither logged nor gathered (see [`LabelLookup::quiet`]).
    quiet: bool,
}

impl<'a> LabelLookup<'a> {
    pub fn new(labels: &'a Labels, model: &'a Model, lang: &'a str) -> LabelLookup<'a> {
        LabelLookup {
            labels,
            model,
            lang,
            missing: Vec::new(),
            quiet: false,
        }
    }

    /// A lookup that neither logs nor gathers the keys it does not find: for the texts computed
    /// at each frame (the problems of a form), where a missing key would be logged again and
    /// again. It still gives the `#key#` form.
    pub fn quiet(labels: &'a Labels, model: &'a Model, lang: &'a str) -> LabelLookup<'a> {
        LabelLookup {
            quiet: true,
            ..LabelLookup::new(labels, model, lang)
        }
    }

    /// The label of an attribute shown with `class`: the one that `class` gives it, else that of
    /// its nearest super class that gives one, up to the class that declares the attribute.
    /// Missing, `#Class.attr#`, with the name of `class`.
    pub fn attribute(&mut self, class: ClassId, attr: AttrId) -> String {
        self.feature(class, Element::Attribute(attr))
    }

    /// The label of a reference shown with `class`, looked up in the same way.
    pub fn reference(&mut self, class: ClassId, reference: RefId) -> String {
        self.feature(class, Element::Reference(reference))
    }

    /// The label of a value shown for the objects of `class`: that of its attribute, or of its
    /// non-containment reference.
    pub fn shown(&mut self, class: ClassId, shown: Shown) -> String {
        match shown {
            Shown::Attribute(attr) => self.attribute(class, attr),
            Shown::Link(reference) => self.reference(class, reference),
        }
    }

    /// The label of `element`, an attribute or a reference of `class`, inherited or not.
    fn feature(&mut self, class: ClassId, element: Element) -> String {
        match self.feature_text(class, element) {
            Some(text) => text.to_owned(),
            None => {
                let name = element.name(self.model);
                self.missing_label(format!("{}.{name}", self.model.class_name(class)))
            }
        }
    }

    /// The label of a reference shown with `class`, or else its name.
    pub fn reference_or_name(&self, class: ClassId, reference: RefId) -> String {
        self.feature_text(class, Element::Reference(reference))
            .unwrap_or_else(|| self.model.reference(reference).name())
            .to_owned()
    }

    fn feature_text(&self, class: ClassId, element: Element) -> Option<&'a str> {
        // The class shown, then its ancestors, the nearest first, among them the class that
        // declares the element; those above it have no label for it.
        let mut tried = std::iter::once(class).chain(self.model.class(class).ancestors());
        tried.find_map(|class| self.labels.element(self.lang, element, Some(class)))
    }

    /// The label of the literal `index` of an enum, or `#Enum.LITERAL#`.
    pub fn literal(&mut self, enum_id: EnumId, index: usize) -> String {
        let literal = u32::try_from(index).expect("the index of a literal");
        let element = Element::Literal(enum_id, literal);
        if let Some(text) = self.labels.element(self.lang, element, None) {
            return text.to_owned();
        }
        let name = &self.model.enum_type(enum_id).literals()[index];
        self.missing_label(format!("{}.{name}", self.model.enum_name(enum_id)))
    }

    /// The labels of the literals of an enum type, in their order; none for another type.
    pub fn literals(&mut self, attr_type: AttrType) -> Vec<String> {
        match attr_type {
            AttrType::Enum(id) => (0..self.model.enum_type(id).literals().len())
                .map(|index| self.literal(id, index))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The label of a class, or else its name: a class is named by its label where one is given
    /// (the list of the classes of a content), and a missing label is not an error.
    pub fn class(&self, class: ClassId) -> String {
        // Without label, its written name: a homonym is told apart.
        self.class_text(class)
            .map_or_else(|| self.model.class_name(class).into_owned(), str::to_owned)
    }

    /// The label of a class, or `#Class#` with its written name.
    pub fn class_label(&mut self, class: ClassId) -> String {
        match self.class_text(class) {
            Some(text) => text.to_owned(),
            None => self.missing_label(self.model.class_name(class).into_owned()),
        }
    }

    fn class_text(&self, class: ClassId) -> Option<&'a str> {
        self.labels.element(self.lang, Element::Class(class), None)
    }

    /// The text cited by `key` (title of the window or of a group, label of an action, fixed
    /// text…), or `#key#`.
    pub fn key(&mut self, key: &str) -> String {
        match self.labels.text(self.lang, key) {
            Some(text) => text.to_owned(),
            None => self.missing_label(key.to_owned()),
        }
    }

    /// The values described by `feature` with their texts, in its order (`#key#` for a missing
    /// text); none without description.
    pub fn value_texts(&mut self, feature: Option<&CheckedFeature>) -> Vec<(OwnedValue, String)> {
        feature
            .into_iter()
            .flat_map(|feature| &feature.values)
            .map(|(value, key)| (value.clone(), self.key(key)))
            .collect()
    }

    /// The keys not found, in the order of the lookups, each once.
    pub fn missing(&self) -> &[String] {
        &self.missing
    }

    /// The language of the lookups.
    pub fn lang(&self) -> &str {
        self.lang
    }

    /// Records a missing key, the first time, and gives its `#key#` form.
    fn missing_label(&mut self, key: String) -> String {
        let shown = format!("#{key}#");
        if !self.quiet && !self.missing.contains(&key) {
            warn!(key = %key, lang = %self.lang, "missing label");
            self.missing.push(key);
        }
        shown
    }
}

/// The label of an attribute followed by its unit between parentheses, if it has one: the
/// header of a column, the label of a field (`Taille (m)`).
pub fn with_unit(label: String, unit: Option<&str>) -> String {
    match unit {
        Some(unit) => format!("{label} ({unit})"),
        None => label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ortelia_config::AppFile;
    use ortelia_model::metamodel::ModelFile;

    /// `Employe` inherits from `Personne`.
    const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p",
        "classes": [
          { "name": "Racine", "references": [
              { "name": "employes", "type": "Employe", "upperBound": -1 } ] },
          { "name": "Personne", "attributes": [
              { "name": "nom", "type": "String" }, { "name": "prenom", "type": "String" } ] },
          { "name": "Employe", "superClass": "Personne", "attributes": [
              { "name": "situation", "type": "Situation" } ] } ],
        "enums": [ { "name": "Situation", "literals": [ { "name": "MARIE" }, { "name": "VEUF" } ] } ] } ] }"#;

    fn model() -> Model {
        Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile")
    }

    /// The labels of an `app.json`, each one given by its name, its language and its text: that
    /// of the element `name` (`name/Class` for the subclass `Class`), or the text of key `name` for
    /// a name that starts with `-`.
    fn labels(model: &Model, labels: &[(&str, &str, &str)]) -> Labels {
        let labels: Vec<String> = (labels.iter())
            .map(|(name, lang, text)| {
                let kind = match (name.strip_prefix('-'), name.split_once('/')) {
                    (Some(key), _) => format!(r#""_type_": "TextLabel", "key": "{key}""#),
                    (None, Some((name, class))) => format!(
                        r#""_type_": "ElementLabel", "element": "{name}", "class": "{class}""#
                    ),
                    (None, None) => format!(r#""_type_": "ElementLabel", "element": "{name}""#),
                };
                format!(r#"{{ {kind}, "texts": [ {{ "lang": "{lang}", "text": "{text}" }} ] }}"#)
            })
            .collect();
        let labels = labels.join(", ");
        let text = format!(
            r#"{{ "formatVersion": "0.48", "id": "a", "name": "A", "presentations": {{}}, "icons": {{}}, "actions": {{}},
                 "labels": {{ "languages": [{{ "code": "fr" }}, {{ "code": "en" }}],
                     "items": [ {labels} ] }},
                 "model": {{ "file": "m.model.json", "root": "Racine" }},
                 "window": {{ "content": {{ "_type_": "View", "id": "v",
                     "widget": {{ "_type_": "Table", "data": "/employes" }} }} }} }}"#
        );
        AppFile::parse(&text)
            .expect("parse")
            .check(model)
            .expect("check")
            .labels
    }

    fn ids(model: &Model) -> (ClassId, ClassId, AttrId) {
        let personne = model.class_id("Personne").expect("Personne");
        let employe = model.class_id("Employe").expect("Employe");
        let nom = model.class(personne).attribute("nom").expect("nom");
        (personne, employe, nom)
    }

    /// Scenario "Sous-classe qui renomme".
    #[test]
    fn subclass_that_renames() {
        let model = model();
        let labels = labels(
            &model,
            &[
                ("Personne.nom", "fr", "Nom"),
                ("Personne.nom/Employe", "fr", "Nom d'usage"),
            ],
        );
        let (personne, employe, nom) = ids(&model);
        let mut lookup = LabelLookup::new(&labels, &model, "fr");
        assert_eq!(lookup.attribute(employe, nom), "Nom d'usage");
        assert_eq!(lookup.attribute(personne, nom), "Nom");
        assert!(lookup.missing().is_empty());
    }

    /// Scenario "Libellé de la classe mère".
    #[test]
    fn label_of_the_super_class() {
        let model = model();
        let labels = labels(&model, &[("Personne.nom", "fr", "Nom")]);
        let (_, employe, nom) = ids(&model);
        assert_eq!(
            LabelLookup::new(&labels, &model, "fr").attribute(employe, nom),
            "Nom"
        );
    }

    /// Scenarios "Aucun libellé" and "Libellé dans l'autre langue seulement": the key of the
    /// class shown, between `#`, even when another language has a label.
    #[test]
    fn missing_label() {
        // Reaches `warn!("missing label")`, which another test captures: see `lock_log_tests`.
        let _lock = crate::test_support::lock_log_tests();
        let model = model();
        let labels = labels(&model, &[("Personne.prenom", "en", "First")]);
        let (personne, employe, _) = ids(&model);
        let prenom = model.class(personne).attribute("prenom").expect("prenom");
        let mut lookup = LabelLookup::new(&labels, &model, "fr");
        assert_eq!(lookup.attribute(personne, prenom), "#Personne.prenom#");
        assert_eq!(lookup.attribute(employe, prenom), "#Employe.prenom#");
        assert_eq!(lookup.missing(), ["Personne.prenom", "Employe.prenom"]);
        assert_eq!(
            LabelLookup::new(&labels, &model, "en").attribute(personne, prenom),
            "First"
        );
    }

    /// The literals of an enum, found or missing; each missing key is recorded once.
    #[test]
    fn literals() {
        let _lock = crate::test_support::lock_log_tests();
        let model = model();
        let labels = labels(&model, &[("Situation.MARIE", "fr", "Marié(e)")]);
        let employe = model.class_id("Employe").expect("Employe");
        let situation = model.class(employe).attribute("situation").expect("attr");
        let ortelia_model::metamodel::AttrType::Enum(id) = model.attribute(situation).attr_type()
        else {
            panic!("enum")
        };
        let mut lookup = LabelLookup::new(&labels, &model, "fr");
        assert_eq!(lookup.literal(id, 0), "Marié(e)");
        assert_eq!(lookup.literal(id, 1), "#Situation.VEUF#");
        assert_eq!(lookup.literal(id, 1), "#Situation.VEUF#");
        assert_eq!(lookup.missing(), ["Situation.VEUF"]);
    }

    /// A text, found or missing; a missing key looked up twice is recorded once. Scenario "Élément
    /// cité comme un texte": a key does not designate an element.
    #[test]
    fn texts() {
        let _lock = crate::test_support::lock_log_tests();
        let model = model();
        let labels = labels(
            &model,
            &[("-aide", "fr", "Aide"), ("Personne", "fr", "Une personne")],
        );
        let mut lookup = LabelLookup::new(&labels, &model, "fr");
        assert_eq!(lookup.key("aide"), "Aide");
        assert_eq!(lookup.key("Personne"), "#Personne#");
        assert_eq!(lookup.key("Personne"), "#Personne#");
        assert_eq!(lookup.missing(), ["Personne"]);
        assert_eq!(lookup.class(ids(&model).0), "Une personne");
    }

    /// The unit follows the label between parentheses.
    #[test]
    fn label_with_unit() {
        assert_eq!(with_unit("Taille".into(), Some("m")), "Taille (m)");
        assert_eq!(with_unit("Nom".into(), None), "Nom");
    }

    /// Scenario "Nom qualifié" (`labels`): two classes `Personne`, each with its own labels;
    /// the key of a missing label is the written name.
    #[test]
    fn qualified_keys() {
        let _lock = crate::test_support::lock_log_tests();
        let text = r#"{ "formatVersion": "0.10", "packages": [
            { "name": "annuaire", "classes": [
                { "name": "Racine", "references": [
                    { "name": "employes", "type": "rh.Personne", "upperBound": -1 } ] },
                { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] } ],
              "enums": [ { "name": "Etat", "literals": [ { "name": "ACTIF" } ] } ] },
            { "name": "rh", "classes": [
                { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] } ],
              "enums": [ { "name": "Etat", "literals": [ { "name": "ACTIF" } ] } ] } ] }"#;
        let model = Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile");
        let labels = labels(
            &model,
            &[
                ("rh.Personne", "fr", "Salarié"),
                ("rh.Personne.nom", "fr", "Nom du salarié"),
                ("rh.Etat.ACTIF", "fr", "En poste"),
            ],
        );
        let rh = model.find_class("rh.Personne").expect("rh.Personne");
        let annuaire = model.find_class("annuaire.Personne").expect("annuaire");
        let nom = |class: ClassId| model.class(class).attribute("nom").expect("nom");
        let etat = |name: &str| model.find_enum(name).expect("Etat");
        let mut lookup = LabelLookup::new(&labels, &model, "fr");
        assert_eq!(lookup.class(rh), "Salarié");
        assert_eq!(lookup.class_label(rh), "Salarié");
        assert_eq!(lookup.attribute(rh, nom(rh)), "Nom du salarié");
        assert_eq!(lookup.literal(etat("rh.Etat"), 0), "En poste");
        // Without label: the written names, qualified.
        assert_eq!(lookup.class(annuaire), "annuaire.Personne");
        assert_eq!(
            lookup.attribute(annuaire, nom(annuaire)),
            "#annuaire.Personne.nom#"
        );
        assert_eq!(
            lookup.literal(etat("annuaire.Etat"), 0),
            "#annuaire.Etat.ACTIF#"
        );
    }
}
