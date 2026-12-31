//! The colours of the points of a chart: those of the styles that the section `style` of its series
//! gives to their objects.

use ortelia_config::{CheckedStyle, CheckedStyleSection, Color};
use ortelia_model::condition::Evaluator;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;

/// The colour of a style for what is not a text: that of its text, else that of its background.
pub(super) fn color_of(style: CheckedStyle) -> Option<Color> {
    style.color.or(style.background)
}

/// The points of a colour.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ColoredRanks {
    pub(super) color: Color,
    /// Their ranks, in order.
    pub(super) ranks: Vec<usize>,
}

/// The points `objects` to which `section` gives a colour, in the order to draw them: those of the
/// first rule last, above the others.
pub(super) fn colored(
    section: &CheckedStyleSection,
    store: &Store,
    objects: impl Iterator<Item = ObjectId>,
) -> Vec<ColoredRanks> {
    // The points of each rule, then those for which none holds; `None`: of the colour of the line.
    let mut found: Vec<Option<ColoredRanks>> = (section.rules.iter())
        .map(|&(_, style)| Some(style))
        .chain([section.default_style])
        .map(|style| {
            let color = style.and_then(color_of)?;
            let ranks = Vec::new();
            Some(ColoredRanks { color, ranks })
        })
        .collect();
    if found.iter().all(Option::is_none) {
        return Vec::new();
    }
    let mut evaluator = Evaluator::new(store);
    for (rank, object) in objects.enumerate() {
        let mut rules = section.rules.iter();
        let rule =
            rules.position(|(condition, _)| evaluator.holds(condition, object, &Edits::default()));
        if let Some(colored) = &mut found[rule.unwrap_or(section.rules.len())] {
            colored.ranks.push(rank);
        }
    }
    (found.into_iter().rev().flatten())
        .filter(|colored| !colored.ranks.is_empty())
        .collect()
}
