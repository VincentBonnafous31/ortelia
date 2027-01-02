//! The session state of an application: the layout chosen by the user (size of the window,
//! order and widths of the columns, sort, filter, shares of the splits), written next to its
//! `app.json` when the window closes and restored at the next opening. `app.json` itself is
//! never written.
//!
//! This module holds the format of the file (serde types), its path, and its reading and
//! writing ([`load`], [`save`]): the only inputs and outputs. What goes in the file is computed
//! by [`crate::TableView::session`] and [`crate::AppState`].
//!
//! The file is read with indulgence: `app.json` may have changed since it was written, and a
//! newer version of Ortelia may have written more. Unlike `app.json`, unknown keys are ignored
//! (no `deny_unknown_fields`), and every key but `formatVersion` is optional.

use std::io;
use std::path::{Path, PathBuf};

use ortelia_config::SortOrder;
use ortelia_service::fs::{with_suffix, write_atomically};
use serde::{Deserialize, Serialize};

use crate::units;

/// The version of the format written, and the only one read.
pub const FORMAT_VERSION: &str = "1";
/// The longest version of a refused file cited in the log: the file may have been edited by
/// hand.
const MAX_LOGGED_VERSION: usize = 16;

/// The whole file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFile {
    pub format_version: String,
    /// The language chosen by the user, a code of `languages`; absent if they never chose one,
    /// so that the application follows the system. Missing in the files written before the
    /// choice of the language: the version of the format did not change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `None` until the window gives its size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowSession>,
    #[serde(default)]
    pub views: Vec<ViewSession>,
    /// Missing in the files written before the splits: the version of the format did not
    /// change, the key being new and optional.
    #[serde(default)]
    pub containers: Vec<ContainerSession>,
    /// The sources whose location differs from their `file`: read from there at the next
    /// opening. A new and optional key, as `containers`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceSession>,
    /// The state of the button "Follow selection" of each tree that has it. A new and optional
    /// key, as `containers`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trees: Vec<FollowSession>,
    /// The same of each chart that has it. A new and optional key, as `containers`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charts: Vec<FollowSession>,
    /// The units that the user chose, one for each quantity at most. A new and optional key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<UnitSession>,
    /// The window of design, as it was when last closed: its size, and its position when the
    /// system gives it. Never whether the design mode was on. A new and optional key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<DesignWindowSession>,
    /// The windows beside the main one, open or not. A new and optional key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<SecondaryWindowSession>,
}

/// The size of a window, in points, and its position on the screen, if known.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeometrySession {
    pub width: Option<f32>,
    pub height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f32>,
}

/// A window beside the main one, named by its identifier.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecondaryWindowSession {
    pub id: String,
    /// Without it, as `app.json` says.
    pub open: Option<bool>,
    #[serde(flatten)]
    pub geometry: GeometrySession,
}

/// The place of the window of design, and the state of its views.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesignWindowSession {
    #[serde(flatten)]
    pub geometry: GeometrySession,
    /// Those whose lists the user sized. A new and optional key.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<ViewSession>,
}

/// A tree or a chart, named by the identifier of its view: the state of its button "Follow
/// selection".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FollowSession {
    pub view: String,
    pub follow_selection: bool,
}

/// The unit in which the values of a quantity are shown, both by their names; without unit, that of
/// the model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UnitSession {
    pub quantity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// The location of a source, named by its identifier: an absolute path.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceSession {
    pub id: String,
    pub file: std::path::PathBuf,
}

/// The size of the window, in points. A missing or `null` value is ignored.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowSession {
    pub width: Option<f32>,
    pub height: Option<f32>,
}

/// A container of the window, named by its identifier. Each kind of container has its own key
/// (`split`, `tabs`), like the widgets of a view.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContainerSession {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<SplitSession>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tabs: Option<TabsSession>,
}

/// The current tab of a tab stack.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabsSession {
    /// The identifier of its content; ignored if the stack does not have it.
    pub current: String,
    /// Its rank, for a tab whose identifier is lost while the configuration changes. Not
    /// written: 0 in a file read, the first tab.
    #[serde(skip)]
    pub rank: usize,
}

