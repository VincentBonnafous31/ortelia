//! The check of a chart: its list, the class and the attributes of its series and of its gaps, the
//! value and the unit of its thresholds, and the styles of its points and of its lines.

use ortelia_model::metamodel::{AttrId, AttrType, Attribute, ClassId, Model};

use super::checked::{
    CheckedChartView, CheckedGap, CheckedSeries, CheckedThreshold, CheckedView, ThresholdLevel,
};
use super::paths::{Crossing, can_contain};
use super::window::{WindowScope, check_list_data, check_receives, check_start, find_widget_class};
use crate::app::{
    AttributeThresholdDef, ChartWidget, FixedThresholdDef, GapDef, SeriesDef, ThresholdDef,
};
use crate::error::ConfigError;
use crate::location::Errors;
use crate::style::StyleHolder;
use crate::units::UnitCatalog;

/// Checks a chart. `None` if an error was found, or if its data cannot be followed for lack of a
/// root (an error already reported).
pub(super) fn check_chart(
    view: String,
    chart: &ChartWidget,
    model: &Model,
    root: Option<ClassId>,
    window: &mut WindowScope<'_>,
    errors: &mut Errors<'_>,
) -> Option<CheckedView> {
    let error_count = errors.len();
    let keys = [
        ("followSelection", chart.follow_selection.is_some()),
        ("from", chart.from.is_some()),
    ];
    check_receives(&view, &keys, &chart.receive, errors);
    // A second one would be a line without a name.
    if chart.series.len() != 1 {
        let (view, count) = (view.clone(), chart.series.len());
        errors.push("series", ConfigError::ChartSeriesCount { view, count });
    }
    let (from, start) = check_start(&view, chart.from.as_deref(), model, root, errors)?;
    // The values of several objects would make one line.
    let (data, list) = check_list_data(&view, &chart.data, model, start, Crossing::Single)
        .map_err(|error| errors.push("data", error))
        .ok()?;
    let scope = ChartScope {
        view: &view,
        list,
        model,
    };
    let series: Vec<CheckedSeries> = (chart.series.iter().enumerate())
        .filter_map(|(i, series)| scope.series(&format!("series[{i}]"), series, window, errors))
        .collect();
    let gaps: Vec<CheckedGap> = (chart.gaps.iter().enumerate())
        .filter_map(|(i, gap)| scope.gap(gap, &mut errors.at(&format!("gaps[{i}]"))))
        .collect();
    // Unknown after an error in the series.
    let values = series.first().map(|series| model.attribute(series.y));
    let thresholds: Vec<CheckedThreshold> = (chart.thresholds.iter().enumerate())
        .filter_map(|(i, threshold)| {
            let place = format!("thresholds[{i}]");
            scope.threshold(&place, threshold, values, window, errors)
        })
        .collect();
    (errors.len() == error_count).then_some(CheckedView::Chart(CheckedChartView {
        id: view,
        from,
        data,
        series,
        gaps,
        thresholds,
        follow_selection: chart.follow_selection,
    }))
}

/// Where the names of a chart are looked up.
struct ChartScope<'a> {
    view: &'a str,
    /// The class of the list.
    list: ClassId,
    model: &'a Model,
}

