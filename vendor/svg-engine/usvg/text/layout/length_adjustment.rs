/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::cluster::GlyphCluster;
use crate::svg_engine::usvg::{LengthAdjust, TextChunk, TextFlow, TextSpan};

const MIN_CLUSTER_SCALE: f32 = 0.001;

pub(super) fn apply_length_adjust(chunk: &TextChunk, clusters: &mut [GlyphCluster]) {
    let is_horizontal = matches!(chunk.text_flow, TextFlow::Linear);

    for span in &chunk.spans {
        let target_width = match span.text_length {
            Some(v) => v,
            None => continue,
        };

        let (cluster_indexes, width) = span_cluster_width(span, clusters);

        if cluster_indexes.is_empty() {
            continue;
        }

        if span.length_adjust == LengthAdjust::Spacing {
            adjust_cluster_spacing(clusters, &cluster_indexes, target_width, width);
        } else {
            scale_span_clusters(
                clusters,
                &cluster_indexes,
                target_width / width,
                is_horizontal,
            );
        }
    }
}

fn adjust_cluster_spacing(
    clusters: &mut [GlyphCluster],
    indexes: &[usize],
    target_width: f32,
    width: f32,
) {
    let factor = if indexes.len() > 1 {
        (target_width - width) / (indexes.len() - 1) as f32
    } else {
        0.0
    };
    for &i in indexes {
        clusters[i].advance = clusters[i].width + factor;
        clusters[i].text_length_spacing = factor;
    }
}

fn span_cluster_width(span: &TextSpan, clusters: &[GlyphCluster]) -> (Vec<usize>, f32) {
    let mut cluster_indexes = Vec::new();
    for i in span.start..span.end {
        if let Some(index) = clusters.iter().position(|c| c.byte_idx.value() == i) {
            cluster_indexes.push(index);
        }
    }
    /* WHY: 複数codepointのclusterを重複して数えない。 */
    cluster_indexes.sort();
    cluster_indexes.dedup();
    let mut width = 0.0;
    for i in &cluster_indexes {
        width += clusters[*i].width;
    }
    (cluster_indexes, width)
}

fn scale_span_clusters(
    clusters: &mut [GlyphCluster],
    indexes: &[usize],
    factor: f32,
    is_horizontal: bool,
) {
    if factor < MIN_CLUSTER_SCALE {
        return;
    }
    for i in indexes {
        clusters[*i].transform = clusters[*i].transform.pre_scale(factor, 1.0);
        if !is_horizontal {
            clusters[*i].advance *= factor;
            clusters[*i].width *= factor;
        }
    }
}
