/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::OptionLog;
use super::super::converter;
use super::super::paint_server::{convert_units, resolve_number};
use super::super::svgtree::{AId, EId, SvgNode};
use super::children::collect_children;
use crate::svg_engine::usvg::filter::{Filter, Primitive};
use crate::svg_engine::usvg::{NonEmptyString, NonZeroRect, Units};
use std::sync::Arc;
use svgtypes::Length;
use svgtypes::LengthUnit as Unit;

const DEFAULT_REGION_POSITION_PERCENT: f64 = -10.0;
const DEFAULT_REGION_SIZE_PERCENT: f64 = 120.0;

pub(super) fn append_filter_url(
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    cache: &mut converter::Cache,
    filters: &mut Vec<Arc<Filter>>,
    url: &str,
) -> bool {
    let Some(link) = node.document().element_by_id(url) else {
        return false;
    };
    match convert_url(link, state, object_bbox, cache) {
        Ok(filter) => {
            filters.push(filter);
            true
        }
        Err(()) => false,
    }
}

fn convert_url(
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    cache: &mut converter::Cache,
) -> Result<Arc<Filter>, ()> {
    let units = convert_units(node, AId::FilterUnits, Units::ObjectBoundingBox);
    let primitive_units = convert_units(node, AId::PrimitiveUnits, Units::UserSpaceOnUse);

    let cacheable = units == Units::UserSpaceOnUse && primitive_units == Units::UserSpaceOnUse;
    if let Some(filter) = cached_filter(node, cacheable, cache) {
        return Ok(filter);
    }

    let rect = resolve_filter_region(node, units, state, object_bbox)?;
    let node_with_primitives = match find_filter_with_primitives(node) {
        Some(v) => v,
        None => return Err(()),
    };
    let primitives = collect_children(
        &node_with_primitives,
        primitive_units,
        state,
        object_bbox,
        rect,
        cache,
    );
    if primitives.is_empty() {
        return Err(());
    }
    cache_converted_filter(node, rect, primitives, cacheable, cache)
}

fn cached_filter(node: SvgNode, cacheable: bool, cache: &converter::Cache) -> Option<Arc<Filter>> {
    /* WHY: objectBoundingBox のフィルターは対象要素の境界に依存する。 */
    if cacheable {
        cache.filters.get(node.element_id()).cloned()
    } else {
        None
    }
}

fn resolve_filter_region(
    node: SvgNode,
    units: Units,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
) -> Result<NonZeroRect, ()> {
    let rect = NonZeroRect::from_xywh(
        filter_percent(node, AId::X, units, state, DEFAULT_REGION_POSITION_PERCENT),
        filter_percent(node, AId::Y, units, state, DEFAULT_REGION_POSITION_PERCENT),
        filter_percent(node, AId::Width, units, state, DEFAULT_REGION_SIZE_PERCENT),
        filter_percent(node, AId::Height, units, state, DEFAULT_REGION_SIZE_PERCENT),
    );
    let mut rect = rect
        .log_none(|| {
            log::warn!(
                "Filter '{}' has an invalid region. Skipped.",
                node.element_id()
            );
        })
        .ok_or(())?;

    if units == Units::ObjectBoundingBox {
        if let Some(object_bbox) = object_bbox {
            rect = rect.bbox_transform(object_bbox);
        } else {
            log::warn!("Filters on zero-sized shapes are not allowed.");
            return Err(());
        }
    }

    Ok(rect)
}

fn filter_percent(
    node: SvgNode,
    name: AId,
    units: Units,
    state: &converter::State,
    default: f64,
) -> f32 {
    resolve_number(
        node,
        name,
        units,
        state,
        Length::new(default, Unit::Percent),
    )
}

fn cache_converted_filter(
    node: SvgNode,
    rect: NonZeroRect,
    primitives: Vec<Primitive>,
    cacheable: bool,
    cache: &mut converter::Cache,
) -> Result<Arc<Filter>, ()> {
    let mut id = NonEmptyString::new(node.element_id().to_string()).ok_or(())?;
    /* WHY: objectBoundingBox の再変換時は ID の重複を避ける。 */
    if !cacheable && cache.filters.contains_key(id.get()) {
        id = cache.gen_filter_id();
    }
    let id_copy = id.get().to_string();

    let filter = Arc::new(Filter {
        id,
        rect,
        primitives,
    });

    cache.filters.insert(id_copy, filter.clone());

    Ok(filter)
}

fn find_filter_with_primitives<'a>(node: SvgNode<'a, 'a>) -> Option<SvgNode<'a, 'a>> {
    for link in node.href_iter() {
        if link.tag_name() != Some(EId::Filter) {
            log::warn!(
                "Filter '{}' cannot reference '{}' via 'xlink:href'.",
                node.element_id(),
                link.tag_name().unwrap()
            );
            return None;
        }

        if link.has_children() {
            return Some(link);
        }
    }

    None
}