impl ChartScope<'_> {
    /// Checks the series at `place` in the widget, where `errors` is.
    fn series(
        &self,
        place: &str,
        series: &SeriesDef,
        window: &mut WindowScope<'_>,
        errors: &mut Errors<'_>,
    ) -> Option<CheckedSeries> {
        let widget = errors;
        let errors = &mut widget.at(place);
        let class = self.class(&series.class, errors)?;
        // Both are checked, even if the first is wrong.
        let x = self.time(class, "x", &series.x, errors);
        let y = self.number(class, "y", &series.y, errors);
        let holder = StyleHolder::View(self.view);
        // An error of the style is reported: the check of the chart fails, whatever is given here.
        let style = series.style.as_ref().and_then(|style| {
            let place = format!("{place}.style");
            (window.styles).check_section(holder, self.model, class, style, &place, widget)
        });
        Some(CheckedSeries {
            class,
            x: x?,
            y: y?,
            style,
        })
    }

    /// Checks the threshold at `place` in the widget, where `errors` is, among the values of the
    /// attribute `values`.
    fn threshold(
        &self,
        place: &str,
        threshold: &ThresholdDef,
        values: Option<&Attribute>,
        window: &mut WindowScope<'_>,
        errors: &mut Errors<'_>,
    ) -> Option<CheckedThreshold> {
        let errors = &mut errors.at(place);
        let level = match threshold {
            ThresholdDef::FixedThreshold(fixed) => {
                self.fixed_level(fixed, values, window.units, errors)
            }
            ThresholdDef::AttributeThreshold(read) => {
                self.read_level(read, values, window.units, errors)
            }
        };
        let style = threshold.style().and_then(|style| {
            let holder = StyleHolder::View(self.view);
            (window.styles).cite(holder, place, "style", style, errors)
        });
        Some(CheckedThreshold {
            level: level?,
            style,
        })
    }

    /// The level of a fixed threshold, whose unit is of the quantity of `values` as far as the model
    /// tells it.
    fn fixed_level(
        &self,
        fixed: &FixedThresholdDef,
        values: Option<&Attribute>,
        units: &UnitCatalog,
        errors: &mut Errors<'_>,
    ) -> Option<ThresholdLevel> {
        if let Some(values) = values {
            let is_read = values.unit_from().is_some();
            let view = self.view.to_owned();
            let error = match &fixed.unit {
                None => is_read.then_some(ConfigError::ThresholdWithoutUnit { view }),
                Some(name) => {
                    let unit = name.clone();
                    let is_known = units.find(name).is_some();
                    let fits = is_of_quantity(values, name, units) && (is_known || !is_read);
                    (!fits).then_some(match is_known {
                        true => ConfigError::OtherThresholdUnit { view, unit },
                        false => ConfigError::UnknownThresholdUnit { view, unit },
                    })
                }
            };
            if let Some(error) = error {
                errors.push("unit", error);
                return None;
            }
        }
        Some(ThresholdLevel::Fixed {
            label: fixed.label.clone(),
            value: fixed.value,
            unit: fixed.unit.clone(),
        })
    }

    /// The level of a threshold read in an object that contains the list.
    fn read_level(
        &self,
        read: &AttributeThresholdDef,
        values: Option<&Attribute>,
        units: &UnitCatalog,
        errors: &mut Errors<'_>,
    ) -> Option<ThresholdLevel> {
        let of = find_widget_class(self.view, &read.of, "of", self.model, errors)?;
        if !can_contain(self.model, of, self.list) {
            errors.push(
                "of",
                ConfigError::ThresholdClass {
                    view: self.view.to_owned(),
                    class: read.of.clone(),
                    list: self.model.class(self.list).name().to_owned(),
                },
            );
            return None;
        }
        let attr = self.number(of, "path", &read.path, errors)?;
        if let (Some(unit), Some(values)) = (self.model.attribute(attr).unit(), values)
            && !is_of_quantity(values, unit, units)
        {
            let (view, unit) = (self.view.to_owned(), unit.to_owned());
            errors.push("path", ConfigError::OtherThresholdUnit { view, unit });
            return None;
        }
        Some(ThresholdLevel::Attribute { of, attr })
    }

    fn gap(&self, gap: &GapDef, errors: &mut Errors<'_>) -> Option<CheckedGap> {
        let class = self.class(&gap.class, errors)?;
        let start = self.time(class, "start", &gap.start, errors);
        let end = (gap.end.as_ref()).map(|end| self.time(class, "end", end, errors));
        Some(CheckedGap {
            class,
            start: start?,
            end: match end {
                Some(end) => Some(end?),
                None => None,
            },
        })
    }

    /// The class `name`, that of the list or a subclass: no other object is in the list.
    fn class(&self, name: &str, errors: &mut Errors<'_>) -> Option<ClassId> {
        let class = find_widget_class(self.view, name, "class", self.model, errors)?;
        if self.model.is_subclass_of(class, self.list) {
            return Some(class);
        }
        errors.push(
            "class",
            ConfigError::ChartClass {
                view: self.view.to_owned(),
                class: name.to_owned(),
                list: self.model.class(self.list).name().to_owned(),
            },
        );
        None
    }

    /// The attribute `name` of `class`, which places in time.
    fn time(
        &self,
        class: ClassId,
        key: &str,
        name: &str,
        errors: &mut Errors<'_>,
    ) -> Option<AttrId> {
        let not_a_time = ConfigError::ChartTime {
            view: self.view.to_owned(),
            attribute: name.to_owned(),
        };
        self.attribute(class, key, name, errors, (AttrType::is_time, not_a_time))
    }

    /// The attribute `name` of `class`, a number.
    fn number(
        &self,
        class: ClassId,
        key: &str,
        name: &str,
        errors: &mut Errors<'_>,
    ) -> Option<AttrId> {
        let not_a_number = ConfigError::ChartNumber {
            view: self.view.to_owned(),
            attribute: name.to_owned(),
        };
        self.attribute(
            class,
            key,
            name,
            errors,
            (AttrType::is_number, not_a_number),
        )
    }

    /// The attribute `name` of `class`, if it has a single value, of a type that `suits` accepts; else
    /// `refusal`.
    fn attribute(
        &self,
        class: ClassId,
        key: &str,
        name: &str,
        errors: &mut Errors<'_>,
        (suits, refusal): (fn(AttrType) -> bool, ConfigError),
    ) -> Option<AttrId> {
        let class = self.model.class(class);
        let Some(attr) = class.attribute(name) else {
            errors.push(
                key,
                ConfigError::UnknownChartAttribute {
                    view: self.view.to_owned(),
                    class: class.name().to_owned(),
                    attribute: name.to_owned(),
                },
            );
            return None;
        };
        let refusal = match self.model.attribute(attr).single_type() {
            Some(attr_type) if suits(attr_type) => return Some(attr),
            Some(_) => refusal,
            None => ConfigError::ChartList {
                view: self.view.to_owned(),
                attribute: name.to_owned(),
            },
        };
        errors.push(key, refusal);
        None
    }
}

/// `true` if the unit `name` is of the quantity of `values`, as far as the model tells it. By its
/// name alone, as it is looked up to be drawn: a degree is that of an angle and of a latitude.
fn is_of_quantity(values: &Attribute, name: &str, units: &UnitCatalog) -> bool {
    match units.of_attribute(values) {
        Some(own) => units.unit_of(own.quantity, name).is_some(),
        None => values.unit_from().is_some() || values.unit() == Some(name),
    }
}
