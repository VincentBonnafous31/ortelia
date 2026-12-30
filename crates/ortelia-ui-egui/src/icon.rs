//! The icons of the application: registered once with egui, then drawn where the presentation
//! gives them (the rows of a tree, the banner of a form), with their decorations.
//!
//! The SVG files were read and checked by ortelia-service when the application opened: here,
//! their bytes are handed to egui under the URI `bytes://ortelia/icon/<index>.svg`, and the SVG
//! loader of egui_extras rasterizes them at the scale of the screen. With the bytes in memory,
//! this loader is synchronous: an icon is drawn from the first frame where it appears.
//!
//! The image of a file that an object designates is registered the first time it is drawn, under
//! `bytes://ortelia/file/<number>-<version>.svg`: its number is that of its file, in both
//! applications, and a new version of its content takes the place of the former one.
//!
//! The marks of the severities of validation (error, warning, notice) are icons of Ortelia
//! itself, included in the program (`icons/error.svg`, `warning.svg`, `info.svg`) and
//! registered with those of the application.

use std::collections::HashMap;

use egui::{Id, Image, Rect, Vec2};
use ortelia_presentation::{
    Corner, FileImage, IconId, IconImage, LoadedIcon, ObjectIcon, Severity,
};

use crate::scope::{self, Scope};

/// The side of an icon, in points: the height of a line of text.
pub(crate) const ICON_SIZE: f32 = 16.0;

/// The side of a decoration, in points.
const DECORATION_SIZE: f32 = 9.0;

/// The URIs of the marks of the severities of validation, and their bytes.
pub(crate) const ERROR_MARK_URI: &str = "bytes://ortelia/builtin/error.svg";
pub(crate) const WARNING_MARK_URI: &str = "bytes://ortelia/builtin/warning.svg";
pub(crate) const INFO_MARK_URI: &str = "bytes://ortelia/builtin/info.svg";
/// The URI of the icon of the button "Follow selection" of a tree.
pub(crate) const FOLLOW_URI: &str = "bytes://ortelia/builtin/follow.svg";
/// The URIs of the icons of the buttons of a tree that unfold and fold everything.
pub(crate) const EXPAND_ALL_URI: &str = "bytes://ortelia/builtin/expand-all.svg";
pub(crate) const COLLAPSE_ALL_URI: &str = "bytes://ortelia/builtin/collapse-all.svg";
/// The URI of the icon of the button that turns a view over, in design mode.
pub(crate) const CONFIGURE_URI: &str = "bytes://ortelia/builtin/configure.svg";
/// The URIs of the funnel of a header: its column has no filter, or has one.
pub(crate) const FILTER_URI: &str = "bytes://ortelia/builtin/filter.svg";
pub(crate) const FILTER_ACTIVE_URI: &str = "bytes://ortelia/builtin/filter-active.svg";
/// The URIs of the icons of the buttons of a list in a form.
pub(crate) const ADD_URI: &str = "bytes://ortelia/builtin/add.svg";
pub(crate) const REMOVE_URI: &str = "bytes://ortelia/builtin/remove.svg";
pub(crate) const MOVE_UP_URI: &str = "bytes://ortelia/builtin/move-up.svg";
pub(crate) const MOVE_DOWN_URI: &str = "bytes://ortelia/builtin/move-down.svg";
pub(crate) const MOVE_IN_URI: &str = "bytes://ortelia/builtin/move-in.svg";
pub(crate) const MOVE_OUT_URI: &str = "bytes://ortelia/builtin/move-out.svg";
/// The icons of Ortelia itself: the marks, and the buttons of a tree, of a view, of a header and
/// of a list.
const BUILTIN: [(&str, &[u8]); 15] = [
    (ERROR_MARK_URI, include_bytes!("../icons/error.svg")),
    (WARNING_MARK_URI, include_bytes!("../icons/warning.svg")),
    (INFO_MARK_URI, include_bytes!("../icons/info.svg")),
    (FOLLOW_URI, include_bytes!("../icons/follow.svg")),
    (EXPAND_ALL_URI, include_bytes!("../icons/expand-all.svg")),
    (
        COLLAPSE_ALL_URI,
        include_bytes!("../icons/collapse-all.svg"),
    ),
    (CONFIGURE_URI, include_bytes!("../icons/configure.svg")),
    (FILTER_URI, include_bytes!("../icons/filter.svg")),
    (
        FILTER_ACTIVE_URI,
        include_bytes!("../icons/filter-active.svg"),
    ),
    (ADD_URI, include_bytes!("../icons/add.svg")),
    (REMOVE_URI, include_bytes!("../icons/remove.svg")),
    (MOVE_UP_URI, include_bytes!("../icons/move-up.svg")),
    (MOVE_DOWN_URI, include_bytes!("../icons/move-down.svg")),
    (MOVE_IN_URI, include_bytes!("../icons/move-in.svg")),
    (MOVE_OUT_URI, include_bytes!("../icons/move-out.svg")),
];

