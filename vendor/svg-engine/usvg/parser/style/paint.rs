/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::parser::converter::SvgColorExt;
use crate::svg_engine::usvg::parser::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::parser::{converter, paint_server};
use crate::svg_engine::usvg::tree::ContextElement;
use crate::svg_engine::usvg::{Color, Opacity, Paint, Units};

pub(super) fn inherited_paint(
    node: SvgNode,
    aid: AId,
    has_bbox: bool,
    state: &converter::State,
    opacity: &mut Opacity,
    cache: &mut converter::Cache,
) -> Option<(Paint, Option<ContextElement>)> {
    if let Some(n) = node.ancestors().find(|n| n.has_attribute(aid)) {
        let value: &str = n.attribute(aid)?;
        convert_paint(node, value, aid, has_bbox, state, opacity, cache)
    } else if aid == AId::Fill {
        Some((Paint::Color(Color::black()), None))
    } else {
        None
    }
}

fn convert_paint(
    node: SvgNode,
    value: &str,
    aid: AId,
    has_bbox: bool,
    state: &converter::State,
    opacity: &mut Opacity,
    cache: &mut converter::Cache,
) -> Option<(Paint, Option<ContextElement>)> {
    let paint = parse_svg_paint(value, aid)?;
    match paint {
        /* WHY: 継承は属性ツリーで解決済み。 */
        svgtypes::Paint::None | svgtypes::Paint::Inherit => None,
        svgtypes::Paint::ContextFill => context_fill(state),
        svgtypes::Paint::ContextStroke => context_stroke(state),
        svgtypes::Paint::CurrentColor => Some(color_paint(current_color(node), opacity)),
        svgtypes::Paint::Color(svg_color) => Some(color_paint(svg_color, opacity)),
        svgtypes::Paint::FuncIRI(func_iri, fallback) => convert_paint_link(
            node,
            (func_iri, fallback),
            aid,
            has_bbox,
            state,
            opacity,
            cache,
        ),
    }
}

fn context_fill(state: &converter::State) -> Option<(Paint, Option<ContextElement>)> {
    state
        .context_element
        .clone()
        .and_then(|(f, _)| f)
        .map(|f| (f.paint, f.context_element))
}

fn context_stroke(state: &converter::State) -> Option<(Paint, Option<ContextElement>)> {
    state
        .context_element
        .clone()
        .and_then(|(_, s)| s)
        .map(|s| (s.paint, s.context_element))
}

fn current_color(node: SvgNode) -> svgtypes::Color {
    node.find_attribute(AId::Color)
        .unwrap_or_else(svgtypes::Color::black)
}

fn parse_svg_paint(value: &str, aid: AId) -> Option<svgtypes::Paint<'_>> {
    let paint = match svgtypes::Paint::from_str(value) {
        Ok(v) => v,
        Err(_) => {
            if aid == AId::Fill {
                log::warn!(
                    "Failed to parse fill value: '{}'. Fallback to black.",
                    value
                );
                svgtypes::Paint::Color(svgtypes::Color::black())
            } else {
                log::warn!(
                    "Failed to parse stroke value: '{}'. Fallback to no stroke.",
                    value
                );
                return None;
            }
        }
    };

    Some(paint)
}

fn color_paint(color: svgtypes::Color, opacity: &mut Opacity) -> (Paint, Option<ContextElement>) {
    let (color, alpha) = color.split_alpha();
    *opacity = alpha;
    (Paint::Color(color), None)
}

fn convert_paint_link(
    node: SvgNode,
    link: (&str, Option<svgtypes::PaintFallback>),
    aid: AId,
    has_bbox: bool,
    state: &converter::State,
    opacity: &mut Opacity,
    cache: &mut converter::Cache,
) -> Option<(Paint, Option<ContextElement>)> {
    let (func_iri, fallback) = link;
    if let Some(link) = node.document().element_by_id(func_iri) {
        let tag_name = link.tag_name().unwrap();
        if let Some(kind) = paint_server::PaintServerKind::from_element(tag_name) {
            let resolved = paint_server::convert(link, kind, state, cache);
            paint_server_result(node, fallback, has_bbox, opacity, resolved)
        } else {
            log::warn!("'{}' cannot be used to {} a shape.", tag_name, aid);
            None
        }
    } else {
        from_fallback(node, fallback, opacity).map(|p| (p, None))
    }
}

fn paint_server_result(
    node: SvgNode,
    fallback: Option<svgtypes::PaintFallback>,
    has_bbox: bool,
    opacity: &mut Opacity,
    resolved: Option<paint_server::ServerOrColor>,
) -> Option<(Paint, Option<ContextElement>)> {
    match resolved {
        Some(paint_server::ServerOrColor::Server(paint)) => {
            /* WHY: 境界矩形が存在しない形状では、それを基準にする塗りを使えない。 */

            if !has_bbox && paint.units() == Units::ObjectBoundingBox {
                from_fallback(node, fallback, opacity).map(|p| (p, None))
            } else {
                Some((paint, None))
            }
        }
        Some(paint_server::ServerOrColor::Color { color, opacity: so }) => {
            *opacity = so;
            Some((Paint::Color(color), None))
        }
        None => from_fallback(node, fallback, opacity).map(|p| (p, None)),
    }
}

fn from_fallback(
    node: SvgNode,
    fallback: Option<svgtypes::PaintFallback>,
    opacity: &mut Opacity,
) -> Option<Paint> {
    match fallback? {
        svgtypes::PaintFallback::None => None,
        svgtypes::PaintFallback::CurrentColor => {
            let svg_color: svgtypes::Color = node
                .find_attribute(AId::Color)
                .unwrap_or_else(svgtypes::Color::black);
            let (color, alpha) = svg_color.split_alpha();
            *opacity = alpha;
            Some(Paint::Color(color))
        }
        svgtypes::PaintFallback::Color(svg_color) => {
            let (color, alpha) = svg_color.split_alpha();
            *opacity = alpha;
            Some(Paint::Color(color))
        }
    }
}
