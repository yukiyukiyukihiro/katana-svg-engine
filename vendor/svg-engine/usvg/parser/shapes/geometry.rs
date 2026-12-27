/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

const ARC_FLATTENING_TOLERANCE: f64 = 0.1;

pub(super) trait PathBuilderExt {
    fn arc_to(
        &mut self,
        rx: f32,
        ry: f32,
        x_axis_rotation: f32,
        large_arc: bool,
        sweep: bool,
        x: f32,
        y: f32,
    );
}

impl PathBuilderExt for tiny_skia_path::PathBuilder {
    fn arc_to(
        &mut self,
        rx: f32,
        ry: f32,
        x_axis_rotation: f32,
        large_arc: bool,
        sweep: bool,
        x: f32,
        y: f32,
    ) {
        let prev = match self.last_point() {
            Some(v) => v,
            None => return,
        };

        let svg_arc = kurbo::SvgArc {
            from: kurbo::Point::new(prev.x as f64, prev.y as f64),
            to: kurbo::Point::new(x as f64, y as f64),
            radii: kurbo::Vec2::new(rx as f64, ry as f64),
            x_rotation: (x_axis_rotation as f64).to_radians(),
            large_arc,
            sweep,
        };

        append_svg_arc(self, &svg_arc, x, y);
    }
}

fn append_svg_arc(
    builder: &mut tiny_skia_path::PathBuilder,
    svg_arc: &kurbo::SvgArc,
    x: f32,
    y: f32,
) {
    match kurbo::Arc::from_svg_arc(svg_arc) {
        Some(arc) => {
            arc.to_cubic_beziers(ARC_FLATTENING_TOLERANCE, |p1, p2, p| {
                builder.cubic_to(
                    p1.x as f32,
                    p1.y as f32,
                    p2.x as f32,
                    p2.y as f32,
                    p.x as f32,
                    p.y as f32,
                );
            });
        }
        None => builder.line_to(x, y),
    }
}
