/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use super::super::svgtree::{AId, SvgNode};
use super::Path;

pub(in crate::svg_engine::usvg::parser) fn convert_path(node: SvgNode) -> Option<Arc<Path>> {
    let value: &str = node.attribute(AId::D)?;
    let mut builder = tiny_skia_path::PathBuilder::new();
    for segment in svgtypes::SimplifyingPathParser::from(value) {
        let segment = match segment {
            Ok(v) => v,
            Err(e) => {
                log::warn!("Error during path parsing: {e}");
                break;
            }
        };
        append_path_segment(&mut builder, segment);
    }

    builder.finish().map(Arc::new)
}

fn append_path_segment(
    builder: &mut tiny_skia_path::PathBuilder,
    segment: svgtypes::SimplePathSegment,
) {
    match segment {
        svgtypes::SimplePathSegment::MoveTo { x, y } => builder.move_to(x as f32, y as f32),
        svgtypes::SimplePathSegment::LineTo { x, y } => builder.line_to(x as f32, y as f32),
        svgtypes::SimplePathSegment::Quadratic { x1, y1, x, y } => {
            builder.quad_to(x1 as f32, y1 as f32, x as f32, y as f32)
        }
        svgtypes::SimplePathSegment::CurveTo {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
        } => builder.cubic_to(
            x1 as f32, y1 as f32, x2 as f32, y2 as f32, x as f32, y as f32,
        ),
        svgtypes::SimplePathSegment::ClosePath => builder.close(),
    }
}
