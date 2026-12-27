/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::angles::{calc_angle, calc_curves_angle, calc_line_angle, get_prev_vertex};
use super::{ANGLE_TOLERANCE_ULPS, MiddleSegment, Segment};
use crate::svg_engine::usvg::ApproxEqUlps;
use tiny_skia_path::Point;

pub(super) fn middle_vertex_angle(path: &[Segment], idx: usize, previous: MiddleSegment) -> f32 {
    match path[idx + 1] {
        Segment::MoveTo(_) => middle_break_angle(path, idx, previous, None),
        Segment::LineTo(point) => middle_outgoing_angle(path, idx, previous, point, None),
        Segment::CubicTo(control, _, point) => {
            middle_outgoing_angle(path, idx, previous, point, Some(control))
        }
        Segment::Close(next) => middle_break_angle(path, idx, previous, Some(next)),
    }
}

fn middle_outgoing_angle(
    path: &[Segment],
    idx: usize,
    previous: MiddleSegment,
    end: Point,
    control: Option<Point>,
) -> f32 {
    let tangent_point = control.unwrap_or(end);
    match (previous, control) {
        (MiddleSegment::Move(p), _) => calc_line_angle(p.x, p.y, tangent_point.x, tangent_point.y),
        (MiddleSegment::Line(p), None) => {
            let start = get_prev_vertex(path, idx);
            calc_angle(start.x, start.y, p.x, p.y, p.x, p.y, end.x, end.y)
        }
        (MiddleSegment::Line(p), Some(control)) => {
            let start = get_prev_vertex(path, idx);
            calc_curves_angle(
                start.x, start.y, start.x, start.y, p.x, p.y, control.x, control.y, end.x, end.y,
            )
        }
        (MiddleSegment::Cubic(_, incoming, p), _) => {
            let start = get_prev_vertex(path, idx);
            calc_curves_angle(
                start.x,
                start.y,
                incoming.x,
                incoming.y,
                p.x,
                p.y,
                tangent_point.x,
                tangent_point.y,
                end.x,
                end.y,
            )
        }
    }
}

fn middle_break_angle(
    path: &[Segment],
    idx: usize,
    previous: MiddleSegment,
    close: Option<Point>,
) -> f32 {
    match (previous, close) {
        (MiddleSegment::Move(_), _) => 0.0,
        (MiddleSegment::Line(p), None) => {
            let prev = get_prev_vertex(path, idx);
            calc_line_angle(prev.x, prev.y, p.x, p.y)
        }
        (MiddleSegment::Line(p), Some(next)) => {
            let prev = get_prev_vertex(path, idx);
            calc_angle(prev.x, prev.y, p.x, p.y, p.x, p.y, next.x, next.y)
        }
        (MiddleSegment::Cubic(_, p2, p), None) => {
            if p.x.approx_eq_ulps(&p2.x, ANGLE_TOLERANCE_ULPS)
                && p.y.approx_eq_ulps(&p2.y, ANGLE_TOLERANCE_ULPS)
            {
                let prev = get_prev_vertex(path, idx);
                calc_line_angle(prev.x, prev.y, p.x, p.y)
            } else {
                calc_line_angle(p2.x, p2.y, p.x, p.y)
            }
        }
        (MiddleSegment::Cubic(p1, p2, p), Some(next)) => {
            middle_closed_curve_angle(path, idx, p1, p2, p, next)
        }
    }
}

/* WHY: 第2制御点が終点と重なる場合は、第1制御点が入射接線を決める。 */
fn middle_closed_curve_angle(
    path: &[Segment],
    idx: usize,
    p1: Point,
    p2: Point,
    p: Point,
    next: Point,
) -> f32 {
    let prev = get_prev_vertex(path, idx);
    let incoming = if p2.x.approx_eq_ulps(&p.x, ANGLE_TOLERANCE_ULPS)
        && p2.y.approx_eq_ulps(&p.y, ANGLE_TOLERANCE_ULPS)
        && !(p1.x.approx_eq_ulps(&p.x, ANGLE_TOLERANCE_ULPS)
            && p1.y.approx_eq_ulps(&p.y, ANGLE_TOLERANCE_ULPS))
    {
        p1
    } else {
        prev
    };
    calc_curves_angle(
        incoming.x, incoming.y, p2.x, p2.y, p.x, p.y, next.x, next.y, next.x, next.y,
    )
}
