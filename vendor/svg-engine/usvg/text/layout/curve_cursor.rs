/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use kurbo::ParamCurve;

const FIRST_LINE_CONTROL: f64 = 0.33;
const SECOND_LINE_CONTROL: f64 = 0.66;

pub(super) struct NormalPathCursor {
    prev_mx: f32,
    prev_my: f32,
    prev_x: f32,
    prev_y: f32,
}

impl NormalPathCursor {
    pub(super) fn new(path: &tiny_skia_path::Path) -> Self {
        let prev_mx = path.points()[0].x;
        let prev_my = path.points()[0].y;
        Self {
            prev_mx,
            prev_my,
            prev_x: prev_mx,
            prev_y: prev_my,
        }
    }

    pub(super) fn curve(&mut self, seg: tiny_skia_path::PathSegment) -> Option<kurbo::CubicBez> {
        use tiny_skia_path::PathSegment;
        match seg {
            PathSegment::MoveTo(p) => {
                self.prev_mx = p.x;
                self.prev_my = p.y;
                self.prev_x = p.x;
                self.prev_y = p.y;
                None
            }
            PathSegment::LineTo(p) => {
                Some(normal_curve_from_line(self.prev_x, self.prev_y, p.x, p.y))
            }
            PathSegment::QuadTo(p1, p) => Some(self.quadratic(p1, p)),
            PathSegment::CubicTo(p1, p2, p) => Some(self.cubic(p1, p2, p)),
            PathSegment::Close => Some(normal_curve_from_line(
                self.prev_x,
                self.prev_y,
                self.prev_mx,
                self.prev_my,
            )),
        }
    }

    pub(super) fn advance(&mut self, curve: &kurbo::CubicBez) {
        self.prev_x = curve.p3.x as f32;
        self.prev_y = curve.p3.y as f32;
    }

    fn quadratic(&self, p1: tiny_skia_path::Point, p: tiny_skia_path::Point) -> kurbo::CubicBez {
        kurbo::QuadBez {
            p0: kurbo::Point::new(self.prev_x as f64, self.prev_y as f64),
            p1: kurbo::Point::new(p1.x as f64, p1.y as f64),
            p2: kurbo::Point::new(p.x as f64, p.y as f64),
        }
        .raise()
    }

    fn cubic(
        &self,
        p1: tiny_skia_path::Point,
        p2: tiny_skia_path::Point,
        p: tiny_skia_path::Point,
    ) -> kurbo::CubicBez {
        kurbo::CubicBez {
            p0: kurbo::Point::new(self.prev_x as f64, self.prev_y as f64),
            p1: kurbo::Point::new(p1.x as f64, p1.y as f64),
            p2: kurbo::Point::new(p2.x as f64, p2.y as f64),
            p3: kurbo::Point::new(p.x as f64, p.y as f64),
        }
    }
}

fn normal_curve_from_line(px: f32, py: f32, x: f32, y: f32) -> kurbo::CubicBez {
    let line = kurbo::Line::new(
        kurbo::Point::new(px as f64, py as f64),
        kurbo::Point::new(x as f64, y as f64),
    );
    let p1 = line.eval(FIRST_LINE_CONTROL);
    let p2 = line.eval(SECOND_LINE_CONTROL);
    kurbo::CubicBez {
        p0: line.p0,
        p1,
        p2,
        p3: line.p1,
    }
}
