/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use svgtypes::Length;

use super::converter;
use super::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::Units;

mod length;
use length::resolve_length;

#[inline(never)]
pub(super) fn convert_length(
    length: Length,
    node: SvgNode,
    aid: AId,
    object_units: Units,
    state: &converter::State,
) -> f32 {
    resolve_length(
        length,
        state.opt.dpi,
        || resolve_font_size(node, state),
        || resolve_css_ex(node, state),
        || convert_percentage_length(length, aid, object_units, state),
    )
}

fn convert_percentage_length(
    length: Length,
    aid: AId,
    object_units: Units,
    state: &converter::State,
) -> f32 {
    if object_units == Units::ObjectBoundingBox {
        return length.number as f32 / 100.0;
    }
    convert_viewbox_percentage(length, aid, state)
}

fn convert_viewbox_percentage(length: Length, aid: AId, state: &converter::State) -> f32 {
    let view_box = state.view_box;
    match aid {
        AId::Cx
        | AId::Dx
        | AId::Fx
        | AId::MarkerWidth
        | AId::RefX
        | AId::Rx
        | AId::Width
        | AId::X
        | AId::X1
        | AId::X2 => convert_percent(length, view_box.width()),
        AId::Cy
        | AId::Dy
        | AId::Fy
        | AId::Height
        | AId::MarkerHeight
        | AId::RefY
        | AId::Ry
        | AId::Y
        | AId::Y1
        | AId::Y2 => convert_percent(length, view_box.height()),
        _ => convert_diagonal_percentage(length, state),
    }
}

fn convert_diagonal_percentage(length: Length, state: &converter::State) -> f32 {
    let view_box = state.view_box;
    let mut vb_len = view_box.width().powi(2) + view_box.height().powi(2);
    vb_len = (vb_len / 2.0).sqrt();
    convert_percent(length, vb_len)
}

pub(super) fn convert_user_length(
    length: Length,
    node: SvgNode,
    aid: AId,
    state: &converter::State,
) -> f32 {
    convert_length(length, node, aid, Units::UserSpaceOnUse, state)
}

#[inline(never)]
pub(super) fn convert_list(node: SvgNode, aid: AId, state: &converter::State) -> Option<Vec<f32>> {
    if let Some(text) = node.attribute::<&str>(aid) {
        let mut num_list = Vec::new();
        for length in svgtypes::LengthListParser::from(text).flatten() {
            num_list.push(convert_user_length(length, node, aid, state));
        }

        Some(num_list)
    } else {
        None
    }
}

fn convert_percent(length: Length, base: f32) -> f32 {
    base * (length.number as f32) / 100.0
}

#[inline(never)]
pub(super) fn resolve_font_size(node: SvgNode, state: &converter::State) -> f32 {
    let nodes: Vec<_> = node.ancestors().collect();
    let mut font_size = state.opt.font_size;
    for n in nodes.iter().rev().skip(1) {
        /* WHY: 文書ルート自身にはフォント属性がない。 */
        if let Some(length) = n.try_attribute::<Length>(AId::FontSize) {
            font_size = convert_font_size_length(length, *n, state, font_size);
        } else if let Some(name) = n.attribute(AId::FontSize) {
            font_size = convert_named_font_size(name, font_size);
        }
    }

    font_size
}

fn convert_font_size_length(
    length: Length,
    node: SvgNode,
    state: &converter::State,
    font_size: f32,
) -> f32 {
    const PERCENT_SCALE: f32 = 0.01;
    resolve_length(
        length,
        state.opt.dpi,
        || font_size,
        || resolve_parent_css_ex(node, state, font_size),
        || length.number as f32 * font_size * PERCENT_SCALE,
    )
}

fn resolve_css_ex(node: SvgNode, state: &converter::State) -> f32 {
    let font_size = resolve_font_size(node, state);
    resolve_css_ex_at_size(node, state, font_size)
}

fn resolve_parent_css_ex(node: SvgNode, state: &converter::State, font_size: f32) -> f32 {
    node.parent()
        .map(|parent| resolve_css_ex_at_size(parent, state, font_size))
        .unwrap_or(font_size / 2.0)
}

fn resolve_css_ex_at_size(node: SvgNode, state: &converter::State, font_size: f32) -> f32 {
    let font = super::text::convert_font(node, state);
    let mut fontdb = state.fontdb.borrow_mut();
    crate::svg_engine::usvg::text::layout::ResolvedFont::css_font_x_height(
        &font,
        &state.opt.font_resolver,
        &mut fontdb,
    )
    .map(|ratio| ratio * font_size)
    .unwrap_or(font_size / 2.0)
}

fn convert_named_font_size(name: &str, parent_font_size: f32) -> f32 {
    const OUTERMOST_SIZE_STEP: i32 = 3;
    const ADJACENT_SIZE_RATIO: f32 = 1.2;
    let factor = match name {
        "xx-small" => -OUTERMOST_SIZE_STEP,
        "x-small" => -2,
        "small" => -1,
        "medium" => 0,
        "large" => 1,
        "x-large" => 2,
        "xx-large" => OUTERMOST_SIZE_STEP,
        "smaller" => -1,
        "larger" => 1,
        _ => {
            log::warn!("Invalid 'font-size' value: '{}'.", name);
            0
        }
    };

    /* WHY: 画面上の隣接するfont-size名はCSSの提案係数1.2で段階化する。 */
    parent_font_size * ADJACENT_SIZE_RATIO.powi(factor)
}
