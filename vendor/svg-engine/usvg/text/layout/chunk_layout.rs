/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::chunk_shaping::process_chunk;
use super::cluster::GlyphCluster;
use super::font_database::{FontsCache, load_text_fonts};
use super::length_adjustment::apply_length_adjust;
use super::linear_placement::resolve_clusters_positions;
use super::span_layout::{SpanLayoutContext, layout_chunk_spans};
use super::{QUARTER_TURN_DEGREES, Span};
use crate::svg_engine::usvg::tree::BBox;
use crate::svg_engine::usvg::{FontResolver, Text, TextChunk, TextFlow, WritingMode};
use std::sync::Arc;
use tiny_skia_path::{NonZeroRect, Transform};

impl TextLayoutState {
    pub(in crate::svg_engine::usvg::text) fn layout_text(
        text_node: &Text,
        resolver: &FontResolver,
        fontdb: &mut Arc<fontdb::Database>,
    ) -> Option<(Vec<Span>, NonZeroRect)> {
        let fonts_cache = load_text_fonts(text_node, resolver, fontdb);
        let mut state = TextLayoutState::default();
        for chunk in &text_node.chunks {
            layout_chunk(text_node, chunk, &fonts_cache, resolver, fontdb, &mut state);
        }
        let bbox = state.bbox.to_non_zero_rect()?;
        Some((state.spans, bbox))
    }
}

#[derive(Default)]
pub(in crate::svg_engine::usvg::text) struct TextLayoutState {
    spans: Vec<Span>,
    char_offset: usize,
    last_x: f32,
    last_y: f32,
    bbox: BBox,
}

fn layout_chunk(
    text_node: &Text,
    chunk: &TextChunk,
    fonts_cache: &FontsCache,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
    state: &mut TextLayoutState,
) {
    let (x, y) = chunk_origin(chunk, state);
    let prepared = prepare_layout_clusters(
        text_node,
        chunk,
        fonts_cache,
        resolver,
        fontdb,
        state.char_offset,
    );
    /* WHY: 字形が得られないchunkも、後続の位置指定に使う文字オフセットを進める。 */
    state.char_offset += chunk.text.chars().count();
    if let Some((clusters, mut curr_pos)) = prepared {
        let text_ts = chunk_text_transform(text_node.writing_mode, &chunk.text_flow, x, y);
        let context = SpanLayoutContext {
            text_node,
            chunk,
            fonts_cache,
            clusters: &clusters,
            text_ts,
            x,
            y,
        };
        layout_chunk_spans(&context, &mut state.bbox, &mut state.spans);
        finish_chunk_position(state, &context, &mut curr_pos);
    }
}

fn chunk_origin(chunk: &TextChunk, state: &TextLayoutState) -> (f32, f32) {
    match chunk.text_flow {
        TextFlow::Linear => (
            chunk.x.unwrap_or(state.last_x),
            chunk.y.unwrap_or(state.last_y),
        ),
        TextFlow::Path(_) => (0.0, 0.0),
    }
}

fn finish_chunk_position(
    state: &mut TextLayoutState,
    context: &SpanLayoutContext<'_>,
    curr_pos: &mut (f32, f32),
) {
    if context.text_node.writing_mode == WritingMode::TopToBottom {
        if let TextFlow::Linear = context.chunk.text_flow {
            std::mem::swap(&mut curr_pos.0, &mut curr_pos.1);
        }
    }
    state.last_x = context.x + curr_pos.0;
    state.last_y = context.y + curr_pos.1;
}

fn prepare_layout_clusters(
    text_node: &Text,
    chunk: &TextChunk,
    fonts_cache: &FontsCache,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
    char_offset: usize,
) -> Option<(Vec<GlyphCluster>, (f32, f32))> {
    let mut clusters = process_chunk(chunk, fonts_cache, resolver, fontdb, text_node.writing_mode);
    if clusters.is_empty() {
        return None;
    }
    apply_length_adjust(chunk, &mut clusters);
    let curr_pos = resolve_clusters_positions(
        text_node,
        chunk,
        char_offset,
        text_node.writing_mode,
        fonts_cache,
        &mut clusters,
    );
    Some((clusters, curr_pos))
}

fn chunk_text_transform(mode: WritingMode, flow: &TextFlow, x: f32, y: f32) -> Transform {
    let mut transform = Transform::default();
    if mode == WritingMode::TopToBottom {
        if let TextFlow::Linear = flow {
            transform = transform.pre_rotate_at(QUARTER_TURN_DEGREES, x, y);
        }
    }
    transform
}
