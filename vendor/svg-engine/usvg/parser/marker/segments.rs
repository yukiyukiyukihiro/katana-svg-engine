/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{MarkerVertex, MiddleSegment, Segment};
use tiny_skia_path::Point;

const CUBIC_DEGREE: f32 = 3.0;

pub(super) fn marker_segments(path: &tiny_skia_path::Path) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::with_capacity(path.len());
    let mut points = (Point::zero(), Point::zero());
    for seg in path.segments() {
        append_marker_segment(seg, &mut segments, &mut points);
    }
    segments
}

fn append_marker_segment(
    seg: tiny_skia_path::PathSegment,
    segments: &mut Vec<Segment>,
    points: &mut (Point, Point),
) {
    match seg {
        tiny_skia_path::PathSegment::MoveTo(p) => {
            segments.push(Segment::MoveTo(p));
            points.0 = p;
            points.1 = p;
        }
        tiny_skia_path::PathSegment::LineTo(p) => {
            segments.push(Segment::LineTo(p));
            points.0 = p;
        }
        tiny_skia_path::PathSegment::QuadTo(p1, p) => {
            let (p1, p2, p) = quad_to_curve(points.0, p1, p);
            segments.push(Segment::CubicTo(p1, p2, p));
            points.0 = p;
        }
        tiny_skia_path::PathSegment::CubicTo(p1, p2, p) => {
            segments.push(Segment::CubicTo(p1, p2, p));
            points.0 = p;
        }
        tiny_skia_path::PathSegment::Close => {
            segments.push(Segment::Close(points.1));
            points.0 = points.1;
        }
    }
}

pub(super) fn draw_middle_markers<P>(path: &[Segment], draw_marker: &mut P)
where
    P: FnMut(Point, MarkerVertex),
{
    for (index, segment) in path
        .iter()
        .copied()
        .enumerate()
        .take(path.len() - 1)
        .skip(1)
    {
        let (point, segment) = match segment {
            Segment::MoveTo(point) => (point, MiddleSegment::Move(point)),
            Segment::LineTo(point) => (point, MiddleSegment::Line(point)),
            Segment::CubicTo(first, second, point) => {
                (point, MiddleSegment::Cubic(first, second, point))
            }
            Segment::Close(_) => continue,
        };
        draw_marker(point, MarkerVertex::Middle(index, segment));
    }
}

pub(super) fn draw_end_marker<P>(path: &[Segment], draw_marker: &mut P)
where
    P: FnMut(Point, MarkerVertex),
{
    let idx = path.len() - 1;
    let p = match path[idx] {
        Segment::MoveTo(p) | Segment::LineTo(p) | Segment::CubicTo(_, _, p) | Segment::Close(p) => {
            p
        }
    };
    draw_marker(p, MarkerVertex::End);
}

fn quad_to_curve(prev: Point, p1: Point, p: Point) -> (Point, Point, Point) {
    #[inline]
    fn calc(n1: f32, n2: f32) -> f32 {
        (n1 + n2 * 2.0) / CUBIC_DEGREE
    }

    (
        Point::from_xy(calc(prev.x, p1.x), calc(prev.y, p1.y)),
        Point::from_xy(calc(p.x, p1.x), calc(p.y, p1.y)),
        p,
    )
}
