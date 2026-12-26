/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::resvg::render::Context;

pub(super) fn render_pattern_pixmap(
    pattern: &crate::svg_engine::usvg::Pattern,
    ctx: &Context,
    transform: tiny_skia::Transform,
) -> Option<(tiny_skia::Pixmap, tiny_skia::Transform)> {
    let (sx, sy) = {
        let ts2 = transform.pre_concat(pattern.transform());
        ts2.get_scale()
    };

    let rect = pattern.rect();
    let img_size = tiny_skia::IntSize::from_wh(
        (rect.width() * sx).round() as u32,
        (rect.height() * sy).round() as u32,
    )?;
    let raster_sx = img_size.width() as f32 / rect.width();
    let raster_sy = img_size.height() as f32 / rect.height();
    let mut pixmap = tiny_skia::Pixmap::new(img_size.width(), img_size.height())?;

    let transform = tiny_skia::Transform::from_scale(raster_sx, raster_sy);
    crate::svg_engine::resvg::render::render_nodes(
        pattern.root(),
        ctx,
        transform,
        &mut pixmap.as_mut(),
    );

    let mut ts = tiny_skia::Transform::default();
    ts = ts.pre_concat(pattern.transform());
    ts = ts.pre_translate(rect.x(), rect.y());
    ts = ts.pre_scale(1.0 / raster_sx, 1.0 / raster_sy);

    Some((pixmap, ts))
}

pub(super) fn path_pattern_shader(
    pixmap: tiny_skia::PixmapRef<'_>,
    opacity: crate::svg_engine::usvg::Opacity,
    transform: tiny_skia::Transform,
) -> tiny_skia::Shader<'_> {
    tiny_skia::Pattern::new(
        pixmap,
        tiny_skia::SpreadMode::Repeat,
        tiny_skia::FilterQuality::Bicubic,
        opacity.get(),
        transform,
    )
}