/// The shares of the children of a split, in order. Written adding up to 1; read as weights,
/// made to add up to 1, and ignored if they are not one per child, each strictly positive.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SplitSession {
    pub weights: Vec<f32>,
}

/// A view, named by its identifier. Each kind of widget has its own key (`table`, `form`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewSession {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<TableSession>,
    /// A new and optional key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<FormSession>,
}

/// What the user chose in a form: the sizes of its lists, and the units of its fields.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormSession {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lists: Vec<ListSession>,
    /// Missing in the files written before these lists: a new and optional key.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<FieldUnitSession>,
    /// The name of the unit of all its coordinates. A new and optional key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<String>,
}

/// The unit chosen in the list of a field, for the attribute that it shows; at most one for each
/// quantity.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FieldUnitSession {
    /// The class that declares the attribute, then this one.
    pub class: String,
    pub attribute: String,
    /// The name of the unit.
    pub unit: String,
}

/// The size of a list shown with the form of its row, in points: its height with this form under
/// it, its width with it on its right.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListSession {
    /// The class that declares its reference, then this one.
    pub class: String,
    pub reference: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
}

/// The layout of a table.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableSession {
    /// In the order shown.
    pub columns: Vec<ColumnSession>,
    /// `None` (key missing): the sort of the presentation stays; `Some` replaces it, even
    /// empty (the user removed the sort).
    pub sort: Option<Vec<SortSession>>,
    pub filter: String,
    /// The name of the prepared filter chosen, empty for every row, if it has such filters.
    #[serde(rename = "preparedFilter", skip_serializing_if = "Option::is_none")]
    pub prepared_filter: Option<String>,
    /// The state of its button "Follow selection", if it has it.
    #[serde(rename = "followSelection", skip_serializing_if = "Option::is_none")]
    pub follow_selection: Option<bool>,
    /// `true` for a table that does not keep its settings from one opening to the next: they only
    /// last while the configuration changes, and are left out of the file.
    #[serde(skip)]
    pub unkept: bool,
}

/// What names a column, as in the presentation: the class of the container that it shows, if it
/// does, and the path of its attribute, empty for the label of the container.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColumnName {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColumnSession {
    /// Its keys are among those of the column.
    #[serde(flatten)]
    pub name: ColumnName,
    pub width: Option<f32>,
    /// Only for a column that the user showed or hid: the presentation tells for the others, which
    /// follow it when it changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<FilterSession>,
}

/// The filter of a column: the values that it keeps, or its bounds, in the form of the data files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterSession {
    /// The only values kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<String>>,
    /// Those left out, all the others being kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub except: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The name of the unit of the bounds, if the column reads its units in the data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Whether the rows without value are kept; without it, as long as nothing else is asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absent: Option<bool>,
}

/// A criterion of the sort.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SortSession {
    #[serde(flatten)]
    pub name: ColumnName,
    pub order: SortOrder,
}

