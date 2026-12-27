/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use tiny_skia_path::Path;

use super::converter;
use super::svgtree::{EId, SvgNode};

mod ellipse;
mod geometry;
mod path;
mod points;
mod rect;

pub(super) fn convert(node: SvgNode, state: &converter::State) -> Option<Arc<Path>> {
    match node.tag_name()? {
        EId::Rect => rect::convert_rect(node, state),
        EId::Circle => ellipse::convert_circle(node, state),
        EId::Ellipse => ellipse::convert_ellipse(node, state),
        EId::Line => points::convert_line(node, state),
        EId::Polyline => points::convert_polyline(node),
        EId::Polygon => points::convert_polygon(node),
        EId::Path => path::convert_path(node),
        _ => None,
    }
}

pub(super) use path::convert_path;

#[cfg(test)]
mod tests {
    use super::geometry::PathBuilderExt;

    #[test]
    fn arc_to_on_empty_path_is_ignored_and_arc_after_move_to_builds_geometry() -> Result<(), String>
    {
        let mut empty_builder = tiny_skia_path::PathBuilder::new();
        empty_builder.arc_to(10.0, 10.0, 0.0, false, true, 20.0, 20.0);
        assert!(empty_builder.last_point().is_none());
        assert!(empty_builder.finish().is_none());

        let mut builder = tiny_skia_path::PathBuilder::new();
        builder.move_to(10.0, 10.0);
        builder.arc_to(10.0, 10.0, 0.0, false, true, 20.0, 20.0);

        let path = builder
            .finish()
            .ok_or("arc after MoveTo did not build a path")?;
        assert!(path.len() > 1, "arc after MoveTo should add geometry");
        Ok(())
    }
}
