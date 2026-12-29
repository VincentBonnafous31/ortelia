//! The smallest height of the views that show rows: a separator stops before it hides the last two
//! rows of a table or of a tree. egui_tiles only knows one smallest size, the same for the widths
//! and the heights, whatever is drawn above the rows (the band of the design mode, a toolbar on
//! two lines, the titles of the tabs): its shares are corrected after a move.
//!
//! Only a move is limited: a window made lower keeps the parts of its splits.

use std::collections::HashMap;

use egui_tiles::{Container, LinearDir, Tile, TileId, Tiles};

use super::Pane;

/// The heights, in points, under which the views drawn in a frame hide their last rows, by tile.
/// A view without rows is not there.
pub(super) type RowsHeights = HashMap<TileId, f32>;

/// The shares of the children of each vertical split.
pub(super) type HeightShares = Vec<(TileId, Vec<f32>)>;

/// The shares of the vertical splits among `containers`.
pub(super) fn height_shares(tiles: &Tiles<Pane>, containers: &[(String, TileId)]) -> HeightShares {
    (containers.iter())
        .filter_map(|&(_, tile)| match tiles.get(tile)? {
            Tile::Container(Container::Linear(linear)) if linear.dir == LinearDir::Vertical => {
                let shares = linear.children.iter().map(|&child| linear.shares[child]);
                Some((tile, shares.collect()))
            }
            _ => None,
        })
        .collect()
}

/// Corrects the shares that a separator just moved gave, `before` those of the frame drawn, so
/// that no view goes under its height of `heights`. With `pushes`, a view that cannot shrink any
/// more pushes the next one.
pub(super) fn keep_rows(
    tiles: &mut Tiles<Pane>,
    before: &HeightShares,
    heights: &RowsHeights,
    pushes: bool,
) {
    for (split, before) in before {
        let Some(Tile::Container(Container::Linear(linear))) = tiles.get(*split) else {
            continue;
        };
        let children = linear.children.clone();
        let after: Vec<f32> = children.iter().map(|&child| linear.shares[child]).collect();
        let drawn: f32 = children.iter().map(|&child| height(tiles, child)).sum();
        if after == *before || drawn <= 0.0 {
            continue;
        }
        let share_per_point = before.iter().sum::<f32>() / drawn;
        let least: Vec<f32> = (children.iter())
            .map(|&child| least_height(tiles, child, heights) * share_per_point)
            .collect();
        let limited = limit(before, &after, &least, pushes);
        if let Some(Tile::Container(Container::Linear(linear))) = tiles.get_mut(*split) {
            for (child, share) in children.into_iter().zip(limited) {
                linear.shares.set_share(child, share);
            }
        }
    }
}

/// The shares after a move from `before` to `after`, where one child grew at the expense of its
/// neighbours on one side: each gives at most what it has above its share of `least`, the nearest
/// first, and only the nearest without `pushes`.
fn limit(before: &[f32], after: &[f32], least: &[f32], pushes: bool) -> Vec<f32> {
    let mut shares = before.to_vec();
    let Some(grown) = (0..before.len()).find(|&i| after[i] > before[i]) else {
        return shares;
    };
    let is_below = (grown + 1..before.len()).any(|i| after[i] < before[i]);
    let givers: Vec<usize> = if is_below {
        (grown + 1..before.len()).collect()
    } else {
        (0..grown).rev().collect()
    };
    let reach = if pushes { givers.len() } else { 1 };
    let mut wanted = after[grown] - before[grown];
    for i in givers.into_iter().take(reach) {
        let given = (before[i] - least[i]).clamp(0.0, wanted);
        shares[i] -= given;
        shares[grown] += given;
        wanted -= given;
    }
    shares
}

/// The height under which a view of `tile` hides its last rows; 0 without rows.
fn least_height(tiles: &Tiles<Pane>, tile: TileId, heights: &RowsHeights) -> f32 {
    let least = |child: TileId| least_height(tiles, child, heights);
    match tiles.get(tile) {
        Some(Tile::Pane(_)) => heights.get(&tile).copied().unwrap_or(0.0),
        Some(Tile::Container(Container::Tabs(tabs))) => tabs.active.map_or(0.0, |shown| {
            // With the titles.
            least(shown) + height(tiles, tile) - height(tiles, shown)
        }),
        Some(Tile::Container(Container::Linear(linear))) => {
            let children = linear.children.iter().copied();
            match linear.dir {
                LinearDir::Horizontal => children.map(least).fold(0.0, f32::max),
                LinearDir::Vertical => {
                    let drawn: f32 = children.clone().map(|child| height(tiles, child)).sum();
                    // With the separators.
                    children.map(least).sum::<f32>() + height(tiles, tile) - drawn
                }
            }
        }
        _ => 0.0,
    }
}

/// The height of `tile` in the frame drawn.
fn height(tiles: &Tiles<Pane>, tile: TileId) -> f32 {
    tiles.rect(tile).map_or(0.0, |rect| rect.height())
}

#[cfg(test)]
mod tests;