/// The state of an application whose configuration changed: `user`, its state just before;
/// `before` and `after`, those that the former and the new `app.json` declare. A value whose
/// declaration changed is that of `after`; any other is that of the user. The views, the
/// containers and the windows beside the main one are those of `after`, these windows as the user
/// left them, whatever changed; the filters of text and of the columns, the sizes of the lists
/// of the forms, the language, the locations of the sources and the window of design have no
/// declaration, and stay.
pub fn merge(user: SessionFile, before: &SessionFile, after: &SessionFile) -> SessionFile {
    let window = after.window.as_ref().map(|after| {
        let user = user.window.clone().unwrap_or_default();
        let before = before.window.clone().unwrap_or_default();
        WindowSession {
            width: kept(user.width, &before.width, &after.width),
            height: kept(user.height, &before.height, &after.height),
        }
    });
    let table = |file: &SessionFile, id: &str| {
        let view = file.views.iter().find(|view| view.id == id)?;
        view.table.clone()
    };
    // Not declared: the state of a form view is only that of the user.
    let forms = (user.views.iter())
        .filter(|view| view.form.is_some() && after.views.iter().all(|other| other.id != view.id));
    let views = (after.views.iter())
        .map(|view| {
            let states = (table(&user, &view.id), table(before, &view.id));
            let table = match (&view.table, states) {
                (Some(after), (Some(user), Some(before))) => {
                    Some(merge_tables(user, &before, after))
                }
                (after, _) => after.clone(),
            };
            ViewSession {
                id: view.id.clone(),
                table,
                form: None,
            }
        })
        .chain(forms.cloned())
        .collect();
    let split = |file: &SessionFile, id: &str| {
        let container = file.containers.iter().find(|c| c.id == id)?;
        container.split.clone()
    };
    // Not declared: that of the user, whatever changed.
    let tabs = |id: &str| {
        let container = user.containers.iter().find(|c| c.id == id)?;
        container.tabs.clone()
    };
    let containers = (after.containers.iter())
        .map(|container| {
            let id = &container.id;
            ContainerSession {
                id: id.clone(),
                split: merged(split(&user, id), split(before, id), container.split.clone()),
                tabs: (container.tabs.clone()).map(|first| tabs(id).unwrap_or(first)),
            }
        })
        .collect();
    let trees = merged_follow(&user.trees, &before.trees, &after.trees);
    let charts = merged_follow(&user.charts, &before.charts, &after.charts);
    let left = |id: &str| user.windows.iter().find(|window| window.id == id);
    let windows = (after.windows.iter())
        .map(|window| left(&window.id).unwrap_or(window).clone())
        .collect();
    SessionFile {
        window,
        views,
        containers,
        trees,
        charts,
        windows,
        units: units::kept(user.units, &before.units, &after.units),
        ..user
    }
}

/// The state saved of the button of `view`: the first entry of the identifier counts.
pub(crate) fn saved_follow(saved: &[FollowSession], view: &str) -> Option<bool> {
    let entry = saved.iter().find(|entry| entry.view == view)?;
    Some(entry.follow_selection)
}

/// The buttons of the views of `after`, each in the state that the user left, unless its
/// declaration changed.
fn merged_follow(
    user: &[FollowSession],
    before: &[FollowSession],
    after: &[FollowSession],
) -> Vec<FollowSession> {
    (after.iter())
        .map(|declared| {
            let (view, after) = (&declared.view, declared.follow_selection);
            let followed = merged(
                saved_follow(user, view),
                saved_follow(before, view),
                Some(after),
            );
            FollowSession {
                view: view.clone(),
                follow_selection: followed.unwrap_or(after),
            }
        })
        .collect()
}

/// The value of the user, unless its declaration changed.
fn kept<T: PartialEq + Clone>(user: T, before: &T, after: &T) -> T {
    if before == after { user } else { after.clone() }
}

/// The same for the value of a view, which `user` and `before` may not have.
fn merged<T: PartialEq>(user: Option<T>, before: Option<T>, after: Option<T>) -> Option<T> {
    if user.is_some() && before == after {
        user
    } else {
        after
    }
}

/// The layout of a table: the columns in the order of the user if the list declared did not
/// change, else in the new one, each with its own width. A column that the user showed or hid stays
/// so: if its declaration changes, it is the same. It keeps its filter.
fn merge_tables(user: TableSession, before: &TableSession, after: &TableSession) -> TableSession {
    fn column<'a>(table: &'a TableSession, name: &ColumnName) -> Option<&'a ColumnSession> {
        table.columns.iter().find(|column| column.name == *name)
    }
    let width = |table: &TableSession, name: &ColumnName| column(table, name)?.width;
    let names = |table: &TableSession| -> Vec<ColumnName> {
        (table.columns.iter())
            .map(|column| column.name.clone())
            .collect()
    };
    let order = kept(names(&user), &names(before), &names(after));
    let columns = (order.into_iter())
        .map(|name| ColumnSession {
            width: merged(
                width(&user, &name),
                width(before, &name),
                width(after, &name),
            ),
            hidden: column(&user, &name).and_then(|column| column.hidden),
            filter: column(&user, &name).and_then(|column| column.filter.clone()),
            name,
        })
        .collect();
    TableSession {
        columns,
        sort: kept(user.sort, &before.sort, &after.sort),
        filter: user.filter,
        prepared_filter: kept(
            user.prepared_filter,
            &before.prepared_filter,
            &after.prepared_filter,
        ),
        follow_selection: kept(
            user.follow_selection,
            &before.follow_selection,
            &after.follow_selection,
        ),
        unkept: after.unkept,
    }
}

