/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::converter;
use super::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::text;
use crate::svg_engine::usvg::{
    Group, Node, Rect, Text, TextChunk, TextRendering, Transform, WritingMode,
};
use chunks::collect_text_chunks;
use position::{resolve_positions_list, resolve_rotate_list};

mod attributes;
mod axes;
mod chunks;
mod decoration;
mod font;
mod path;
mod position;
mod span;
mod variation;

pub(super) use font::convert_font;

/// A text character position.
///
/// _Character_ is a Unicode codepoint.
#[derive(Clone, Copy, Debug)]
struct CharacterPosition {
    /// An absolute X axis position.
    x: Option<f32>,
    /// An absolute Y axis position.
    y: Option<f32>,
    /// A relative X axis offset.
    dx: Option<f32>,
    /// A relative Y axis offset.
    dy: Option<f32>,
}

pub(super) fn convert(
    text_node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    let pos_list = resolve_positions_list(text_node, state);
    let rotate_list = resolve_rotate_list(text_node);
    let writing_mode = convert_writing_mode(text_node);

    let chunks = collect_text_chunks(text_node, &pos_list, state, cache);

    let rendering_mode: TextRendering = text_node
        .find_attribute(AId::TextRendering)
        .unwrap_or(state.opt.text_rendering);

    let id = text_element_id(text_node, state);

    let mut text = new_text(
        id,
        rendering_mode,
        &pos_list,
        rotate_list,
        writing_mode,
        chunks,
        parent.abs_transform,
    );

    if text::convert(&mut text, &state.opt.font_resolver, cache).is_none() {
        return;
    }

    parent.children.push(Node::Text(Box::new(text)));
}

fn text_element_id(node: SvgNode, state: &converter::State) -> String {
    /* WHY: マーカー由来のノードは元要素と ID が重複する。 */
    if state.parent_markers.is_empty() {
        node.element_id().to_string()
    } else {
        String::new()
    }
}

fn new_text(
    id: String,
    rendering_mode: TextRendering,
    positions: &[CharacterPosition],
    rotate: Vec<f32>,
    writing_mode: WritingMode,
    chunks: Vec<TextChunk>,
    abs_transform: Transform,
) -> Text {
    let dummy = Rect::from_xywh(0.0, 0.0, 0.0, 0.0).unwrap();
    Text {
        id,
        rendering_mode,
        dx: positions.iter().map(|v| v.dx.unwrap_or(0.0)).collect(),
        dy: positions.iter().map(|v| v.dy.unwrap_or(0.0)).collect(),
        rotate,
        writing_mode,
        chunks,
        abs_transform,
        /* WHY: 以降のフィールドは text_to_paths が実際の計測値で置き換える。 */
        bounding_box: dummy,
        abs_bounding_box: dummy,
        stroke_bounding_box: dummy,
        abs_stroke_bounding_box: dummy,
        flattened: Box::new(Group::empty()),
        layouted: vec![],
    }
}

fn count_chars(node: SvgNode) -> usize {
    node.descendants()
        .filter(|n| n.is_text())
        .fold(0, |w, n| w + n.text().chars().count())
}

/// Converts the writing mode.
///
/// [SVG 2] references [CSS Writing Modes Level 3] for the definition of the
/// 'writing-mode' property, there are only two writing modes:
/// horizontal left-to-right and vertical right-to-left.
///
/// That specification introduces new values for the property. The SVG 1.1
/// values are obsolete but must still be supported by converting the specified
/// values to computed values as follows:
///
/// - `lr`, `lr-tb`, `rl`, `rl-tb` => `horizontal-tb`
/// - `tb`, `tb-rl` => `vertical-rl`
///
/// The current `vertical-lr` behaves exactly the same as `vertical-rl`.
///
/// Also, looks like no one really supports the `rl` and `rl-tb`, except `Batik`.
/// And I'm not sure if its behaviour is correct.
///
/// So we will ignore it as well, mainly because I have no idea how exactly
/// it should affect the rendering.
///
/// [SVG 2]: https://www.w3.org/TR/SVG2/text.html#WritingModeProperty
/// [CSS Writing Modes Level 3]: https://www.w3.org/TR/css-writing-modes-3/#svg-writing-mode-css
fn convert_writing_mode(text_node: SvgNode) -> WritingMode {
    if let Some(n) = text_node
        .ancestors()
        .find(|n| n.has_attribute(AId::WritingMode))
    {
        match n.attribute(AId::WritingMode).unwrap_or("lr-tb") {
            "tb" | "tb-rl" | "vertical-rl" | "vertical-lr" => WritingMode::TopToBottom,
            _ => WritingMode::LeftToRight,
        }
    } else {
        WritingMode::LeftToRight
    }
}
