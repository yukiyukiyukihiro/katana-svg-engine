/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::cluster::GlyphCluster;
use super::cluster_spacing::glyphs_to_clusters;
use super::font_database::FontsCache;
use super::text_index::span_contains;
use super::{Glyph, ResolvedFont};
use crate::svg_engine::usvg::{FontResolver, TextChunk, TextSpan, WritingMode};
use std::collections::HashSet;
use std::sync::Arc;

/* WHY: 双方向テキストでは一つの span が連続しているとは限らず、合字で字形数も変わる。各フォントで全体を成形し、最初の結果をクラスタ単位で置き換える。 */

/// Converts a text chunk into a list of outlined clusters.
///
/// This function will do the BIDI reordering, text shaping and glyphs outlining,
/// but not the text layouting. So all clusters are in the 0x0 position.
pub(super) fn process_chunk(
    chunk: &TextChunk,
    fonts_cache: &FontsCache,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
    writing_mode: WritingMode,
) -> Vec<GlyphCluster> {
    let glyphs = shape_chunk_glyphs(chunk, fonts_cache, resolver, fontdb);
    glyphs_to_clusters(chunk, &glyphs, writing_mode)
}

fn shape_chunk_glyphs(
    chunk: &TextChunk,
    fonts_cache: &FontsCache,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
) -> Vec<Glyph> {
    /* WHY: グリフの分割で同じ文字位置が複数回現れるため、置換済みの位置を記録する。 */
    let mut positions = HashSet::new();

    let mut glyphs = Vec::new();
    for span in &chunk.spans {
        let font = match fonts_cache.get(&span.font) {
            Some(v) => v.clone(),
            None => continue,
        };

        let tmp_glyphs = shape_chunk_span(chunk, span, font, resolver, fontdb);

        /* WHY: 最初の字形列を後続の置換の基準にする。 */
        if glyphs.is_empty() {
            glyphs = tmp_glyphs;
            continue;
        }

        merge_span_glyphs(span, &mut glyphs, tmp_glyphs, &mut positions);
    }

    glyphs
}

fn shape_chunk_span(
    chunk: &TextChunk,
    span: &TextSpan,
    font: Arc<ResolvedFont>,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
) -> Vec<Glyph> {
    Glyph::shape_text(
        &chunk.text,
        font,
        span.small_caps,
        span.apply_kerning,
        &span.font,
        span.font_size.get(),
        span.font_optical_sizing,
        resolver,
        fontdb,
    )
}

fn merge_span_glyphs(
    span: &TextSpan,
    glyphs: &mut Vec<Glyph>,
    new_glyphs: Vec<Glyph>,
    positions: &mut HashSet<usize>,
) {
    positions.clear();
    let mut iter = new_glyphs.into_iter();
    while let Some(new_glyph) = iter.next() {
        if !span_contains(span, new_glyph.byte_idx) {
            continue;
        }

        let Some(idx) = glyphs
            .iter()
            .position(|g| g.byte_idx == new_glyph.byte_idx)
            .filter(|pos| !positions.contains(pos))
        else {
            continue;
        };

        positions.insert(idx);

        resize_glyph_cluster(glyphs, idx, new_glyph.cluster_len, &mut iter);

        glyphs[idx] = new_glyph;
    }
}

fn resize_glyph_cluster(
    glyphs: &mut Vec<Glyph>,
    idx: usize,
    new_len: usize,
    iter: &mut std::vec::IntoIter<Glyph>,
) {
    let prev_cluster_len = glyphs[idx].cluster_len;
    if prev_cluster_len < new_len {
        for _ in 1..new_len {
            glyphs.remove(idx + 1);
        }
    } else if prev_cluster_len > new_len {
        for j in 1..prev_cluster_len {
            let Some(g) = iter.next() else { break };
            glyphs.insert(idx + j, g);
        }
    }
}
