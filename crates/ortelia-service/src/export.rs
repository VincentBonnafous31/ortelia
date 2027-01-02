//! The export of rows to a file: in CSV for a spreadsheet, in JSON or in XML for another program
//! (specification `table-export`).
//!
//! Knows neither tables nor columns: it gets names, and an iterator of rows that it consumes as it
//! writes, so that the file is never in memory as a whole. The texts of a CSV file are those of its
//! caller; the values of the two others are written as they are in a file of data.

use std::borrow::Cow;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use ortelia_model::metamodel::{AttrType, ClassId, Model, RefId};
use ortelia_model::value::Value;
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use serde_json::ser::PrettyFormatter;
use tracing::{info, warn};

use crate::app::{AppContext, SaveCause, SaveError};
use crate::fs::write_atomically;
use crate::json::{TYPE_KEY, ValueRef};

/// The beginning of a CSV file: without it, a spreadsheet may take UTF-8 for the encoding of the
/// system.
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// Writes a line of a CSV file: its cells separated by `separator`, between quotes for those that
/// would not be read back otherwise.
fn write_line(
    writer: &mut impl Write,
    separator: char,
    cells: impl Iterator<Item = impl AsRef<str>>,
) -> io::Result<()> {
    for (place, cell) in cells.enumerate() {
        if place > 0 {
            write!(writer, "{separator}")?;
        }
        let cell = cell.as_ref();
        if cell.contains([separator, '"', '\n', '\r']) {
            write!(writer, "\"{}\"", cell.replace('"', "\"\""))?;
        } else {
            writer.write_all(cell.as_bytes())?;
        }
    }
    writer.write_all(b"\r\n")
}

/// Writes a CSV file: the line of the `headers`, then a line per row.
pub fn write_csv<Row>(
    writer: &mut impl Write,
    separator: char,
    headers: impl Iterator<Item = impl AsRef<str>>,
    rows: impl Iterator<Item = Row>,
) -> io::Result<()>
where
    Row: Iterator<Item: AsRef<str>>,
{
    writer.write_all(BYTE_ORDER_MARK.as_bytes())?;
    write_line(writer, separator, headers)?;
    for row in rows {
        write_line(writer, separator, row)?;
    }
    Ok(())
}

/// What a row holds in a column, for another program.
#[derive(Debug, Clone, PartialEq)]
pub enum Exported<'a> {
    /// The value of an attribute, set; its list of values if it has several.
    Value(AttrType, Value<'a>),
    /// A text, or the name of the target of a single reference.
    Text(String),
    /// The names of the targets of a multiple reference.
    Names(Vec<String>),
}

/// An object, with what it holds in each column; `None` is not written.
#[derive(Debug, Clone, PartialEq)]
pub struct Record<'a> {
    pub class: ClassId,
    pub values: Vec<Option<Exported<'a>>>,
}

/// The names of what is exported in JSON or in XML.
#[derive(Debug, Clone, Copy)]
pub struct Records<'a> {
    pub model: &'a Model,
    /// The list of the objects.
    pub list: RefId,
    /// The name of each column.
    pub names: &'a [String],
}

impl Records<'_> {
    /// Writes `rows` as an array of objects, one per row.
    pub fn write_json<'r>(
        &self,
        writer: &mut impl Write,
        rows: impl Iterator<Item = Record<'r>>,
    ) -> io::Result<()> {
        let mut serializer = serde_json::Serializer::with_formatter(
            &mut *writer,
            PrettyFormatter::with_indent(b"  "),
        );
        let list_class = self.model.reference(self.list).target();
        let has_type = self.model.class(list_class).has_subclasses();
        let mut array = (&mut serializer).serialize_seq(None)?;
        for record in rows {
            array.serialize_element(&JsonObject {
                records: self,
                has_type,
                record,
            })?;
        }
        SerializeSeq::end(array)?;
        writer.write_all(b"\n")
    }

    /// Writes `rows` as a document: an element for the list, that holds one per row, that holds one
    /// per value.
    pub fn write_xml<'r>(
        &self,
        writer: &mut impl Write,
        rows: impl Iterator<Item = Record<'r>>,
    ) -> io::Result<()> {
        let root = xml_name(self.model.reference(self.list).name());
        let names: Vec<Cow<'_, str>> = self.names.iter().map(|name| xml_name(name)).collect();
        writer.write_all(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")?;
        writeln!(writer, "<{root}>")?;
        for record in rows {
            let class = self.model.class_name(record.class);
            let class = xml_name(&class);
            writeln!(writer, "  <{class}>")?;
            for (name, value) in names.iter().zip(&record.values) {
                let Some(value) = value else { continue };
                let mut element =
                    |text: &str| writeln!(writer, "    <{name}>{}</{name}>", xml_text(text));
                match value {
                    Exported::Value(attr_type, value) => {
                        for value in value.each() {
                            element(&raw_text(self.model, *attr_type, value)?)?;
                        }
                    }
                    Exported::Text(text) => element(text)?,
                    Exported::Names(names) => {
                        names.iter().try_for_each(|name| element(name))?;
                    }
                }
            }
            writeln!(writer, "  </{class}>")?;
        }
        writeln!(writer, "</{root}>")
    }
}

