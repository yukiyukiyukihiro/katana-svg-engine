/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::resvg::render::Context;

mod gradient;
mod paint;
mod pattern;

pub(super) use paint::fill_path;

pub(super) fn render(
    path: &crate::svg_engine::usvg::Path,
    blend_mode: tiny_skia::BlendMode,
    ctx: &Context,
    transform: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) {
    if !path.is_visible() {
        return;
    }

    if path.paint_order() == crate::svg_engine::usvg::PaintOrder::FillAndStroke {
        paint::fill_path(path, blend_mode, ctx, transform, pixmap);
        paint::stroke_path(path, blend_mode, ctx, transform, pixmap);
    } else {
        paint::stroke_path(path, blend_mode, ctx, transform, pixmap);
        paint::fill_path(path, blend_mode, ctx, transform, pixmap);
    }
}
