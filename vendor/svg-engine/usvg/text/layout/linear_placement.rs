/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ZERO_TOLERANCE_ULPS;
use super::baseline::process_anchor;
use super::cluster::GlyphCluster;
use super::cluster_offsets::resolve_relative_shifts;
use super::font_database::FontsCache;
use super::path_placement::resolve_clusters_positions_path;
use crate::svg_engine::usvg::{ApproxZeroUlps, Text, TextChunk, TextFlow, WritingMode};

/// Resolves clusters positions.
///
/// Mainly sets the `transform` property.
///
/// Returns the last text position. The next text chunk should start from that position.
pub(super) fn resolve_clusters_positions(
    text: &Text,
    chunk: &TextChunk,
    char_offset: usize,
    writing_mode: WritingMode,
    fonts_cache: &FontsCache,
    clusters: &mut [GlyphCluster],
) -> (f32, f32) {
    match chunk.text_flow {
        TextFlow::Linear => {
            resolve_clusters_positions_horizontal(text, chunk, char_offset, writing_mode, clusters)
        }
        TextFlow::Path(ref path) => resolve_clusters_positions_path(
            text,
            chunk,
            char_offset,
            path,
            writing_mode,
            fonts_cache,
            clusters,
        ),
    }
}

fn resolve_clusters_positions_horizontal(
    text: &Text,
    chunk: &TextChunk,
    offset: usize,
    writing_mode: WritingMode,
    clusters: &mut [GlyphCluster],
) -> (f32, f32) {
    let (mut shifts, logical_order) = resolve_relative_shifts(text, chunk, offset, clusters);
    let first = logical_order[0];
    let last = logical_order[logical_order.len() - 1];

    /* WHY: 縦書きは横書きの配置を回転するため、位置の補正も同じ軸に揃える。 */
    if writing_mode == WritingMode::TopToBottom {
        for shift in &mut shifts {
            *shift = (shift.1, -shift.0);
        }
    }

    for i in 1..clusters.len() {
        if shifts[i] != shifts[i - 1] {
            clusters[i].has_relative_shift = true;
        }
    }

    let (left, right) = horizontal_cluster_extent(clusters, &shifts);
    let x = shifts[first].0 - left + process_anchor(chunk.anchor, right - left);
    let x = place_horizontal_clusters(text, chunk, offset, clusters, &shifts, x);

    (x + shifts[last].0, shifts[last].1)
}

fn place_horizontal_clusters(
    text: &Text,
    chunk: &TextChunk,
    offset: usize,
    clusters: &mut [GlyphCluster],
    shifts: &[(f32, f32)],
    mut x: f32,
) -> f32 {
    for (cluster, (shift_x, shift_y)) in clusters.iter_mut().zip(shifts) {
        let cp = offset + cluster.byte_idx.code_point_at(&chunk.text);

        cluster.transform = cluster.transform.pre_translate(x + shift_x, *shift_y);

        let angle = text.rotate.get(cp).copied().unwrap_or_default();
        if !angle.approx_zero_ulps(ZERO_TOLERANCE_ULPS) {
            cluster.transform = cluster.transform.pre_rotate(angle);
            cluster.has_relative_shift = true;
        }

        x += cluster.advance;
    }

    x
}

fn horizontal_cluster_extent(clusters: &[GlyphCluster], shifts: &[(f32, f32)]) -> (f32, f32) {
    let mut left = f32::INFINITY;
    let mut right = f32::NEG_INFINITY;
    let mut advance = 0.0;
    for (cluster, (shift_x, _)) in clusters.iter().zip(shifts) {
        let start = advance + shift_x;
        let end = start + cluster.advance - cluster.text_length_spacing;
        left = left.min(start).min(end);
        right = right.max(start).max(end);
        advance += cluster.advance;
    }
    (left, right)
}
