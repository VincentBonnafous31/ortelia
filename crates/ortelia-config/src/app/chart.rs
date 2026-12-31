//! The chart of `app.json`, as it is written: what it draws of the objects of a list, over time.

use serde::Deserialize;

/// A chart of the objects of a list over time: a line through the values of a class, interrupted
/// where a value is missing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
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
