//! The calendar opened by the button of a date field.

use jiff::civil::Date;
use jiff::tz::Offset;
use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::AttrId;
use ortelia_model::store::Store;
use ortelia_model::value::Value;

use super::cells::FieldCell;
use super::content::{Owner, owned_intent};
use super::{FormIntent, FormRef, FormView};
use crate::Intent;

/// The calendar open: the field it gives a date to, and the month shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CalendarState {
    pub(super) owner: Owner,
    pub(super) attr: AttrId,
    pub(super) year: i16,
    /// 1 to 12.
    pub(super) month: i8,
}

impl FormView {
    /// Opens the calendar of `attr` of `owner` on the month of the date of the copy, or of
    /// today in UTC without date. Closes the calendar of another field.
    pub(super) fn open_calendar(&mut self, owner: Owner, attr: AttrId, store: &Store) {
        let form = self.read(store).owned(owner);
        if form.object().is_none() || (owner != Owner::Shown && form.row.is_none()) {
            return;
        }
        let shown = form
            .field(attr)
            .map_or(Value::Unset, |field| form.field_value(field));
        let date = match shown {
            Value::Date(date) => date,
            // The only reading of the clock of the presentation.
            _ => Offset::UTC.to_datetime(jiff::Timestamp::now()).date(),
        };
        self.calendar = Some(CalendarState {
            owner,
            attr,
            year: date.year(),
            month: date.month(),
        });
    }
}

impl<'a> FormRef<'a> {
    /// The intent of the button of the calendar of a date field: opens it, or closes it if it
    /// is open.
    pub fn calendar_button_intent(&self, field: &FieldCell) -> Intent {
        if self
            .view
            .calendar
            .is_some_and(|c| c.attr == field.attr && c.owner == self.owner)
        {
            self.intent(FormIntent::CloseCalendar)
        } else {
            self.intent(FormIntent::OpenCalendar { attr: field.attr })
        }
    }

    /// The calendar of the field, if it is the one open.
    pub fn calendar(&self, field: &FieldCell) -> Option<CalendarViewModel> {
        let field = self.shown_field(field);
        let state = self
            .view
            .calendar
            .filter(|c| c.attr == field.attr && c.owner == self.owner)?;
        self.object?;
        let first = Date::new(state.year, state.month, 1).ok()?;
        let selected = match self.field_value(field) {
            Value::Date(date) if date.year() == state.year && date.month() == state.month => {
                Some(date.day())
            }
            _ => None,
        };
        // Monday first: the first day of the month goes in the column of its day of the week.
        let offset = usize::try_from(first.weekday().to_monday_zero_offset()).unwrap_or(0);
        let mut weeks = Vec::new();
        let mut week = [None; 7];
        let mut column = offset;
        for day in 1..=first.days_in_month() {
            week[column] = Some(CalendarDay {
                day,
                selected: selected == Some(day),
            });
            column += 1;
            if column == 7 {
                weeks.push(std::mem::take(&mut week));
                column = 0;
            }
        }
        if column > 0 {
            weeks.push(week);
        }
        let mut years: Vec<i16> = (FIRST_YEAR..=LAST_YEAR).collect();
        if !years.contains(&state.year) {
            years.push(state.year);
            years.sort_unstable();
        }
        let conventions = field.format.conventions;
        let neighbour = |date: Option<Date>| {
            date.map(|d| {
                self.intent(FormIntent::ShowMonth {
                    year: d.year(),
                    month: d.month(),
                })
            })
        };
        Some(CalendarViewModel {
            view: self.view.id.clone(),
            owner: self.owner,
            attr: field.attr,
            year: state.year,
            month: state.month,
            month_names: conventions.months(),
            years,
            weekdays: conventions.short_weekdays(),
            weeks,
            previous: neighbour(first.checked_sub(jiff::Span::new().months(1)).ok()),
            next: neighbour(first.checked_add(jiff::Span::new().months(1)).ok()),
        })
    }
}

/// The first and the last year of the list of the years of the calendar.
const FIRST_YEAR: i16 = 1900;
const LAST_YEAR: i16 = 2100;

/// A calendar, as the interface draws it: a month, the lists to choose another one, and the
/// days in weeks.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarViewModel {
    view: String,
    owner: Owner,
    attr: AttrId,
    pub year: i16,
    /// 1 to 12.
    pub month: i8,
    /// The full names of the months, January first, in the language of the field.
    pub month_names: &'static [&'static str; 12],
    /// The years of the list: 1900 to 2100, and the year shown if it is out of them.
    pub years: Vec<i16>,
    /// The abbreviated names of the days, Monday first: the headers of the columns.
    pub weekdays: &'static [&'static str; 7],
    /// The weeks of the month, Monday first; `None`: a day of another month, not shown.
    pub weeks: Vec<[Option<CalendarDay>; 7]>,
    /// The intents of the buttons « mois précédent » and « mois suivant »; `None` out of the
    /// range of the dates.
    pub previous: Option<Intent>,
    pub next: Option<Intent>,
}

/// A day of the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDay {
    /// 1 to 31.
    pub day: i8,
    /// `true` for the day of the date of the copy.
    pub selected: bool,
}

impl CalendarViewModel {
    fn intent(&self, intent: FormIntent) -> Intent {
        Intent::form(&self.view, owned_intent(self.owner, intent))
    }

    /// The intent of the choice of the month `month` (1 to 12) in the list of the months.
    pub fn month_intent(&self, month: i8) -> Intent {
        self.intent(FormIntent::ShowMonth {
            year: self.year,
            month,
        })
    }

    /// The intent of the choice of the year `year` in the list of the years.
    pub fn year_intent(&self, year: i16) -> Intent {
        self.intent(FormIntent::ShowMonth {
            year,
            month: self.month,
        })
    }

    /// The intent of a click on the day `day` of the month shown: the date of the copy.
    pub fn day_intent(&self, day: i8) -> Intent {
        let value =
            Date::new(self.year, self.month, day).map_or(OwnedValue::Unset, OwnedValue::Date);
        self.intent(FormIntent::Set {
            attr: self.attr,
            value,
        })
    }

    /// The intent of the closing of the calendar without choice: Escape, a click outside.
    pub fn close_intent(&self) -> Intent {
        self.intent(FormIntent::CloseCalendar)
    }
}
