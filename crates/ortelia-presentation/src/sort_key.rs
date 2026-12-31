//! What a cell gives to compare its row with the others, in a table view and in a content shown in
//! a table: absent values last in both directions, values of different types grouped by type.

use std::borrow::Cow;
use std::cmp::Ordering;

use ortelia_config::SortOrder;
use ortelia_model::metamodel::AttrType;
use ortelia_model::value::Value;

use crate::units::UnitGroup;

/// What a cell gives to compare its row with the others.
pub(crate) enum SortKey<'a> {
    /// An empty cell, or none.
    Absent,
    /// A folded text.
    Text(Cow<'a, str>),
    /// A value that is neither absent nor a text, and the type of its attribute.
    Value(Value<'a>, AttrType),
    /// A number whose unit is read in the data, converted to compare with those of its group.
    Measure(UnitGroup<'a>, f64),
}

impl<'a> SortKey<'a> {
    /// The key of `value`, of an attribute of type `attr_type`; a text is compared by its folded
    /// text instead.
    pub(crate) fn of(value: Value<'a>, attr_type: AttrType) -> SortKey<'a> {
        match value {
            Value::Unset => SortKey::Absent,
            value => SortKey::Value(value, attr_type),
        }
    }

    /// Compares two rows: absent values last in both directions.
    pub(crate) fn compare(&self, other: &SortKey<'_>, order: SortOrder) -> Ordering {
        let ordering = match (self, other) {
            (SortKey::Absent, SortKey::Absent) => return Ordering::Equal,
            (SortKey::Absent, _) => return Ordering::Greater,
            (_, SortKey::Absent) => return Ordering::Less,
            (SortKey::Text(a), SortKey::Text(b)) => a.cmp(b),
            // Two classes may show values of different types in one column: grouped by type, the
            // texts first.
            (SortKey::Text(_), _) => Ordering::Less,
            (_, SortKey::Text(_)) => Ordering::Greater,
            (SortKey::Value(..), SortKey::Measure(..)) => Ordering::Less,
            (SortKey::Measure(..), SortKey::Value(..)) => Ordering::Greater,
            (SortKey::Measure(a_group, a), SortKey::Measure(b_group, b)) => {
                (a_group.cmp(b_group)).then_with(|| a.total_cmp(b))
            }
            (SortKey::Value(a, a_type), SortKey::Value(b, b_type)) => {
                (a_type.cmp(b_type)).then_with(|| value_order(a, b))
            }
        };
        match order {
            SortOrder::Asc => ordering,
            SortOrder::Desc => ordering.reverse(),
        }
    }
}

/// The positions of `count` rows, in their order. `u32`: half the memory of `usize` for 100 000
/// rows.
pub(crate) fn positions(count: usize) -> Vec<u32> {
    (0..count)
        .map(|i| u32::try_from(i).expect("fewer than 2^32 rows"))
        .collect()
}

/// Sorts the positions `rows` by `criteria`, the first one first: for each one, the key of each
/// row, computed once, for a row is compared many times.
pub(crate) fn sort_rows(rows: &mut [u32], criteria: &[(Vec<SortKey<'_>>, SortOrder)]) {
    // `sort_by` is stable (a merge sort): at equality, the order of the rows is kept.
    rows.sort_by(|&a, &b| {
        (criteria.iter())
            .map(|(keys, order)| keys[a as usize].compare(&keys[b as usize], *order))
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
    });
}

/// The natural order of two values of one type, neither absent; the texts are compared by their
/// folded keys instead.
fn value_order(x: &Value<'_>, y: &Value<'_>) -> Ordering {
    match (x, y) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Float(x), Value::Float(y)) => x.total_cmp(y),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Enum(x), Value::Enum(y)) => x.cmp(y),
        (Value::Date(x), Value::Date(y)) => x.cmp(y),
        (Value::DateTime(x), Value::DateTime(y)) => x.cmp(y),
        // Two values of one type.
        _ => Ordering::Equal,
    }
}
