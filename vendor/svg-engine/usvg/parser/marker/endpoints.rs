/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::angles::{calc_curves_angle, calc_line_angle, get_prev_vertex};
use super::junction::middle_vertex_angle;
use super::{ANGLE_TOLERANCE_ULPS, MarkerVertex, Segment};
use crate::svg_engine::usvg::ApproxEqUlps;
use tiny_skia_path::Point;

pub(super) fn calc_vertex_angle(path: &[Segment], vertex: MarkerVertex) -> f32 {
    match vertex {
        MarkerVertex::Start => first_vertex_angle(path),
        MarkerVertex::Middle(index, segment) => middle_vertex_angle(path, index, segment),
        MarkerVertex::End => last_vertex_angle(path, path.len() - 1),
    }
}

pub(super) fn first_vertex_angle(path: &[Segment]) -> f32 {
    /* WHY: 先頭の点では出射方向を使う。 */

    debug_assert!(path.len() > 1);

    let seg1 = path[0];
    let seg2 = path[1];

    match (seg1, seg2) {
        (Segment::MoveTo(pm), Segment::LineTo(p)) => calc_line_angle(pm.x, pm.y, p.x, p.y),
        (Segment::MoveTo(pm), Segment::CubicTo(p1, _, p)) => {
            if pm.x.approx_eq_ulps(&p1.x, ANGLE_TOLERANCE_ULPS)
                && pm.y.approx_eq_ulps(&p1.y, ANGLE_TOLERANCE_ULPS)
            {
                calc_line_angle(pm.x, pm.y, p.x, p.y)
            } else {
                calc_line_angle(pm.x, pm.y, p1.x, p1.y)
            }
        }
        _ => 0.0,
    }
}

fn last_vertex_angle(path: &[Segment], idx: usize) -> f32 {
    /* WHY: 終点では入射方向を使う。 */

    let seg1 = path[idx - 1];
    let seg2 = path[idx];

    match (seg1, seg2) {
        (_, Segment::MoveTo(_)) => 0.0,
        (_, Segment::LineTo(p)) => {
            let prev = get_prev_vertex(path, idx);
            calc_line_angle(prev.x, prev.y, p.x, p.y)
        }
        (_, Segment::CubicTo(p1, p2, p)) => {
            if p2.x.approx_eq_ulps(&p.x, ANGLE_TOLERANCE_ULPS)
                && p2.y.approx_eq_ulps(&p.y, ANGLE_TOLERANCE_ULPS)
            {
                calc_line_angle(p1.x, p1.y, p.x, p.y)
            } else {
                calc_line_angle(p2.x, p2.y, p.x, p.y)
            }
        }
        (Segment::LineTo(p), Segment::Close(next)) => calc_line_angle(p.x, p.y, next.x, next.y),
        (Segment::CubicTo(_, p2, p), Segment::Close(next)) => {
            last_closed_curve_angle(path, idx, p2, p, next)
        }
        (_, Segment::Close(_)) => 0.0,
    }
}

fn last_closed_curve_angle(path: &[Segment], idx: usize, p2: Point, p: Point, next: Point) -> f32 {
    let prev = get_prev_vertex(path, idx);
    calc_curves_angle(
        prev.x, prev.y, p2.x, p2.y, p.x, p.y, next.x, next.y, next.x, next.y,
    )
}
