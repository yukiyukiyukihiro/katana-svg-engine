/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, EId, SvgNode};
use super::super::{converter, style, units};
use crate::svg_engine::usvg::{BaselineShift, TextDecoration, TextDecorationStyle, Units};
use svgtypes::{Length, LengthUnit};

/// Resolves node's `text-decoration` property.
pub(super) fn resolve_decoration(
    tspan: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> TextDecoration {
    /* WHY: 装飾の有無は text より外の祖先も含めて判定し、塗りと線の探索は text 要素で止める。 */

    TextDecoration {
        underline: decoration_style(tspan, "underline", state, cache),
        overline: decoration_style(tspan, "overline", state, cache),
        line_through: decoration_style(tspan, "line-through", state, cache),
    }
}

fn find_decoration(node: SvgNode, value: &str) -> bool {
    if let Some(str_value) = node.attribute::<&str>(AId::TextDecoration) {
        str_value.split(' ').any(|v| v == value)
    } else {
        false
    }
}

fn decoration_style(
    tspan: SvgNode,
    text_decoration: &str,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<TextDecorationStyle> {
    if !tspan
        .ancestors()
        .any(|n| find_decoration(n, text_decoration))
    {
        return None;
    }
    let mut fill_node = None;
    let mut stroke_node = None;
    for node in tspan.ancestors() {
        if find_decoration(node, text_decoration) || node.tag_name() == Some(EId::Text) {
            fill_node = fill_node.map_or(Some(node), Some);
            stroke_node = stroke_node.map_or(Some(node), Some);
            break;
        }
    }
    Some(TextDecorationStyle {
        fill: fill_node.and_then(|node| style::resolve_fill(node, true, state, cache)),
        stroke: stroke_node.and_then(|node| style::resolve_stroke(node, true, state, cache)),
    })
}

pub(super) fn convert_baseline_shift(
    node: SvgNode,
    state: &converter::State,
) -> Vec<BaselineShift> {
    let mut shift = Vec::new();
    let nodes: Vec<_> = node
        .ancestors()
        .take_while(|n| n.tag_name() != Some(EId::Text))
        .collect();
    for n in nodes {
        if let Some(value) = resolve_baseline_shift(n, state) {
            shift.push(value);
        }
    }

    if shift
        .iter()
        .all(|base| matches!(base, BaselineShift::Baseline))
    {
        shift.clear();
    }

    shift
}

fn resolve_baseline_shift(node: SvgNode, state: &converter::State) -> Option<BaselineShift> {
    if let Some(len) = node.try_attribute::<Length>(AId::BaselineShift) {
        let value = if len.unit == LengthUnit::Percent {
            units::resolve_font_size(node, state) * (len.number as f32 / 100.0)
        } else {
            units::convert_length(
                len,
                node,
                AId::BaselineShift,
                Units::ObjectBoundingBox,
                state,
            )
        };
        Some(BaselineShift::Number(value))
    } else {
        node.attribute(AId::BaselineShift).map(|s| match s {
            "sub" => BaselineShift::Subscript,
            "super" => BaselineShift::Superscript,
            _ => BaselineShift::Baseline,
        })
    }
}
