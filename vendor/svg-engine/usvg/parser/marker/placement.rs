/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::endpoints::{calc_vertex_angle, first_vertex_angle};
use super::segments::{draw_end_marker, draw_middle_markers, marker_segments};
use super::{
    ANGLE_TOLERANCE_ULPS, MarkerKind, MarkerOrientation, MarkerPlacement, MarkerVertex, Segment,
};
use crate::svg_engine::usvg::parser::converter;
use crate::svg_engine::usvg::parser::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::{
    ApproxZeroUlps, ClipPath, Fill, Group, Node, NonZeroRect, Path, ShapeRendering, Transform,
    ViewBox,
};
use std::sync::Arc;
use strict_num::NonZeroPositiveF32;
use svgtypes::Length;
use tiny_skia_path::Point;

const HALF_TURN: f32 = 180.0;
const FULL_TURN: f32 = 360.0;
const DEFAULT_MARKER_SIZE: f64 = 3.0;

pub(super) fn resolve(
    shape_node: SvgNode,
    path: &tiny_skia_path::Path,
    marker_node: SvgNode,
    marker_kind: MarkerKind,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) -> Option<()> {
    let stroke_scale = stroke_scale(shape_node, marker_node, state)?.get();
    let rect = convert_rect(marker_node, state)?;
    let view_box_ts = marker_view_box_transform(marker_node, rect);
    let clip_path = marker_clip(marker_node, rect, view_box_ts, cache)?;
    let segments = marker_segments(path);
    let placement = MarkerPlacement {
        rect,
        view_box_ts,
        stroke_scale,
        clip_path,
    };
    let mut draw_marker = |point, vertex| {
        draw_one_marker(
            marker_node,
            state,
            cache,
            parent,
            &placement,
            &segments,
            (point, vertex),
        );
    };
    match marker_kind {
        /* WHY: Path は先頭に MoveTo を持つため、最初の点をそのまま使える。 */
        MarkerKind::Start => draw_marker(path.points()[0], MarkerVertex::Start),
        MarkerKind::Middle => draw_middle_markers(&segments, &mut draw_marker),
        MarkerKind::End => draw_end_marker(&segments, &mut draw_marker),
    }
    Some(())
}

fn marker_view_box_transform(node: SvgNode, rect: NonZeroRect) -> Transform {
    node.parse_viewbox()
        .map(|vb| {
            ViewBox {
                rect: vb,
                aspect: node.attribute(AId::PreserveAspectRatio).unwrap_or_default(),
            }
            .to_transform(rect.size())
        })
        .unwrap_or_default()
}

fn marker_clip(
    node: SvgNode,
    rect: NonZeroRect,
    view_box_ts: Transform,
    cache: &mut converter::Cache,
) -> Option<Option<Arc<ClipPath>>> {
    let overflow = node.attribute(AId::Overflow);
    let has_overflow =
        overflow.is_none() || overflow == Some("hidden") || overflow == Some("scroll");
    if !has_overflow {
        return Some(None);
    }
    let clip_rect = rect
        .size()
        .to_non_zero_rect(0.0, 0.0)
        .transform(view_box_ts.invert()?)?;
    let mut clip_path = ClipPath::empty(cache.gen_clip_path_id());
    let mut path = Path::from_rect(clip_rect);
    path.fill = Some(Fill::default());
    path.rendering_mode = ShapeRendering::CrispEdges;
    clip_path.root.children.push(Node::Path(Box::new(path)));
    clip_path.root.calculate_bounding_boxes();
    Some(Some(Arc::new(clip_path)))
}

fn marker_transform(
    marker_node: SvgNode,
    placement: &MarkerPlacement,
    segments: &[Segment],
    position: (Point, MarkerVertex),
) -> Transform {
    let (p, vertex) = position;
    let mut ts = Transform::from_translate(p.x, p.y);
    let angle = match convert_orientation(marker_node) {
        MarkerOrientation::AutoStartReverse if matches!(vertex, MarkerVertex::Start) => {
            (first_vertex_angle(segments) + HALF_TURN) % FULL_TURN
        }
        MarkerOrientation::Auto | MarkerOrientation::AutoStartReverse => {
            calc_vertex_angle(segments, vertex)
        }
        MarkerOrientation::Angle(angle) => angle,
    };
    if !angle.approx_zero_ulps(ANGLE_TOLERANCE_ULPS) {
        ts = ts.pre_rotate(angle);
    }
    let (sx, sy) = placement.view_box_ts.get_scale();
    ts = ts.pre_scale(sx * placement.stroke_scale, sy * placement.stroke_scale);
    ts.pre_translate(-placement.rect.x(), -placement.rect.y())
}

fn draw_one_marker(
    marker_node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
    placement: &MarkerPlacement,
    segments: &[Segment],
    position: (Point, MarkerVertex),
) {
    let ts = marker_transform(marker_node, placement, segments, position);
    let mut g = Group {
        transform: ts,
        abs_transform: parent.abs_transform.pre_concat(ts),
        clip_path: placement.clip_path.clone(),
        ..Group::empty()
    };
    let mut marker_state = state.clone();
    marker_state.parent_markers.push(marker_node);
    converter::convert_children(marker_node, &marker_state, cache, &mut g);
    g.calculate_bounding_boxes();
    if g.has_children() {
        parent.children.push(Node::Group(Box::new(g)));
    }
}

pub(super) fn stroke_scale(
    path_node: SvgNode,
    marker_node: SvgNode,
    state: &converter::State,
) -> Option<NonZeroPositiveF32> {
    match marker_node.attribute(AId::MarkerUnits) {
        Some("userSpaceOnUse") => NonZeroPositiveF32::new(1.0),
        _ => path_node.resolve_valid_length(AId::StrokeWidth, state, 1.0),
    }
}

fn convert_rect(node: SvgNode, state: &converter::State) -> Option<NonZeroRect> {
    NonZeroRect::from_xywh(
        node.convert_user_length(AId::RefX, state, Length::zero()),
        node.convert_user_length(AId::RefY, state, Length::zero()),
        node.convert_user_length(
            AId::MarkerWidth,
            state,
            Length::new_number(DEFAULT_MARKER_SIZE),
        ),
        node.convert_user_length(
            AId::MarkerHeight,
            state,
            Length::new_number(DEFAULT_MARKER_SIZE),
        ),
    )
}

fn convert_orientation(node: SvgNode) -> MarkerOrientation {
    match node.attribute(AId::Orient) {
        Some("auto") => MarkerOrientation::Auto,
        Some("auto-start-reverse") => MarkerOrientation::AutoStartReverse,
        _ => match node.attribute::<svgtypes::Angle>(AId::Orient) {
            Some(angle) => MarkerOrientation::Angle(angle.to_degrees() as f32),
            None => MarkerOrientation::Angle(0.0),
        },
    }
}
