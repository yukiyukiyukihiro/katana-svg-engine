/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, SvgNode};
use super::super::{converter, shapes};
use crate::svg_engine::usvg::{NonEmptyString, TextFlow, TextPath};
use kurbo::{ParamCurve, ParamCurveArclen};
use std::sync::Arc;
use svgtypes::{Length, LengthUnit};

const ARC_LENGTH_TOLERANCE: f64 = 0.5;
const FIRST_CONTROL_POINT: f64 = 0.33;
const SECOND_CONTROL_POINT: f64 = 0.66;

pub(super) fn resolve_text_flow(node: SvgNode, state: &converter::State) -> Option<TextFlow> {
    let linked_node = node.attribute::<SvgNode>(AId::Href)?;
    let path = shapes::convert(linked_node, state)?;

    /* WHY: 参照元パスの変換を反映した座標系で文字を並べる。 */
    let transform = linked_node.resolve_transform(AId::Transform, state);
    let path = if !transform.is_identity() {
        let mut path_copy = path.as_ref().clone();
        path_copy = path_copy.transform(transform)?;
        Arc::new(path_copy)
    } else {
        path
    };

    let start_offset: Length = node.attribute(AId::StartOffset).unwrap_or_default();
    let start_offset = if start_offset.unit == LengthUnit::Percent {
        /* WHY: パーセント指定の startOffset はパス全長を基準にする。 */

        let path_len = path_length(&path);
        (path_len * (start_offset.number / 100.0)) as f32
    } else {
        node.resolve_length(AId::StartOffset, state, 0.0)
    };

    let id = NonEmptyString::new(linked_node.element_id().to_string())?;
    Some(TextFlow::Path(Arc::new(TextPath {
        id,
        start_offset,
        path,
    })))
}

fn path_length(path: &tiny_skia_path::Path) -> f64 {
    let first = path.points()[0];
    let mut previous = (first.x, first.y);
    let mut start = previous;

    let mut length = 0.0;
    for seg in path.segments() {
        if let Some(curve) = path_segment_curve(seg, &mut previous, &mut start) {
            length += curve.arclen(ARC_LENGTH_TOLERANCE);
            previous = (curve.p3.x as f32, curve.p3.y as f32);
        }
    }

    length
}

fn path_segment_curve(
    seg: tiny_skia_path::PathSegment,
    previous: &mut (f32, f32),
    start: &mut (f32, f32),
) -> Option<kurbo::CubicBez> {
    match seg {
        tiny_skia_path::PathSegment::MoveTo(p) => {
            *start = (p.x, p.y);
            *previous = *start;
            None
        }
        tiny_skia_path::PathSegment::LineTo(p) => {
            Some(create_curve_from_line(previous.0, previous.1, p.x, p.y))
        }
        tiny_skia_path::PathSegment::QuadTo(p1, p) => Some(
            kurbo::QuadBez::new(
                kurbo::Point::new(previous.0 as f64, previous.1 as f64),
                kurbo::Point::new(p1.x as f64, p1.y as f64),
                kurbo::Point::new(p.x as f64, p.y as f64),
            )
            .raise(),
        ),
        tiny_skia_path::PathSegment::CubicTo(p1, p2, p) => Some(kurbo::CubicBez::new(
            kurbo::Point::new(previous.0 as f64, previous.1 as f64),
            kurbo::Point::new(p1.x as f64, p1.y as f64),
            kurbo::Point::new(p2.x as f64, p2.y as f64),
            kurbo::Point::new(p.x as f64, p.y as f64),
        )),
        tiny_skia_path::PathSegment::Close => Some(create_curve_from_line(
            previous.0, previous.1, start.0, start.1,
        )),
    }
}

fn create_curve_from_line(px: f32, py: f32, x: f32, y: f32) -> kurbo::CubicBez {
    let line = kurbo::Line::new(
        kurbo::Point::new(px as f64, py as f64),
        kurbo::Point::new(x as f64, y as f64),
    );
    let p1 = line.eval(FIRST_CONTROL_POINT);
    let p2 = line.eval(SECOND_CONTROL_POINT);
    kurbo::CubicBez::new(line.p0, p1, p2, line.p1)
}
