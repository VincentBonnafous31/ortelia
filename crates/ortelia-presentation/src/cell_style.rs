//! The style of the cells of a table (specification `styles`): that of their row, given by the
//! section `style` of the class of its object, completed by that of their column, which wins. The
//! interface receives it resolved: what remains to do is to draw it.

use ortelia_config::{
    CheckedApp, CheckedCondition, CheckedStyle, CheckedStyleSection, Color, SetId,
};
use ortelia_model::metamodel::{ClassId, Model};
use ortelia_model::store::{ObjectId, Store};

use crate::sections::{ClassSections, ListSections, Section};

/// The look of a cell. By default, that of the table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CellStyle {
    /// The colour of its text; `None`: that of the theme, or of the selection.
    pub color: Option<Color>,
    /// The colour behind it; `None`: that of the table, or of the selection.
    pub background: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub monospace: bool,
}

impl CellStyle {
    /// That of the style `style`; the default look without it.
    fn of(style: Option<CheckedStyle>) -> CellStyle {
        let style = style.unwrap_or_default();
        CellStyle {
            color: style.color,
            background: style.background,
            bold: style.bold,
            italic: style.italic,
            underline: style.underline,
            strikethrough: style.strikethrough,
            monospace: style.monospace,
        }
    }

    /// This style, that of a row, completed by that of a column, whose colours win.
    fn completed_by(self, column: CellStyle) -> CellStyle {
        CellStyle {
            color: column.color.or(self.color),
            background: column.background.or(self.background),
            bold: self.bold || column.bold,
            italic: self.italic || column.italic,
            underline: self.underline || column.underline,
            strikethrough: self.strikethrough || column.strikethrough,
            monospace: self.monospace || column.monospace,
        }
    }

    /// What the interface draws: the colours of the selection win over those of the style, and a
    /// text without colour can be read on its background. There is no bold font whose characters
    /// have the same width.
    fn resolved(self, selected: bool) -> CellStyle {
        let (color, background) = match selected {
            true => (None, None),
            false => (
                (self.color).or_else(|| Some(self.background?.readable_text())),
                self.background,
            ),
        };
        CellStyle {
            color,
            background,
            bold: self.bold && !self.monospace,
            ..self
        }
    }
}

/// The style of a row, asked once for all its cells.
#[derive(Debug, Clone, Copy)]
pub struct RowStyle {
    own: CellStyle,
    selected: bool,
}

impl RowStyle {
    /// That of a row, `selected` or not, to which its class gives the style `own`.
    pub(crate) fn new(own: Option<CheckedStyle>, selected: bool) -> RowStyle {
        RowStyle {
            own: CellStyle::of(own),
            selected,
        }
    }

    /// That of its cell whose column gives the style `column`.
    pub(crate) fn of_cell(self, column: Option<CheckedStyle>) -> CellStyle {
        let own = self.own.completed_by(CellStyle::of(column));
        own.resolved(self.selected)
    }

    /// That of the place of its icon, and of a cell whose column has no style.
    pub fn style(self) -> CellStyle {
        self.own.resolved(self.selected)
    }
}

impl Section for CheckedStyleSection {
    type Choice = Option<CheckedStyle>;

    fn conditions(&self) -> impl Iterator<Item = &CheckedCondition> {
        self.rules.iter().map(|(condition, _)| condition)
    }

    /// The style of its first rule that holds, or its default.
    fn choose(&self, mut holds: impl FnMut(&CheckedCondition) -> bool) -> Option<CheckedStyle> {
        let rule = self.rules.iter().find(|(condition, _)| holds(condition));
        rule.map(|&(_, style)| style).or(self.default_style)
    }
}

/// The styles that a section per class gives to the objects of a list: those of its rows, or of
/// the cells of one of its columns.
pub(crate) type ListStyles = ListSections<CheckedStyleSection>;

impl ListStyles {
    /// The styles of the rows of a list of `class`, in the set `set`; without it, none.
    pub(crate) fn of_rows(
        app: &CheckedApp,
        model: &Model,
        set: Option<SetId>,
        class: ClassId,
    ) -> ListStyles {
        let classes = model.concrete_classes_of(class).map(|class| class.id());
        let declared =
            classes.filter_map(|class| Some((class, app.style_of(model, set?, class)?.as_ref())));
        ListSections::new(ClassSections::new(model, declared))
    }

    /// The style of `obj`, the object at `position` of the list.
    pub(crate) fn style(
        &self,
        store: &Store,
        obj: ObjectId,
        position: usize,
    ) -> Option<CheckedStyle> {
        self.chosen(store, obj, position)?.1
    }
}

#[cfg(test)]
mod tests;
