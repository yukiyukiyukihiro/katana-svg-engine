/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::converter;
use super::super::svgtree::{AId, EId, SvgNode};
use super::path::resolve_text_flow;
use super::span::resolve_text_span;
use super::{CharacterPosition, count_chars};
use crate::svg_engine::usvg::{TextAnchor, TextChunk, TextFlow, TextSpan};

struct IterState {
    chars_count: usize,
    split_chunk: bool,
    text_flow: TextFlow,
    chunks: Vec<TextChunk>,
}

pub(super) fn collect_text_chunks(
    text_node: SvgNode,
    pos_list: &[CharacterPosition],
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Vec<TextChunk> {
    let mut iter_state = IterState {
        chars_count: 0,
        split_chunk: false,
        text_flow: TextFlow::Linear,
        chunks: Vec::new(),
    };

    collect_text_chunks_impl(text_node, pos_list, state, cache, &mut iter_state);

    iter_state.chunks
}

fn collect_text_chunks_impl(
    parent: SvgNode,
    pos_list: &[CharacterPosition],
    state: &converter::State,
    cache: &mut converter::Cache,
    iter_state: &mut IterState,
) {
    for child in parent.children() {
        if child.is_element() {
            collect_element_chunks(child, pos_list, state, cache, iter_state);
            continue;
        }

        collect_text_child(parent, child, pos_list, state, cache, iter_state);
    }
}

fn collect_text_child(
    parent: SvgNode,
    child: SvgNode,
    pos_list: &[CharacterPosition],
    state: &converter::State,
    cache: &mut converter::Cache,
    iter_state: &mut IterState,
) {
    if !parent.is_visible_element(state.opt) {
        iter_state.chars_count += child.text().chars().count();
        return;
    }

    let anchor = parent.find_attribute(AId::TextAnchor).unwrap_or_default();

    let Some(span) = resolve_text_span(parent, state, cache) else {
        iter_state.chars_count += child.text().chars().count();
        return;
    };

    append_text_characters(child, &span, anchor, pos_list, iter_state);
}

fn append_text_characters(
    child: SvgNode,
    span: &TextSpan,
    anchor: TextAnchor,
    pos_list: &[CharacterPosition],
    iter_state: &mut IterState,
) {
    let mut is_new_span = true;
    for c in child.text().chars() {
        let is_new_chunk = starts_text_chunk(pos_list, iter_state);
        iter_state.split_chunk = false;

        if !is_new_chunk && let Some(chunk) = iter_state.chunks.last_mut() {
            append_to_text_chunk(c, span, is_new_span, chunk);
        } else {
            start_text_chunk(c, span, anchor, pos_list, iter_state);
        }

        is_new_span = false;
        iter_state.chars_count += 1;
    }
}

fn starts_text_chunk(pos_list: &[CharacterPosition], iter_state: &IterState) -> bool {
    /* WHY: 絶対座標と textPath の境界で描画単位が変わる。 */
    pos_list[iter_state.chars_count].x.is_some()
        || pos_list[iter_state.chars_count].y.is_some()
        || iter_state.split_chunk
}

fn start_text_chunk(
    c: char,
    span: &TextSpan,
    anchor: TextAnchor,
    pos_list: &[CharacterPosition],
    iter_state: &mut IterState,
) {
    let mut span = span.clone();
    span.start = 0;
    span.end = c.len_utf8();
    iter_state.chunks.push(TextChunk {
        x: pos_list[iter_state.chars_count].x,
        y: pos_list[iter_state.chars_count].y,
        anchor,
        spans: vec![span],
        text_flow: iter_state.text_flow.clone(),
        text: c.to_string(),
    });
}

fn append_to_text_chunk(c: char, span: &TextSpan, is_new_span: bool, chunk: &mut TextChunk) {
    let start = chunk.text.len();
    chunk.text.push(c);
    let end = chunk.text.len();
    if !is_new_span && let Some(span) = chunk.spans.last_mut() {
        span.end = end;
    } else {
        let mut span = span.clone();
        span.start = start;
        span.end = end;
        chunk.spans.push(span);
    }
}

fn collect_element_chunks(
    child: SvgNode,
    pos_list: &[CharacterPosition],
    state: &converter::State,
    cache: &mut converter::Cache,
    iter_state: &mut IterState,
) {
    if child.tag_name() == Some(EId::TextPath) {
        match resolve_text_flow(child, state) {
            Some(v) => iter_state.text_flow = v,
            None => {
                /* WHY: 無効なパスを飛ばしても、後続の文字位置には数える。 */
                iter_state.chars_count += count_chars(child);
                return;
            }
        }
        iter_state.split_chunk = true;
    }
    collect_text_chunks_impl(child, pos_list, state, cache, iter_state);
    iter_state.text_flow = TextFlow::Linear;
    /* WHY: textPath 直後の文字は通常の配置に戻る。 */
    if child.tag_name() == Some(EId::TextPath) {
        iter_state.split_chunk = true;
    }
}
