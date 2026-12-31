//! The chart of `app.json`, as it is written: what it draws of the objects of a list, over time.

use serde::Deserialize;

use crate::style::StyleSectionDef;

/// A chart of the objects of a list over time: a line through the values of a class, interrupted
/// where a value is missing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ChartWidget {
    /// The name of a class, abstract or not: `data` then starts from the object of this class that
    /// the chart receives, and the chart is empty without one. The chart must receive a channel.
    /// Without it, `data` starts from the root.
    #[serde(default)]
    pub from: Option<String>,
    /// The data shown: `/r1/…/rn`, containment references from the root, or from the object
    /// received (`from`), all single but the last one, a list.
    pub data: String,
    /// What is drawn: one series.
    pub series: Vec<SeriesDef>,
    /// The objects of the list that tell that there is no value for a while: the line stops there.
    #[serde(default)]
    pub gaps: Vec<GapDef>,
    /// The levels to compare the values to: a line across the chart for each one. The axis of the
    /// values extends as far as a threshold only if the series keeps half of the height; a farther
    /// one is not drawn.
    #[serde(default)]
    pub thresholds: Vec<ThresholdDef>,
    /// The channel on which the chart sends its selection, at each change.
    #[serde(default)]
    pub send: Option<String>,
    /// The channels whose selections the chart receives, sent by other widgets.
    #[serde(default)]
    pub receive: Vec<String>,
    /// Gives the chart a button "Follow selection", active if `true`: while it is active, a
    /// selection received moves the period shown to its first object. The chart must receive a
    /// channel.
    #[serde(default)]
    pub follow_selection: Option<bool>,
}

/// A line of a chart: a point for each object of a class that has an instant and a value.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct SeriesDef {
    /// The name of the class of its objects, abstract or not: that of the list, or a subclass.
    pub class: String,
    /// The name of the attribute that places a point in time, a `Date` or a `DateTime`.
    pub x: String,
    /// The name of the attribute of the value, an `Int` or a `Float`. The line stops at an object
    /// that has none.
    pub y: String,
    /// The colour of a point, by conditions on its object: that of the text of the style, else that
    /// of its background. A point that has one is always drawn. Without it, or for a style without
    /// colour, the point is that of the line.
    #[serde(default)]
    pub style: Option<StyleSectionDef>,
}

/// The objects that tell a gap in a chart: the line stops at each of them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct GapDef {
    /// The name of their class, abstract or not: that of the list, or a subclass.
    pub class: String,
    /// The name of the attribute of the beginning, a `Date` or a `DateTime`.
    pub start: String,
    /// The name of the attribute of the end, a `Date` or a `DateTime`: a band then shows the gap
    /// as far as there.
    #[serde(default)]
    pub end: Option<String>,
}

/// A level drawn across a chart, by `_type_`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ThresholdDef {
    /// The same value for every chart of its quantity.
    FixedThreshold(FixedThresholdDef),
    /// A value of an object that contains the measurements: that of the sensor, for example.
    AttributeThreshold(AttributeThresholdDef),
}

impl ThresholdDef {
    /// The name of the style of its line.
    pub fn style(&self) -> Option<&str> {
        match self {
            ThresholdDef::FixedThreshold(fixed) => fixed.style.as_deref(),
            ThresholdDef::AttributeThreshold(read) => read.style.as_deref(),
        }
    }
}

/// A level written in the configuration.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct FixedThresholdDef {
    /// The key of the text written at the end of the line, before the value.
    pub label: String,
    pub value: f64,
    /// The name of the unit of the value: the line is only drawn among values of its quantity. By
    /// default, that of the values in the model; required if theirs is read in the data.
    #[serde(default)]
    pub unit: Option<String>,
    /// The name of a style, whose colour is that of the line.
    #[serde(default)]
    pub style: Option<String>,
}

/// A level read in the data. The text at the end of the line is the label of the attribute.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AttributeThresholdDef {
    /// The name of the class of the object that has the value, abstract or not: the nearest one that
    /// contains the measurements. No line if there is none.
    pub of: String,
    /// The name of the attribute of the value, an `Int` or a `Float`. No line for an object that
    /// has none. Without unit, the value is in that of the measurements.
    pub path: String,
    /// The name of a style, whose colour is that of the line.
    #[serde(default)]
    pub style: Option<String>,
}
