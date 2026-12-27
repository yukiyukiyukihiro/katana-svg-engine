/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ZERO_TOLERANCE_ULPS;
use super::baseline::{process_anchor, resolve_baseline};
use super::cluster::GlyphCluster;
use super::cluster_offsets::{clusters_length, resolve_relative_shifts};
use super::font_database::FontsCache;
use super::path_normals::{PathNormal, collect_normals};
use super::text_index::chunk_span_at;
use crate::svg_engine::usvg::{ApproxZeroUlps, Text, TextChunk, TextPath, WritingMode};
use tiny_skia_path::Transform;

pub(super) fn resolve_clusters_positions_path(
    text: &Text,
    chunk: &TextChunk,
    char_offset: usize,
    path: &TextPath,
    writing_mode: WritingMode,
    fonts_cache: &FontsCache,
    clusters: &mut [GlyphCluster],
) -> (f32, f32) {
    let mut last_x = 0.0;
    let mut last_y = 0.0;

    let (shifts, _) = resolve_relative_shifts(text, chunk, char_offset, clusters);

    let start_offset = text_path_start_offset(chunk, path, writing_mode, clusters);

    let normals = collect_normals(text, clusters, &shifts, &path.path, start_offset);
    let placement = PathPlacement {
        text,
        chunk,
        char_offset,
        writing_mode,
        fonts_cache,
    };
    for ((cluster, normal), (_, dy)) in clusters.iter_mut().zip(normals).zip(shifts) {
        if let Some((x, y)) = position_cluster_on_path(&placement, cluster, normal, dy) {
            last_x = x;
            last_y = y;
        }
    }

    (last_x, last_y)
}

fn text_path_start_offset(
    chunk: &TextChunk,
    path: &TextPath,
    writing_mode: WritingMode,
    clusters: &[GlyphCluster],
) -> f32 {
    /* WHY: textPath上の追加offsetには横書きでx、縦書きでyを使う。 */
    let chunk_offset = match writing_mode {
        WritingMode::LeftToRight => chunk.x.unwrap_or(0.0),
        WritingMode::TopToBottom => chunk.y.unwrap_or(0.0),
    };
    chunk_offset + path.start_offset + process_anchor(chunk.anchor, clusters_length(clusters))
}

struct PathPlacement<'a> {
    text: &'a Text,
    chunk: &'a TextChunk,
    char_offset: usize,
    writing_mode: WritingMode,
    fonts_cache: &'a FontsCache,
}

fn position_cluster_on_path(
    placement: &PathPlacement<'_>,
    cluster: &mut GlyphCluster,
    normal: Option<PathNormal>,
    dy: f32,
) -> Option<(f32, f32)> {
    let Some(normal) = normal else {
        cluster.visible = false;
        return None;
    };
    let (x, y, angle) = (normal.x, normal.y, normal.angle);
    cluster.has_relative_shift = true;
    let orig_ts = cluster.transform;
    let half_width = cluster.width / 2.0;
    cluster.transform = Transform::default();
    cluster.transform = cluster.transform.pre_translate(x - half_width, y);
    cluster.transform = cluster.transform.pre_rotate_at(angle, half_width, 0.0);
    let cp = placement.char_offset + cluster.byte_idx.code_point_at(&placement.chunk.text);
    let baseline_shift = path_baseline_shift(placement, cluster);
    apply_path_offsets(placement, cluster, cp, dy, baseline_shift);
    cluster.transform = cluster.transform.pre_concat(orig_ts);
    Some((x + cluster.advance, y))
}

fn apply_path_offsets(
    placement: &PathPlacement<'_>,
    cluster: &mut GlyphCluster,
    cp: usize,
    dy: f32,
    baseline_shift: f32,
) {
    if !dy.approx_zero_ulps(ZERO_TOLERANCE_ULPS)
        || !baseline_shift.approx_zero_ulps(ZERO_TOLERANCE_ULPS)
    {
        let shift = kurbo::Vec2::new(0.0, (dy - baseline_shift) as f64);
        cluster.transform = cluster
            .transform
            .pre_translate(shift.x as f32, shift.y as f32);
    }
    let angle = placement.text.rotate.get(cp).copied().unwrap_or_default();
    if !angle.approx_zero_ulps(ZERO_TOLERANCE_ULPS) {
        cluster.transform = cluster.transform.pre_rotate(angle);
    }
}

fn path_baseline_shift(placement: &PathPlacement<'_>, cluster: &GlyphCluster) -> f32 {
    chunk_span_at(placement.chunk, cluster.byte_idx)
        .map(|span| {
            let font = match placement.fonts_cache.get(&span.font) {
                Some(v) => v,
                None => return 0.0,
            };
            -resolve_baseline(span, font, placement.writing_mode)
        })
        .unwrap_or(0.0)
}
