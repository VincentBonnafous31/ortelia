//! Where a content goes when it is dropped, in its window or in another, in design mode
//! (specification `layout-editor`). The interface says what is held and what the pointer is over;
//! the answer is the area to tint and the intent of the drop. The gesture itself, a transaction on
//! the configuration edited, is in `layout_editor`, whose menu also moves a content to a window.

use ortelia_config::Direction;

use crate::layout::{LayoutNode, WindowLayout};
use crate::layout_editor::{ArrangeIntent, Arrangement, Side};
use crate::windows::SecondaryWindow;
use crate::{AppState, Intent};

/// The part of a view, from each edge, where a content is dropped beside it.
const SIDE_ZONE: f32 = 0.25;
/// The band along each edge of a window where a content is dropped beside all the others, in
/// points.
const WINDOW_BAND: f32 = 12.0;
/// The part of a window tinted along its edge.
const WINDOW_MARK: f32 = 0.2;
/// The width of the bar at the edge of the title of a tab, in points.
const TITLE_MARK: f32 = 4.0;

/// A rectangle of a window, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    /// The side whose edge is the nearest to the point `(x, y)`, and its distance; the lengths
    /// are divided by `unit`, that of the width and that of the height.
    fn nearest_side(self, (x, y): (f32, f32), unit: (f32, f32)) -> (Side, f32) {
        [
            (Side::Left, (x - self.left) / unit.0),
            (Side::Right, (self.right - x) / unit.0),
            (Side::Above, (y - self.top) / unit.1),
            (Side::Below, (self.bottom - y) / unit.1),
        ]
        .into_iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("four sides")
    }

    /// The part `part` of this area along the side `side`.
    fn along(self, side: Side, part: f32) -> Area {
        let width = (self.right - self.left) * part;
        let height = (self.bottom - self.top) * part;
        let mut area = self;
        match side {
            Side::Left => area.right = self.left + width,
            Side::Right => area.left = self.right - width,
            Side::Above => area.bottom = self.top + height,
            Side::Below => area.top = self.bottom - height,
        }
        area
    }
}

/// What the pointer is over, with the place where it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DropTarget<'a> {
    View {
        id: &'a str,
        area: Area,
    },
    /// The title of a tab, by the identifier of its content.
    Title {
        tab: &'a str,
        area: Area,
    },
    /// A window without content, `None` for the main one.
    Window(Option<&'a str>),
}

/// Where a content moved goes, in the layout as it is before the move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentPlace {
    /// In a split or a tab stack, at a rank counted without the content moved.
    Into { container: String, index: usize },
    /// With the content `content`, whose place a new container takes: a split with the content
    /// moved on the side given, or a tab stack without one.
    Around { content: String, side: Option<Side> },
    /// All the content of a window that has none, `None` for the main one.
    Window { window: Option<String> },
    /// All the content of a new window.
    NewWindow,
}

fn is_stack(node: &LayoutNode) -> bool {
    matches!(node, LayoutNode::TabStack(_))
}

fn split_direction(node: &LayoutNode) -> Option<Direction> {
    match node {
        LayoutNode::Split(split) => Some(split.direction()),
        _ => None,
    }
}

/// The moves of the content `moved` in `root`, all that a window holds: its own or another.
struct Moves<'a> {
    root: &'a LayoutNode,
    moved: &'a LayoutNode,
    /// What holds `moved`, and its rank; `None` if `moved` is all that its window holds.
    from: Option<(&'a LayoutNode, usize)>,
}