/// The session state file of the application file `app_file`: same folder, same name, with
/// `.json` replaced by `.session.json` (`app.json` gives `app.session.json`). A file without
/// the `.json` extension gets `.session.json` after its whole name (`app.txt` gives
/// `app.txt.session.json`), so that the application file is never overwritten.
pub fn file_for(app_file: &Path) -> PathBuf {
    // `APP.JSON` too: names are not case-sensitive on Windows.
    let is_json = app_file
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("json"));
    if is_json {
        app_file.with_extension("session.json")
    } else {
        with_suffix(app_file, ".session.json")
    }
}

/// Reads the session state file at `path`. `None` without file (no warning), or for a file
/// that cannot be read, is not valid JSON, has another version, or has a value of a wrong type
/// (a `WARN` then names the file, but never cites its values: the filter is a text typed by the
/// user).
pub fn load(path: &Path) -> Option<SessionFile> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            // An `io::Error` holds no data of the file.
            tracing::warn!(path = %path.display(), %error, "session state ignored: cannot read it");
            return None;
        }
    };

    // First the version alone (serde skips the other keys): a file of version "2" is refused
    // as such, not for a key that version 2 changed.
    #[derive(Deserialize)]
    struct Version {
        #[serde(rename = "formatVersion", default)]
        format_version: serde_json::Value,
    }
    let version = match serde_json::from_str::<Version>(&text) {
        Ok(version) => version.format_version,
        Err(error) => {
            warn_invalid(path, &error);
            return None;
        }
    };
    if version.as_str() != Some(FORMAT_VERSION) {
        let version = match &version {
            serde_json::Value::String(text) => text.chars().take(MAX_LOGGED_VERSION).collect(),
            serde_json::Value::Null => "none".to_owned(),
            _ => "not a text".to_owned(),
        };
        tracing::warn!(
            path = %path.display(),
            %version,
            "session state ignored: unsupported format version"
        );
        return None;
    }

    match serde_json::from_str::<SessionFile>(&text) {
        Ok(file) => Some(file),
        Err(error) => {
            warn_invalid(path, &error);
            None
        }
    }
}

/// The warning of a file that serde_json refuses: its category and position, not its message,
/// which cites the value of a wrong type (`invalid type: string "dup", expected …`).
fn warn_invalid(path: &Path, error: &serde_json::Error) {
    let category = match error.classify() {
        serde_json::error::Category::Io => "read error",
        serde_json::error::Category::Syntax => "invalid JSON",
        serde_json::error::Category::Data => "value of a wrong type",
        serde_json::error::Category::Eof => "unexpected end of file",
    };
    tracing::warn!(
        path = %path.display(),
        line = error.line(),
        column = error.column(),
        "session state ignored: {category}"
    );
}

/// Writes `file` at `path`, through a temporary file of the same folder renamed afterwards: an
/// existing file is replaced whole, never left truncated. A failure is logged (`WARN`) and does
/// not stop the caller: the window closes anyway.
pub fn save(path: &Path, file: &SessionFile) {
    let result = write_atomically(path, |writer| {
        serde_json::to_writer_pretty(writer, file).map_err(io::Error::other)
    });
    match result {
        Ok(()) => tracing::info!(path = %path.display(), "session state saved"),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "cannot save the session state");
        }
    }
}

#[cfg(test)]
mod tests;
