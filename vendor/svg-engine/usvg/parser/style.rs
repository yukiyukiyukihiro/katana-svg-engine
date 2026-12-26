/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod dash_pattern;
mod paint;

use crate::svg_engine::usvg::parser::converter;
use crate::svg_engine::usvg::parser::svgtree::{AId, FromValue, SvgNode};
use crate::svg_engine::usvg::tree::ContextElement;
use crate::svg_engine::usvg::{
    Color, Fill, FillRule, LineCap, LineJoin, Opacity, Paint, Stroke, StrokeMiterlimit,
};
use dash_pattern::conv_dasharray;
use paint::inherited_paint;

const DEFAULT_MITER_LIMIT: f32 = 4.0;

impl<'a, 'input: 'a> FromValue<'a, 'input> for LineCap {
    fn parse(_: SvgNode, _: AId, value: &str) -> Option<Self> {
        match value {
            "butt" => Some(LineCap::Butt),
            "round" => Some(LineCap::Round),
            "square" => Some(LineCap::Square),
            _ => None,
        }
    }
}

impl<'a, 'input: 'a> FromValue<'a, 'input> for LineJoin {
    fn parse(_: SvgNode, _: AId, value: &str) -> Option<Self> {
        match value {
            "miter" => Some(LineJoin::Miter),
            "miter-clip" => Some(LineJoin::MiterClip),
            "round" => Some(LineJoin::Round),
            "bevel" => Some(LineJoin::Bevel),
            _ => None,
        }
    }
}

impl<'a, 'input: 'a> FromValue<'a, 'input> for FillRule {
    fn parse(_: SvgNode, _: AId, value: &str) -> Option<Self> {
        match value {
            "nonzero" => Some(FillRule::NonZero),
            "evenodd" => Some(FillRule::EvenOdd),
            _ => None,
        }
    }
}

pub(super) fn resolve_fill(
    node: SvgNode,
    has_bbox: bool,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<Fill> {
    if state.parent_clip_path.is_some() {
        return Some(clip_fill(node));
    }

    let mut sub_opacity = Opacity::ONE;
    let (paint, context_element) =
        inherited_paint(node, AId::Fill, has_bbox, state, &mut sub_opacity, cache)?;

    let fill_opacity = node
        .find_attribute::<Opacity>(AId::FillOpacity)
        .unwrap_or(Opacity::ONE);

    Some(Fill {
        paint,
        opacity: sub_opacity * fill_opacity,
        rule: node.find_attribute(AId::FillRule).unwrap_or_default(),
        context_element,
    })
}

fn clip_fill(node: SvgNode) -> Fill {
    /* WHY: クリップパスの子要素ではクリップ規則に従い塗りを固定する。 */
    Fill {
        paint: Paint::Color(Color::black()),
        opacity: Opacity::ONE,
        rule: node.find_attribute(AId::ClipRule).unwrap_or_default(),
        context_element: None,
    }
}

pub(super) fn resolve_stroke(
    node: SvgNode,
    has_bbox: bool,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<Stroke> {
    if state.parent_clip_path.is_some() {
        /* WHY: クリップパスでは子要素の線を描かない。 */
        return None;
    }

    let mut sub_opacity = Opacity::ONE;
    let (paint, context_element) =
        inherited_paint(node, AId::Stroke, has_bbox, state, &mut sub_opacity, cache)?;
    make_stroke(node, state, paint, context_element, sub_opacity)
}

fn make_stroke(
    node: SvgNode,
    state: &converter::State,
    paint: Paint,
    context_element: Option<ContextElement>,
    sub_opacity: Opacity,
) -> Option<Stroke> {
    let width = node.resolve_valid_length(AId::StrokeWidth, state, 1.0)?;

    /* WHY: マイターの制限値は最小値を下回れない。 */
    let miterlimit = resolve_miterlimit(node);

    let stroke_opacity = node
        .find_attribute::<Opacity>(AId::StrokeOpacity)
        .unwrap_or(Opacity::ONE);

    let stroke = Stroke {
        paint,
        dasharray: conv_dasharray(node, state),
        dashoffset: node.resolve_length(AId::StrokeDashoffset, state, 0.0),
        miterlimit,
        opacity: sub_opacity * stroke_opacity,
        width,
        linecap: node.find_attribute(AId::StrokeLinecap).unwrap_or_default(),
        linejoin: node.find_attribute(AId::StrokeLinejoin).unwrap_or_default(),
        context_element,
    };

    Some(stroke)
}

fn resolve_miterlimit(node: SvgNode) -> StrokeMiterlimit {
    let miterlimit = node
        .find_attribute(AId::StrokeMiterlimit)
        .unwrap_or(DEFAULT_MITER_LIMIT);
    let miterlimit = if miterlimit < 1.0 { 1.0 } else { miterlimit };
    StrokeMiterlimit::new(miterlimit)
}