/// The image of an icon of Ortelia, one of the URIs above, at the size of the icons.
pub(crate) fn builtin(uri: &'static str) -> egui::Image<'static> {
    egui::Image::new(uri).fit_to_exact_size(egui::vec2(ICON_SIZE, ICON_SIZE))
}

/// A button drawn by the icon of Ortelia `uri` only, without frame until hovered; its text is
/// given by [`named`], once it is drawn.
pub(crate) fn button(uri: &'static str) -> egui::Button<'static> {
    egui::Button::new(builtin(uri)).frame_when_inactive(false)
}

/// Names `response`, a button drawn by its icon: for the accessibility tree, and by its tooltip,
/// whether it is enabled or not.
pub(crate) fn named(response: egui::Response, name: &str) -> egui::Response {
    (response.accessible_name(name))
        .on_hover_text(name)
        .on_disabled_hover_text(name)
}

/// The URI of the mark of `severity`.
pub(crate) fn mark_uri(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => ERROR_MARK_URI,
        Severity::Warning => WARNING_MARK_URI,
        Severity::Info => INFO_MARK_URI,
    }
}

/// The URI of the icon `icon` of the application of scope `scope`, under which its bytes are
/// registered: the icons of the two applications have the same indices.
fn uri(scope: Scope, icon: IconId) -> String {
    format!("{}{}.svg", scope.icon_prefix(), icon.0)
}

/// Registers the image loaders and the bytes of the icons of the application being drawn with
/// egui, once per context, application and `generation` of it: the following calls only read a
/// note in the memory of egui. A new generation may have other icons under the same indices: the
/// former ones are forgotten first, their textures included.
pub(crate) fn register(ctx: &egui::Context, icons: &[LoadedIcon], generation: u64) {
    let scope = scope::current(ctx);
    let note = scope::id(ctx, "ortelia icons registered");
    // The generation registered, and the number of its icons.
    let registered = ctx.data(|data| data.get_temp::<(u64, usize)>(note));
    if registered.is_some_and(|(registered, _)| registered == generation) {
        return;
    }
    egui_extras::install_image_loaders(ctx);
    for index in 0..registered.map_or(0, |(_, count)| count) {
        ctx.forget_image(&uri(scope, IconId(index)));
    }
    for (index, icon) in icons.iter().enumerate() {
        // `Arc<[u8]>` becomes `Bytes::Shared`: the bytes are shared, not copied.
        ctx.include_bytes(uri(scope, IconId(index)), icon.bytes.clone());
    }
    for (uri, bytes) in BUILTIN {
        ctx.include_bytes(uri, bytes);
    }
    ctx.data_mut(|data| data.insert_temp(note, (generation, icons.len())));
}

/// The URI of the image `image` of a file, whose bytes are registered at the first drawing of
/// each version; the former version is forgotten, its texture included.
pub(crate) fn file_uri(ctx: &egui::Context, image: &FileImage) -> String {
    let uri = version_uri(image.number, image.version);
    let former = file_versions(ctx, |versions| versions.insert(image.number, image.version));
    if former != Some(image.version) {
        if let Some(former) = former {
            ctx.forget_image(&version_uri(image.number, former));
        }
        ctx.include_bytes(uri.clone(), image.bytes.clone());
    }
    uri
}

/// Forgets the image of the file of number `number`, its textures included; it is registered
/// again if it is drawn later.
pub(crate) fn forget_file(ctx: &egui::Context, number: u64) {
    if let Some(version) = file_versions(ctx, |versions| versions.remove(&number)) {
        ctx.forget_image(&version_uri(number, version));
    }
}

fn version_uri(number: u64, version: u64) -> String {
    format!("bytes://ortelia/file/{number}-{version}.svg")
}

/// What `change` does with the version registered of each file. Not by application: the numbers
/// of the files are those of the program.
fn file_versions(
    ctx: &egui::Context,
    change: impl FnOnce(&mut HashMap<u64, u64>) -> Option<u64>,
) -> Option<u64> {
    let note = Id::unique("ortelia images of files");
    ctx.data_mut(|data| change(data.get_temp_mut_or_default(note)))
}

/// The URI of the image `image`, registered.
fn image_uri(ctx: &egui::Context, image: &IconImage) -> String {
    match image {
        IconImage::Declared(icon) => uri(scope::current(ctx), *icon),
        IconImage::File(image) => file_uri(ctx, image),
    }
}

/// The image of the icon of `icon`, in a square of [`ICON_SIZE`] points, without its
/// decorations: for a place where egui lays it out itself, next to a text (an entry of a list).
pub(crate) fn image(ctx: &egui::Context, icon: &ObjectIcon) -> Option<Image<'static>> {
    let uri = image_uri(ctx, icon.icon.as_ref()?);
    Some(Image::new(uri).fit_to_exact_size(Vec2::splat(ICON_SIZE)))
}

