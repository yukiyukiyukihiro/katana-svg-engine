/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::cluster::GlyphCluster;
use crate::svg_engine::usvg::{Text, TextChunk};

pub(super) fn clusters_length(clusters: &[GlyphCluster]) -> f32 {
    clusters.iter().fold(0.0, |w, cluster| w + cluster.advance)
}

pub(super) fn resolve_relative_shifts(
    text: &Text,
    chunk: &TextChunk,
    offset: usize,
    clusters: &[GlyphCluster],
) -> (Vec<(f32, f32)>, Vec<usize>) {
    /* WHY: dx と dy は文字の論理順に累積するため、表示順と分けて計算する。 */
    let mut logical_order: Vec<usize> = (0..clusters.len()).collect();
    logical_order.sort_by_key(|&i| clusters[i].byte_idx.value());

    let mut shifts = vec![(0.0, 0.0); clusters.len()];
    let (mut shift_x, mut shift_y) = (0.0, 0.0);
    for &i in &logical_order {
        let cp = offset + clusters[i].byte_idx.code_point_at(&chunk.text);
        shift_x += text.dx.get(cp).cloned().unwrap_or(0.0);
        shift_y += text.dy.get(cp).cloned().unwrap_or(0.0);
        shifts[i] = (shift_x, shift_y);
    }

    (shifts, logical_order)
}
