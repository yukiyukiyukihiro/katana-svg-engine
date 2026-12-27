/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::Context;

pub(in crate::svg_engine::resvg) fn render_nodes(
    parent: &crate::svg_engine::usvg::Group,
    ctx: &Context,
    transform: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) {
    for node in parent.children() {
        render_node(node, ctx, transform, pixmap);
    }
}

pub(in crate::svg_engine::resvg) fn render_node(
    node: &crate::svg_engine::usvg::Node,
    ctx: &Context,
    transform: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) {
    match node {
        crate::svg_engine::usvg::Node::Group(group) => {
            super::render_group(group, ctx, transform, pixmap);
        }
        crate::svg_engine::usvg::Node::Path(path) => {
            crate::svg_engine::resvg::path::render(
                path,
                tiny_skia::BlendMode::SourceOver,
                ctx,
                transform,
                pixmap,
            );
        }
        crate::svg_engine::usvg::Node::Image(image) => {
            crate::svg_engine::resvg::image::render(image, transform, pixmap);
        }
        crate::svg_engine::usvg::Node::Text(text) => {
            super::render_group(text.flattened(), ctx, transform, pixmap);
        }
    }
}
