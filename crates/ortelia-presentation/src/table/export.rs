//! The export of a table (specification `table-export`): the columns and the rows that it shows,
//! with its texts for a spreadsheet, with the names and the values of the model for another program.

use std::io::{self, Write};

use ortelia_config::{CsvSeparator, DecimalSeparator, ExportFormat, Shown};
use ortelia_model::document::Document;
use ortelia_model::metamodel::Model;
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;
use ortelia_service::export::{Exported, Record, Records, write_csv};

use super::TableView;
use super::columns::{Column, Held, Source, session_name};
use crate::format::{Conventions, CsvTexts};
use crate::selection::VisibleRows;
use crate::session::ColumnName;
use crate::units::DataUnit;

impl TableView {
    /// `true` if it shows a row.
    pub(crate) fn has_rows(&self) -> bool {
        !self.rows.is_empty()
    }

    /// Writes in `format` what it shows of `document`, for which it was prepared, in the current
    /// language: that of `conventions` and of `booleans`, the texts of `true` and of `false`.
    pub(crate) fn export(
        &mut self,
        document: &Document,
        format: ExportFormat,
        conventions: Conventions,
        booleans: [&str; 2],
        writer: &mut impl Write,
    ) -> io::Result<()> {
        let store = document.store();
        // Hidden by a tab since the request, it may not have its rows.
        self.arrange(store);
        let columns: Vec<&Column> = self.shown_columns().collect();
        let shown = self.shown();
        let rows = (0..self.rows.len()).filter_map(|row| shown.object_at(row));
        let model = store.model();
        // The data of a table end by a list.
        let Some(&list) = self.data.last() else {
            return Ok(());
        };
        let names: Vec<String> = (columns.iter())
            .map(|column| exported_name(column, model))
            .collect();
        let records = Records {
            model,
            list,
            names: &names,
        };
        let record = |obj| {
            let class = store.class_of(obj);
            let value = |column: &&Column| column.source(class)?.exported(store, obj);
            let values = columns.iter().map(value).collect();
            Record { class, values }
        };
        match format {
            ExportFormat::Csv { separator, decimal } => {
                let (separator, decimal) = separators(separator, decimal, conventions);
                let texts = CsvTexts { booleans, decimal };
                let headers = columns.iter().map(|column| column.header());
                let rows = rows.map(|obj| {
                    let class = store.class_of(obj);
                    let cell = move |column: &&Column| {
                        let source = column.source(class);
                        source
                            .map_or_else(String::new, |source| source.csv_text(store, obj, &texts))
                    };
                    columns.iter().map(cell)
                });
                write_csv(writer, separator, headers, rows)
            }
            ExportFormat::Json => records.write_json(writer, rows.map(record)),
            ExportFormat::Xml => records.write_xml(writer, rows.map(record)),
        }
    }
}

/// The separators of the cells and of the decimals: those declared, else those of the language.
fn separators(
    separator: Option<CsvSeparator>,
    decimal: Option<DecimalSeparator>,
    conventions: Conventions,
) -> (char, char) {
    let (cells, decimals) = match conventions {
        Conventions::French => (';', ','),
        Conventions::English => (',', '.'),
    };
    let separator = separator.map_or(cells, |separator| match separator {
        CsvSeparator::Semicolon => ';',
        CsvSeparator::Comma => ',',
        CsvSeparator::Tab => '\t',
    });
    let decimal = decimal.map_or(decimals, |decimal| match decimal {
        DecimalSeparator::Comma => ',',
        DecimalSeparator::Point => '.',
    });
    (separator, decimal)
}

/// The name of `column` for another program: `nom`, `Station.nom`, or `Station` for the label of a
/// container.
fn exported_name(column: &Column, model: &Model) -> String {
    match session_name(column.shown, model) {
        ColumnName { of: None, path } => path,
        ColumnName {
            of: Some(class),
            path,
        } if path.is_empty() => class,
        ColumnName {
            of: Some(class),
            path,
        } => format!("{class}.{path}"),
    }
}

impl Source {
    /// The text of `obj` for a spreadsheet, even if the column shows its icon only.
    fn csv_text(&self, store: &Store, obj: ObjectId, texts: &CsvTexts<'_>) -> String {
        match self.held(store, obj) {
            None => String::new(),
            Some(Held::Value(value)) => {
                let conversion = self.unit(store, obj).and_then(DataUnit::conversion);
                self.format.csv_text(value, conversion, texts)
            }
            Some(Held::Text(text)) => text,
        }
    }

    /// What `obj` holds, for another program; `None` for nothing.
    fn exported<'s>(&self, store: &'s Store, obj: ObjectId) -> Option<Exported<'s>> {
        if let Some(Shown::Link(reference)) = self.shown.property() {
            let names = store.link_names(self.read(store, obj)?, reference);
            let mut names = names.into_iter().map(|name| name.into_owned());
            if !store.model().reference(reference).is_many() {
                return names.next().map(Exported::Text);
            }
            let names: Vec<String> = names.collect();
            return (!names.is_empty()).then_some(Exported::Names(names));
        }
        match (self.held(store, obj), self.attr_type) {
            (Some(Held::Value(Value::Unset)), _) => None,
            (Some(Held::Value(value)), Some(attr_type)) => Some(Exported::Value(attr_type, value)),
            (Some(Held::Text(text)), _) => Some(Exported::Text(text)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