/// A row, as an object.
struct JsonObject<'a> {
    records: &'a Records<'a>,
    /// `true` if the class of a row is not known by its list.
    has_type: bool,
    record: Record<'a>,
}

impl Serialize for JsonObject<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let model = self.records.model;
        let mut map = serializer.serialize_map(None)?;
        if self.has_type {
            map.serialize_entry(TYPE_KEY, &model.class_name(self.record.class))?;
        }
        for (name, value) in self.records.names.iter().zip(&self.record.values) {
            let Some(value) = value else { continue };
            match *value {
                Exported::Value(attr_type, value) => map.serialize_entry(
                    name,
                    &ValueRef {
                        model,
                        attr_type,
                        value,
                    },
                )?,
                Exported::Text(ref text) => map.serialize_entry(name, text)?,
                Exported::Names(ref names) => map.serialize_entry(name, names)?,
            }
        }
        map.end()
    }
}

/// The text of a single value in a file of data, without the quotes of JSON.
fn raw_text<'a>(
    model: &'a Model,
    attr_type: AttrType,
    value: Value<'a>,
) -> io::Result<Cow<'a, str>> {
    if let Value::Str(text) = value {
        return Ok(Cow::Borrowed(text));
    }
    let json = serde_json::to_value(&ValueRef {
        model,
        attr_type,
        value,
    })?;
    Ok(Cow::Owned(match json {
        // A literal, a date.
        serde_json::Value::String(text) => text,
        other => other.to_string(),
    }))
}

/// `name` as the name of an element: what a name of XML does not allow is replaced by `_`. No
/// colon either: it would name a namespace.
fn xml_name(name: &str) -> Cow<'_, str> {
    let starts = |c: char| {
        matches!(c, 'A'..='Z' | 'a'..='z' | '_' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}'
            | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}')
    };
    let follows = |c: char| {
        starts(c)
            || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}'
                | '\u{203F}'..='\u{2040}')
    };
    if name.starts_with(starts) && name.chars().all(follows) {
        return Cow::Borrowed(name);
    }
    let mut written: String = (name.chars())
        .map(|c| if follows(c) { c } else { '_' })
        .collect();
    if !written.starts_with(starts) {
        written.insert(0, '_');
    }
    Cow::Owned(written)
}

/// `text` as the content of an element. A carriage return is written by its number: a reader would
/// take it for a line feed.
fn xml_text(text: &str) -> Cow<'_, str> {
    let is_refused = |c: char| {
        matches!(c, '\0'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}'
            | '\u{FFFE}' | '\u{FFFF}')
    };
    if !text.contains(|c| matches!(c, '&' | '<' | '>' | '\r') || is_refused(c)) {
        return Cow::Borrowed(text);
    }
    let mut written = String::with_capacity(text.len() + 16);
    for c in text.chars() {
        match c {
            '&' => written.push_str("&amp;"),
            '<' => written.push_str("&lt;"),
            '>' => written.push_str("&gt;"),
            '\r' => written.push_str("&#13;"),
            c if is_refused(c) => written.push(char::REPLACEMENT_CHARACTER),
            c => written.push(c),
        }
    }
    Cow::Owned(written)
}

impl AppContext {
    /// Writes an export into the file `path` by `write`: whole, or not at all. A file of the
    /// application is refused: replaced, its data would be lost.
    pub fn export(
        &self,
        path: &Path,
        write: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
    ) -> Result<(), SaveError> {
        let refused = |cause| SaveError {
            file: path.to_owned(),
            cause,
        };
        if self.is_own_file(path) {
            warn!(file = %path.display(), "export refused: a file of the application");
            return Err(refused(SaveCause::OwnFile));
        }
        write_atomically(path, write).map_err(|error| {
            // The `Display` of an error of the system: never a value of the data.
            warn!(file = %path.display(), "export not written: {error}");
            refused(SaveCause::of(&error))
        })?;
        info!(file = %path.display(), "table exported");
        Ok(())
    }
}

#[cfg(test)]
mod tests;