/// Draws the icon `icon` and its decorations in a square of [`ICON_SIZE`] points, at the current
/// place of `ui`, then the mark of the severity `marked`, if any, in its bottom left corner,
/// over the decorations. The icon is an image of AccessKit without a name: it is decorative, and
/// the label that follows already names the object; the caller names it otherwise.
pub(crate) fn draw(
    ui: &mut egui::Ui,
    icon: &ObjectIcon,
    marked: Option<Severity>,
) -> egui::Response {
    let response = match image(ui.ctx(), icon) {
        Some(image) => ui.add(image),
        // Decorations alone: the room of the icon is kept, so that they stay in their corner.
        None => {
            let size = Vec2::splat(ICON_SIZE);
            let response = ui.allocate_response(size, egui::Sense::hover());
            response.widget_info(|| egui::WidgetInfo::new(egui::Role::Image));
            response
        }
    };
    // In a justified layout, the response covers the whole place: the icon is drawn at its size.
    let rect = ui
        .layout()
        .align_size_within_rect(Vec2::splat(ICON_SIZE), response.rect);
    for &(decoration, corner) in &icon.decorations {
        Image::new(uri(scope::current(ui.ctx()), decoration))
            .paint_at(ui, corner_rect(rect, corner));
    }
    if let Some(severity) = marked {
        Image::new(mark_uri(severity)).paint_at(ui, corner_rect(rect, Corner::BottomLeft));
    }
    response
}

/// The square of a decoration, in the corner `corner` of the square `rect` of an icon.
fn corner_rect(rect: Rect, corner: Corner) -> Rect {
    let size = Vec2::splat(DECORATION_SIZE);
    let min = match corner {
        Corner::TopLeft => rect.min,
        Corner::TopRight => egui::pos2(rect.max.x - DECORATION_SIZE, rect.min.y),
        Corner::BottomLeft => egui::pos2(rect.min.x, rect.max.y - DECORATION_SIZE),
        Corner::BottomRight => rect.max - size,
    };
    Rect::from_min_size(min, size)
}

#[cfg(test)]
mod tests;
