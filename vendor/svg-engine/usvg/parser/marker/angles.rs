/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{ANGLE_TOLERANCE_ULPS, Segment};
use crate::svg_engine::usvg::ApproxEqUlps;

const BISECTOR_RATIO: f32 = 0.5;

pub(super) fn calc_line_angle(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    calc_angle(x1, y1, x2, y2, x1, y1, x2, y2)
}

pub(super) fn calc_curves_angle(
    px: f32,
    py: f32,
    cx1: f32,
    cy1: f32,
    x: f32,
    y: f32,
    cx2: f32,
    cy2: f32,
    nx: f32,
    ny: f32,
) -> f32 {
    if cx1.approx_eq_ulps(&x, ANGLE_TOLERANCE_ULPS) && cy1.approx_eq_ulps(&y, ANGLE_TOLERANCE_ULPS)
    {
        calc_angle(px, py, x, y, x, y, cx2, cy2)
    } else if x.approx_eq_ulps(&cx2, ANGLE_TOLERANCE_ULPS)
        && y.approx_eq_ulps(&cy2, ANGLE_TOLERANCE_ULPS)
    {
        calc_angle(cx1, cy1, x, y, x, y, nx, ny)
    } else {
        calc_angle(cx1, cy1, x, y, x, y, cx2, cy2)
    }
}

pub(super) fn calc_angle(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    x3: f32,
    y3: f32,
    x4: f32,
    y4: f32,
) -> f32 {
    use std::f32::consts::*;

    fn normalize(rad: f32) -> f32 {
        let v = rad % (PI * 2.0);
        if v < 0.0 { v + PI * 2.0 } else { v }
    }

    fn vector_angle(vx: f32, vy: f32) -> f32 {
        let rad = vy.atan2(vx);
        if rad.is_nan() { 0.0 } else { normalize(rad) }
    }

    let in_a = vector_angle(x2 - x1, y2 - y1);
    let out_a = vector_angle(x4 - x3, y4 - y3);
    let d = (out_a - in_a) * BISECTOR_RATIO;

    let mut angle = in_a + d;
    if FRAC_PI_2 < d.abs() {
        angle -= PI;
    }

    normalize(angle).to_degrees()
}

pub(super) fn get_prev_vertex(segments: &[Segment], idx: usize) -> tiny_skia_path::Point {
    match segments[idx - 1] {
        Segment::MoveTo(p) | Segment::LineTo(p) | Segment::CubicTo(_, _, p) | Segment::Close(p) => {
            p
        }
    }
}
