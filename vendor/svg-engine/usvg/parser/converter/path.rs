/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    AId, Arc, Cache, ContextElement, Fill, Group, Paint, PaintOrder, Path, ShapeRendering, State,
    Stroke, SvgNode, Transform, Visibility, append_ordered_path, marker, process_paint,
    svg_paint_order_to_usvg,
};

struct PreparedPath {
    fill: Option<Fill>,
    stroke: Option<Stroke>,
    visibility: Visibility,
    visible: bool,
    rendering_mode: ShapeRendering,
    raw_paint_order: svgtypes::PaintOrder,
    paint_order: PaintOrder,
    transform: Transform,
}

pub(super) fn convert_path(
    node: SvgNode,
    tiny_skia_path: Arc<tiny_skia_path::Path>,
    state: &State,
    cache: &mut Cache,
    parent: &mut Group,
) {
    /* WHY: tiny-skiaのPathBuilderは要素が一つ以下のPathを生成しない。 */
    debug_assert!(tiny_skia_path.len() >= 2);
    let prepared = prepare_path(node, &tiny_skia_path, state, cache, parent);
    let marker = path_markers(node, &tiny_skia_path, state, cache, parent, &prepared);
    let raw_paint_order = prepared.raw_paint_order;
    let path = match make_path(node, tiny_skia_path, state, prepared) {
        Some(v) => v,
        None => return,
    };
    append_ordered_path(path, raw_paint_order, marker, parent);
}

fn prepare_path(
    node: SvgNode,
    path: &tiny_skia_path::Path,
    state: &State,
    cache: &mut Cache,
    parent: &Group,
) -> PreparedPath {
    let has_bbox = path.bounds().width() > 0.0 && path.bounds().height() > 0.0;
    let mut fill = super::super::style::resolve_fill(node, has_bbox, state, cache);
    let mut stroke = super::super::style::resolve_stroke(node, has_bbox, state, cache);
    let visibility: Visibility = node.find_attribute(AId::Visibility).unwrap_or_default();
    let mut visible = visibility == Visibility::Visible;
    let rendering_mode: ShapeRendering = node
        .find_attribute(AId::ShapeRendering)
        .unwrap_or(state.opt.shape_rendering);
    let raw_paint_order: svgtypes::PaintOrder =
        node.find_attribute(AId::PaintOrder).unwrap_or_default();
    let paint_order = svg_paint_order_to_usvg(raw_paint_order);
    let transform = parent.abs_transform;
    if fill.is_none() && stroke.is_none() {
        visible = false;
    }
    resolve_paint_contexts(&mut fill, &mut stroke, transform, path, cache);
    PreparedPath {
        fill,
        stroke,
        visibility,
        visible,
        rendering_mode,
        raw_paint_order,
        paint_order,
        transform,
    }
}

fn resolve_paint_contexts(
    fill: &mut Option<Fill>,
    stroke: &mut Option<Stroke>,
    transform: Transform,
    path: &tiny_skia_path::Path,
    cache: &mut Cache,
) {
    if let Some(fill) = fill.as_mut() {
        process_path_context(
            &mut fill.paint,
            &mut fill.context_element,
            transform,
            path,
            cache,
        );
    }
    if let Some(stroke) = stroke.as_mut() {
        process_path_context(
            &mut stroke.paint,
            &mut stroke.context_element,
            transform,
            path,
            cache,
        );
    }
}

fn process_path_context(
    paint: &mut Paint,
    context: &mut Option<ContextElement>,
    transform: Transform,
    path: &tiny_skia_path::Path,
    cache: &mut Cache,
) {
    if let Some(ContextElement::PathNode(context_transform, context_bbox)) = *context {
        process_paint(
            paint,
            true,
            context_transform,
            context_bbox.map(|r| r.to_rect()),
            transform,
            path.bounds(),
            cache,
        );
        *context = None;
    }
}

fn path_markers(
    node: SvgNode,
    path: &tiny_skia_path::Path,
    state: &State,
    cache: &mut Cache,
    parent: &Group,
    prepared: &PreparedPath,
) -> Option<Group> {
    if !marker::is_valid(node) || prepared.visibility != Visibility::Visible {
        return None;
    }
    let mut marker_group = Group {
        abs_transform: parent.abs_transform,
        ..Group::empty()
    };
    let mut marker_state = state.clone();
    let bbox = path
        .compute_tight_bounds()
        .and_then(|r| r.to_non_zero_rect());
    let fill = prepared.fill.clone().map(|mut f| {
        f.context_element = Some(ContextElement::PathNode(prepared.transform, bbox));
        f
    });
    let stroke = prepared.stroke.clone().map(|mut s| {
        s.context_element = Some(ContextElement::PathNode(prepared.transform, bbox));
        s
    });
    marker_state.context_element = Some((fill, stroke));
    marker::convert(node, path, &marker_state, cache, &mut marker_group);
    marker_group.calculate_bounding_boxes();
    Some(marker_group)
}

fn make_path(
    node: SvgNode,
    tiny_skia_path: Arc<tiny_skia_path::Path>,
    state: &State,
    prepared: PreparedPath,
) -> Option<Path> {
    let id = if state.parent_markers.is_empty() {
        node.element_id().to_string()
    } else {
        String::new()
    };
    Path::new(
        id,
        prepared.visible,
        prepared.fill,
        prepared.stroke,
        prepared.paint_order,
        prepared.rendering_mode,
        tiny_skia_path,
        prepared.transform,
    )
}
