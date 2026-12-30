//! Tests of the look of a cell: a row completed by a column, and what the interface draws.

use super::*;

const GREY: Color = Color([0x80, 0x80, 0x80]);
const RED: Color = Color([0xd6, 0x45, 0x45]);
const PINK: Color = Color([0xff, 0xe0, 0xe0]);
const DARK_RED: Color = Color([0x8b, 0, 0]);

const PLAIN: CheckedStyle = CheckedStyle {
    color: None,
    background: None,
    bold: false,
    italic: false,
    underline: false,
    strikethrough: false,
    monospace: false,
};
const DISCREET: Option<CheckedStyle> = Some(CheckedStyle {
    color: Some(GREY),
    strikethrough: true,
    ..PLAIN
});
const STRONG: Option<CheckedStyle> = Some(CheckedStyle {
    color: Some(RED),
    bold: true,
    ..PLAIN
});
const WARM: Option<CheckedStyle> = Some(CheckedStyle {
    background: Some(PINK),
    ..PLAIN
});
const ALERT: Option<CheckedStyle> = Some(CheckedStyle {
    background: Some(DARK_RED),
    bold: true,
    ..PLAIN
});
const CODE: Option<CheckedStyle> = Some(CheckedStyle {
    monospace: true,
    italic: true,
    underline: true,
    ..PLAIN
});

/// The style of a cell of a row not selected.
fn cell(row: Option<CheckedStyle>, column: Option<CheckedStyle>) -> CellStyle {
    RowStyle::new(row, false).of_cell(column)
}

/// Scenarios "Ligne et colonne" and "Fond de la ligne sous le texte de la colonne".
#[test]
fn column_over_row() {
    let both = cell(DISCREET, STRONG);
    assert_eq!(both.color, Some(RED));
    assert!(both.bold && both.strikethrough && !both.italic);
    let row = cell(DISCREET, None);
    assert_eq!(row, RowStyle::new(DISCREET, false).style());
    assert_eq!((row.color, row.bold), (Some(GREY), false));
    assert!(row.strikethrough);

    let mixed = cell(WARM, STRONG);
    assert_eq!((mixed.background, mixed.color), (Some(PINK), Some(RED)));
    // The background of the column wins too.
    assert_eq!(cell(WARM, ALERT).background, Some(DARK_RED));
}

/// Scenarios "Fond clair" and "Fond foncé".
#[test]
fn text_that_can_be_read() {
    assert_eq!(cell(WARM, None).color, Some(Color::BLACK));
    assert_eq!(cell(ALERT, None).color, Some(Color::WHITE));
    // The background of the column decides, under a row without colour of text.
    assert_eq!(cell(WARM, ALERT).color, Some(Color::WHITE));
    assert_eq!(cell(None, None), CellStyle::default());
}

/// Scenario "Alerte sélectionnée".
#[test]
fn row_selected() {
    let row = RowStyle::new(ALERT, true);
    let bold = CellStyle {
        bold: true,
        ..CellStyle::default()
    };
    assert_eq!(row.style(), bold);
    let cell = row.of_cell(DISCREET);
    assert_eq!((cell.color, cell.background), (None, None));
    assert!(cell.bold && cell.strikethrough);
}

/// There is no bold font of a fixed width.
#[test]
fn fixed_width_over_bold() {
    let both = cell(STRONG, CODE);
    assert!(both.monospace && both.italic && both.underline && !both.bold);
}
