//! The lookup of the labels in the current language, with the inheritance of the attributes and
//! the `#key#` form of a missing label.
//!
//! The labels shown by a table (headers, enum literals) are looked up once, when the table is
//! created: the missing keys are gathered there, once each, and logged at the `WARN` level.
//! They are names of the configuration, not data of the user.

use std::cell::OnceCell;
use std::sync::Arc;

use ortelia_config::{CheckedFeature, Labels, Quantity, Shown};
use ortelia_model::document::OwnedValue;
use ortelia_model::elements::Element;
use ortelia_model::metamodel::{
    AttrId, AttrType, Attribute, ClassId, EnumId, Model, RefId, UnitFrom,
};
use ortelia_model::validation::Feature;
use tracing::warn;

use crate::texts::{Catalog, Message, TextLanguage};
use crate::units::{KnownUnits, ShownUnit, UnitList, UnitPick, UnitSource, UnitsInForce};

/// Looks labels up in one language, and gathers the keys it did not find.
#[derive(Debug)]
pub struct LabelLookup<'a> {
    labels: &'a Labels,
    model: &'a Model,
    lang: &'a str,
    /// The units shown; `None`: those of the model, as they are written.
    units: Option<UnitsInForce<'a>>,
    /// Those that the data may name, then those of the coordinates, made for the first attribute that
    /// needs them.
    known_units: [OnceCell<Arc<KnownUnits>>; 2],
    /// The texts of Ortelia, for the labels of its quantities.
    texts: Option<(&'a Catalog, TextLanguage)>,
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
            units: None,
            known_units: Default::default(),
            texts: None,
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

    /// The same lookup, which shows the values in the units `units`: for all that shows values or
    /// their units. Not needed for the labels of objects, which keep the unit of the model.
    #[must_use]
    pub(crate) fn with_units(self, units: UnitsInForce<'a>) -> LabelLookup<'a> {
        LabelLookup {
            units: Some(units),
            ..self
        }
    }

    /// Shows the coordinates in the unit of name `name` from now on, whatever the units say; `None`:
    /// as they say.
    pub(crate) fn show_coordinates(&mut self, name: Option<&str>) {
        self.units = self.units.map(|units| units.with_coordinates(name));
    }

    /// The same lookup, which knows the texts of Ortelia: the labels of its quantities, for a menu
    /// or a list of units, and those of the booleans.
    #[must_use]
    pub(crate) fn with_texts(self, texts: (&'a Catalog, TextLanguage)) -> LabelLookup<'a> {
        LabelLookup {
            texts: Some(texts),
            ..self
        }
    }

    /// The label of `quantity`: that of the application, else that of Ortelia, or else its name.
    pub(crate) fn quantity(&mut self, quantity: &Quantity) -> String {
        let name = &quantity.name;
        match (&quantity.label, self.texts) {
            (Some(key), _) => self.key(key),
            (None, Some((catalog, language))) => {
                catalog.text(language, &Message::QuantityName { name })
            }
            (None, None) => name.clone(),
        }
    }

    /// The units that a field proposes; none without units.
    pub(crate) fn unit_list(&mut self) -> UnitList {
        let units = self.units;
        units.map_or_else(UnitList::default, |units| {
            UnitList::new(units.catalog(), self)
        })
    }

    /// Where the unit of the values of `feature` is read, if it is in the data.
    pub(crate) fn unit_from(&self, feature: Feature) -> Option<UnitFrom> {
        match feature {
            Feature::Attribute(attr) => self.model.attribute(attr).unit_from(),
            Feature::Reference(_) => None,
        }
    }

    /// The unit in which a bound of `feature` is shown, for an object whose unit has the name
    /// `name` if it is read in the data.
    pub(crate) fn bound_unit<'s>(
        &'s self,
        feature: Feature,
        name: Option<&'s str>,
    ) -> ShownUnit<'s> {
        if self.unit_from(feature).is_none() {
            return self.unit(feature, None);
        }
        (self.units.zip(name)).map_or_else(ShownUnit::default, |(units, name)| units.named(name))
    }

    /// The unit in which the values of `feature` are shown, `imposed` being the name of the one
    /// that a field or a column declares; none for a reference.
    pub(crate) fn unit(&self, feature: Feature, imposed: Option<&str>) -> ShownUnit<'a> {
        let Feature::Attribute(attr) = feature else {
            return ShownUnit::default();
        };
        let attribute = self.model.attribute(attr);
        match self.units {
            Some(units) => units.of(attribute, imposed),
            None => ShownUnit::as_written(attribute.unit()),
        }
    }

    /// What shows the values of `feature` in the units of the data; `None` if its unit is that of the
    /// model, or for the labels of objects, which show a number alone.
    pub(crate) fn unit_source(&self, feature: Feature) -> Option<UnitSource> {
        let Feature::Attribute(attr) = feature else {
            return None;
        };
        let units = self.units?;
        UnitSource::new(self.model.attribute(attr), || {
            self.known_units(units, false)
        })
    }

    /// The units of the catalogue among which that of the values of `attr` is looked up, whether the
    /// model or the data tell it; `None` for the labels of objects.
    pub(crate) fn number_units(&self, attr: AttrId) -> Option<Arc<KnownUnits>> {
        let is_coordinate = self.model.attribute(attr).coordinate().is_some();
        Some(self.known_units(self.units?, is_coordinate))
    }

    /// The units among which the user chooses that of the values of `attr`, for a field alone, and
    /// the name of its own; `None` if the catalogue does not know it, or if it is read in the data.
    pub(crate) fn unit_pick(&self, attr: AttrId) -> Option<UnitPick> {
        let units = self.units?;
        let attribute = self.model.attribute(attr);
        units.catalog().of_attribute(attribute)?;
        let own = attribute.unit()?;
        Some(UnitPick {
            own: own.to_owned(),
            known: self.number_units(attr)?,
        })
    }

    /// Those of the coordinates, or the others: computed once for all the attributes.
    fn known_units(&self, units: UnitsInForce<'_>, coordinates: bool) -> Arc<KnownUnits> {
        let known = &self.known_units[usize::from(coordinates)];
        let known = known.get_or_init(|| Arc::new(units.known_units(coordinates)));
        Arc::clone(known)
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

    /// The labels of the literals of the enum type of `attribute`, in their order; the texts of
    /// `false` and of `true` for a list of booleans, a single one being shown by a box; none for
    /// another type.
    pub fn literals(&mut self, attribute: &Attribute) -> Vec<String> {
        match (attribute.attr_type(), self.texts) {
            (AttrType::Enum(id), _) => (0..self.model.enum_type(id).literals().len())
                .map(|index| self.literal(id, index))
                .collect(),
            (AttrType::Boolean, Some((catalog, language))) if attribute.is_many() => {
                [Message::ValueFalse, Message::ValueTrue]
                    .map(|message| catalog.text(language, &message))
                    .to_vec()
            }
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
mod tests;
