//! The check of a chart: its list, the class and the attributes of its series and of its gaps.

use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model};

use super::checked::{CheckedChartView, CheckedGap, CheckedSeries, CheckedView};
use super::paths::Crossing;
use super::window::{check_list_data, check_receives, check_start, find_widget_class};
use crate::app::{ChartWidget, GapDef, SeriesDef};
use crate::error::ConfigError;
use crate::location::Errors;

/// Checks a chart. `None` if an error was found, or if its data cannot be followed for lack of a
/// root (an error already reported).
pub(super) fn check_chart(
    view: String,
    chart: &ChartWidget,
    model: &Model,
    root: Option<ClassId>,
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
        .filter_map(|(i, series)| scope.series(series, &mut errors.at(&format!("series[{i}]"))))
        .collect();
    let gaps: Vec<CheckedGap> = (chart.gaps.iter().enumerate())
        .filter_map(|(i, gap)| scope.gap(gap, &mut errors.at(&format!("gaps[{i}]"))))
        .collect();
    (errors.len() == error_count).then_some(CheckedView::Chart(CheckedChartView {
        id: view,
        from,
        data,
        series,
        gaps,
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
    fn series(&self, series: &SeriesDef, errors: &mut Errors<'_>) -> Option<CheckedSeries> {
        let class = self.class(&series.class, errors)?;
        // Both are checked, even if the first is wrong.
        let x = self.time(class, "x", &series.x, errors);
        let not_a_number = ConfigError::ChartNumber {
            view: self.view.to_owned(),
            attribute: series.y.clone(),
        };
        let suits = (AttrType::is_number as fn(AttrType) -> bool, not_a_number);
        let y = self.attribute(class, "y", &series.y, errors, suits);
        Some(CheckedSeries {
            class,
            x: x?,
            y: y?,
        })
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

    /// The attribute `name` of `class`, if `suits` accepts its type; else `refusal`.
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
        if !suits(self.model.attribute(attr).attr_type()) {
            errors.push(key, refusal);
            return None;
        }
        Some(attr)
    }
}
