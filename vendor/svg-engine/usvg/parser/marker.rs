/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod angles;
mod endpoints;
mod junction;
mod placement;
mod segments;

use crate::svg_engine::usvg::parser::converter;
use crate::svg_engine::usvg::parser::svgtree::{AId, EId, SvgNode};
use crate::svg_engine::usvg::{ClipPath, Group, NonZeroRect, Transform};
use placement::{resolve, stroke_scale};
use std::sync::Arc;
use tiny_skia_path::Point;

const ANGLE_TOLERANCE_ULPS: i32 = 4;

/* WHY: 二次曲線は三次曲線に変換してから頂点を扱う。 */
#[derive(Copy, Clone, Debug)]
enum Segment {
    MoveTo(Point),
    LineTo(Point),
    CubicTo(Point, Point, Point),
    Close(Point),
}

pub(super) fn is_valid(node: SvgNode) -> bool {
    /* WHY: クリップパス内の形状にマーカーを適用しない。 */
    if node
        .ancestors()
        .any(|n| n.tag_name() == Some(EId::ClipPath))
    {
        return false;
    }

    let start = node.find_attribute::<SvgNode>(AId::MarkerStart);
    let mid = node.find_attribute::<SvgNode>(AId::MarkerMid);
    let end = node.find_attribute::<SvgNode>(AId::MarkerEnd);
    start.is_some() || mid.is_some() || end.is_some()
}

pub(super) fn convert(
    node: SvgNode,
    path: &tiny_skia_path::Path,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    let list = [
        (AId::MarkerStart, MarkerKind::Start),
        (AId::MarkerMid, MarkerKind::Middle),
        (AId::MarkerEnd, MarkerKind::End),
    ];

    for (aid, kind) in &list {
        let mut marker = None;
        if let Some(link) = node.find_attribute::<SvgNode>(*aid) {
            if link.tag_name() == Some(EId::Marker) {
                marker = Some(link);
            }
        }

        if let Some(marker) = marker {
            /* WHY: 参照の循環があるマーカーでは同じ形状を再度展開しない。 */
            if state.parent_markers.contains(&marker) {
                log::warn!("Recursive marker detected: {}", marker.element_id());
                continue;
            }

            resolve(node, path, marker, *kind, state, cache, parent);
        }
    }
}

#[derive(Clone, Copy)]
enum MarkerKind {
    Start,
    Middle,
    End,
}

#[derive(Clone, Copy)]
enum MarkerVertex {
    Start,
    Middle(usize, MiddleSegment),
    End,
}

#[derive(Clone, Copy)]
enum MiddleSegment {
    Move(Point),
    Line(Point),
    Cubic(Point, Point, Point),
}

enum MarkerOrientation {
    Auto,
    AutoStartReverse,
    Angle(f32),
}

struct MarkerPlacement {
    rect: NonZeroRect,
    view_box_ts: Transform,
    stroke_scale: f32,
    clip_path: Option<Arc<ClipPath>>,
}
