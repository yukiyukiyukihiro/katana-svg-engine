/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::converter;
use super::super::svgtree::{AId, EId, SvgNode};
use super::input::gen_result;
use super::primitive::convert_filter_child;
use super::region::resolve_primitive_region;
use crate::svg_engine::usvg::filter::Primitive;
use crate::svg_engine::usvg::{NonZeroRect, Size, Units};
use std::collections::HashSet;

pub(super) struct FilterResults {
    pub(super) names: HashSet<String>,
    pub(super) idx: usize,
}

pub(super) fn collect_children(
    filter: &SvgNode,
    units: Units,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    filter_region: NonZeroRect,
    cache: &mut converter::Cache,
) -> Vec<Primitive> {
    let mut primitives = Vec::new();

    let mut results = FilterResults {
        names: HashSet::new(),
        idx: 1,
    };

    let Some(scale) = primitive_scale(units, object_bbox) else {
        return Vec::new();
    };
    let mut context = FilterChildContext {
        units,
        state,
        object_bbox,
        filter_region,
        scale,
        cache,
    };

    for child in filter.children() {
        if !append_filter_child(child, &mut context, &mut primitives, &mut results) {
            break;
        }
    }

    /* WHY: 結果が後から参照されることがあるため、未使用の判定はここでは行わない。 */

    primitives
}

pub(super) struct FilterChildContext<'borrow, 'state> {
    pub(super) units: Units,
    pub(super) state: &'borrow converter::State<'state>,
    pub(super) object_bbox: Option<NonZeroRect>,
    pub(super) filter_region: NonZeroRect,
    pub(super) scale: Size,
    pub(super) cache: &'borrow mut converter::Cache,
}

fn primitive_scale(units: Units, object_bbox: Option<NonZeroRect>) -> Option<Size> {
    if units == Units::ObjectBoundingBox {
        /* WHY: 境界の欠落は呼び出し側で確認済み。 */
        object_bbox.map(|bbox| bbox.size())
    } else {
        Some(Size::from_wh(1.0, 1.0).unwrap())
    }
}

pub(super) fn append_filter_child(
    child: SvgNode,
    context: &mut FilterChildContext,
    primitives: &mut Vec<Primitive>,
    results: &mut FilterResults,
) -> bool {
    let tag_name = match child.tag_name() {
        Some(v) => v,
        None => return true,
    };
    let filter_subregion = match child_region(child, tag_name, context) {
        Some(v) => v,
        None => return false,
    };
    let Some(kind) = convert_filter_child(child, tag_name, filter_subregion, context, primitives)
    else {
        return true;
    };
    let color_interpolation = child
        .find_attribute(AId::ColorInterpolationFilters)
        .unwrap_or_default();
    primitives.push(Primitive {
        rect: filter_subregion,
        color_interpolation,
        result: gen_result(child, results),
        kind,
    });
    true
}

fn child_region(
    child: SvgNode,
    tag_name: EId,
    context: &FilterChildContext,
) -> Option<NonZeroRect> {
    resolve_primitive_region(
        child,
        tag_name,
        context.units,
        context.state,
        context.object_bbox,
        context.filter_region,
    )
}
