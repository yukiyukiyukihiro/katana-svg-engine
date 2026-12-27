/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod bounds;
mod context;
mod coordinates;
mod gradient;
mod path_paint;
mod pattern;
mod pattern_units;
mod reference;
mod stops;

use crate::svg_engine::usvg::parser::converter;
use crate::svg_engine::usvg::parser::converter::Cache;
use crate::svg_engine::usvg::parser::svgtree::{AId, EId, SvgNode};
#[cfg(test)]
use crate::svg_engine::usvg::{
    BaseGradient, NonEmptyString, RadialGradient, SpreadMethod, Stop, StopOffset,
};
use crate::svg_engine::usvg::{Color, Group, Opacity, Paint, Rect, Transform, Units};
use bounds::BoundingBoxPaint;
use context::process_context_paint;
use coordinates::node_to_user_coordinates;
use gradient::{convert_linear, convert_radial};
use pattern::convert_pattern;
use reference::resolve_attr;
#[cfg(test)]
use strict_num::PositiveF32;
use svgtypes::Length;

pub(crate) enum ServerOrColor {
    Server(Paint),
    Color { color: Color, opacity: Opacity },
}

pub(super) enum PaintServerKind {
    LinearGradient,
    RadialGradient,
    Pattern,
}

impl PaintServerKind {
    pub(super) fn from_element(tag: EId) -> Option<Self> {
        match tag {
            EId::LinearGradient => Some(Self::LinearGradient),
            EId::RadialGradient => Some(Self::RadialGradient),
            EId::Pattern => Some(Self::Pattern),
            _ => None,
        }
    }
}

pub(super) fn convert(
    node: SvgNode,
    kind: PaintServerKind,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<ServerOrColor> {
    /* WHY: 同じ識別子の塗りは再構築せず共有する。 */
    if let Some(paint) = cache.paint.get(node.element_id()) {
        return Some(ServerOrColor::Server(paint.clone()));
    }

    let paint = match kind {
        PaintServerKind::LinearGradient => convert_linear(node, state),
        PaintServerKind::RadialGradient => convert_radial(node, state),
        PaintServerKind::Pattern => convert_pattern(node, state, cache),
    };

    if let Some(ServerOrColor::Server(paint)) = &paint {
        cache
            .paint
            .insert(node.element_id().to_string(), paint.clone());
    }

    paint
}

pub(super) fn convert_units(node: SvgNode, name: AId, def: Units) -> Units {
    let node = resolve_attr(node, name);
    node.attribute(name).unwrap_or(def)
}

#[inline(never)]
pub(super) fn resolve_number(
    node: SvgNode,
    name: AId,
    units: Units,
    state: &converter::State,
    def: Length,
) -> f32 {
    resolve_attr(node, name).convert_length(name, units, state, def)
}

/* WHY: use の文脈に依存する塗りと線を確定してから、境界座標を利用者座標に換算する。 */
pub(super) fn update_paint_servers(
    group: &mut Group,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    text_bbox: Option<Rect>,
    cache: &mut Cache,
) {
    for child in &mut group.children {
        /* WHY: 参照先で使われる変換と境界矩形は use の文脈を引き継ぐ。 */
        let (context_transform, context_bbox) = if group.is_context_element {
            (group.abs_transform, Some(group.bounding_box))
        } else {
            (context_transform, context_bbox)
        };

        node_to_user_coordinates(child, context_transform, context_bbox, text_bbox, cache);
    }
}

pub(super) fn process_paint(
    paint: &mut Paint,
    has_context: bool,
    context_transform: Transform,
    context_bbox: Option<Rect>,
    path_transform: Transform,
    bbox: Rect,
    cache: &mut Cache,
) -> bool {
    if let Some(box_paint) = BoundingBoxPaint::from_paint(paint) {
        let bbox = if has_context {
            let Some(bbox) = context_bbox else {
                return false;
            };
            bbox
        } else {
            bbox
        };

        if box_paint.to_user_coordinates(bbox, cache).is_none() {
            return false;
        }
    }

    if has_context {
        process_context_paint(paint, context_transform, path_transform, cache);
    }

    true
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!("../../../../src/svg_engine_paint_server_model_tests.rs");

impl Paint {
    #[inline]
    pub(crate) fn units(&self) -> Units {
        match self {
            Self::Color(_) => Units::UserSpaceOnUse,
            Self::LinearGradient(lg) => lg.units,
            Self::RadialGradient(rg) => rg.units,
            Self::Pattern(patt) => patt.units,
        }
    }
}