impl<'a> Moves<'a> {
    /// `None` if there is no such content, or if it is `root` itself.
    fn of(layout: &'a WindowLayout, moved: &str, root: &'a LayoutNode) -> Option<Moves<'a>> {
        (root.id() != moved).then_some(Moves {
            root,
            moved: layout.find(moved)?,
            from: layout.holder(moved),
        })
    }

    /// At the rank `index` of `container`, counted with the content moved if it is there;
    /// `None` if it would not move.
    fn into(&self, container: &LayoutNode, index: usize) -> Option<ContentPlace> {
        let mut index = index;
        if let Some((from, rank)) = self.from
            && container.id() == from.id()
        {
            index -= usize::from(index > rank);
            if index == rank {
                return None;
            }
        }
        Some(ContentPlace::Into {
            container: container.id().to_owned(),
            index,
        })
    }

    /// The only content that stays in `container`, about to disappear once the content moved has
    /// left it: it takes its place.
    fn left_alone(&self, container: &LayoutNode) -> Option<&'a LayoutNode> {
        let (from, rank) = self.from?;
        match from.children() {
            [a, b] if from.id() == container.id() => Some(if rank == 0 { b } else { a }),
            _ => None,
        }
    }

    /// Beside `target`, on the side `side`.
    fn beside(&self, target: &LayoutNode, side: Side) -> Option<ContentPlace> {
        let direction = Some(side.direction());
        // The target, or what will take its place, may already be a split of this direction.
        for split in [Some(target), self.left_alone(target)]
            .into_iter()
            .flatten()
        {
            if split_direction(split) == direction {
                let end = split.children().len();
                return self.into(split, if side.is_before() { 0 } else { end });
            }
        }
        if let Some((parent, rank)) = self.root.holder(target.id()) {
            if split_direction(parent) == direction {
                return self.into(parent, rank + usize::from(!side.is_before()));
            }
            if target.id() != self.moved.id() && self.left_alone(parent).is_some() {
                return self.beside(parent, side);
            }
        }
        self.around(target, Some(side))
    }

    /// In a tab after `target`.
    fn in_tab(&self, target: &LayoutNode) -> Option<ContentPlace> {
        if is_stack(self.moved) || target.id() == self.moved.id() {
            return None;
        }
        if let Some((parent, rank)) = self.root.holder(target.id()) {
            if is_stack(parent) {
                if self.is_from(parent) {
                    return None;
                }
                return self.into(parent, rank + 1);
            }
            if self.left_alone(parent).is_some() {
                return self.in_tab(parent);
            }
        }
        self.around(target, None)
    }

    /// `true` if `container` holds the content moved.
    fn is_from(&self, container: &LayoutNode) -> bool {
        self.from
            .is_some_and(|(from, _)| from.id() == container.id())
    }

    fn around(&self, target: &LayoutNode, side: Option<Side>) -> Option<ContentPlace> {
        let content = target.id().to_owned();
        (target.id() != self.moved.id()).then_some(ContentPlace::Around { content, side })
    }

    /// The place at the point `at`, over the view `id` drawn at `area` in the window `window`, and
    /// the area to tint.
    fn over_view(
        &self,
        id: &str,
        area: Area,
        at: (f32, f32),
        window: Area,
    ) -> Option<(Area, ContentPlace)> {
        let (side, distance) = window.nearest_side(at, (1.0, 1.0));
        if distance < WINDOW_BAND {
            let place = self.beside(self.root, side)?;
            return Some((window.along(side, WINDOW_MARK), place));
        }
        let target = self.root.find(id)?;
        // A content does not go inside itself.
        if id != self.moved.id() && self.moved.find(id).is_some() {
            return None;
        }
        let size = (area.right - area.left, area.bottom - area.top);
        let (side, distance) = area.nearest_side(at, size);
        if distance >= SIDE_ZONE {
            return Some((area, self.in_tab(target)?));
        }
        // The view shown has the place of its stack.
        let target = (self.root.holder(id).map(|(parent, _)| parent))
            .filter(|parent| is_stack(parent))
            .unwrap_or(target);
        Some((area.along(side, 0.5), self.beside(target, side)?))
    }

    /// The same over the title of the tab `tab`: whole, even at the top of the window, for it is
    /// not much higher than the band of the edge.
    fn over_title(&self, tab: &str, area: Area, at: (f32, f32)) -> Option<(Area, ContentPlace)> {
        let (stack, rank) = self.root.holder(tab)?;
        let is_inside = self.moved.find(stack.id()).is_some();
        if is_inside || (is_stack(self.moved) && !self.is_from(stack)) {
            return None;
        }
        let after = at.0 > (area.left + area.right) / 2.0;
        let place = self.into(stack, rank + usize::from(after))?;
        let mut mark = area;
        if after {
            mark.left = area.right - TITLE_MARK;
        } else {
            mark.right = area.left + TITLE_MARK;
        }
        Some((mark, place))
    }
}

/// Where the content `content` goes in the window `window`, `None` for the main one: at the right
/// of all that it shows. `None` if it is all that this window holds.
pub(crate) fn to_window(
    layout: &WindowLayout,
    content: &str,
    window: Option<&str>,
) -> Option<ContentPlace> {
    match layout.root_of(window) {
        Some(root) => Moves::of(layout, content, root)?.beside(root, Side::Right),
        None => Some(ContentPlace::Window {
            window: window.map(str::to_owned),
        }),
    }
}

impl AppState {
    /// `true` while the content `content` and those that it holds can be dragged elsewhere: in
    /// design mode, when the layout can be arranged, if its window has several views or if another
    /// window is open.
    pub fn moves_contents(&self, content: &str) -> bool {
        // Most often out of the design mode, at each frame.
        if !self.arranges() {
            return false;
        }
        let Some(layout) = self.app.as_ref().map(|app| &app.layout) else {
            return false;
        };
        let Some((window, root)) = layout.window_with(content) else {
            return false;
        };
        let another = window.is_some() || layout.windows.iter().any(SecondaryWindow::is_open);
        (another || !root.children().is_empty()) && self.arrangement() == Some(Arrangement::Free)
    }

    /// Where the content `content`, held at the point `at` over `target`, which may be in another
    /// window, goes if it is dropped there: the area to tint and the intent. `None` if that changes
    /// nothing or is not possible. `window`: the place of the whole layout of that window.
    pub fn drop_content(
        &self,
        content: &str,
        target: DropTarget<'_>,
        at: (f32, f32),
        window: Area,
    ) -> Option<(Area, Intent)> {
        if !self.moves_contents(content) {
            return None;
        }
        let layout = &self.app.as_ref()?.layout;
        let moves = |over: &str| {
            let (_, root) = layout.window_with(over)?;
            Moves::of(layout, content, root)
        };
        let (mark, to) = match target {
            DropTarget::View { id, area } => moves(id)?.over_view(id, area, at, window)?,
            DropTarget::Title { tab, area } => moves(tab)?.over_title(tab, area, at)?,
            // Without content, or it has some since it was drawn.
            DropTarget::Window(empty) => match layout.root_of(empty) {
                None => (window, to_window(layout, content, empty)?),
                Some(_) => return None,
            },
        };
        let content = content.to_owned();
        Some((
            mark,
            Intent::Arrange(ArrangeIntent::MoveContent { content, to }),
        ))
    }
}
