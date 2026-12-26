/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{gradient, pattern};
use crate::svg_engine::resvg::render::Context;

pub(in crate::svg_engine::resvg) fn fill_path(
    path: &crate::svg_engine::usvg::Path,
    blend_mode: tiny_skia::BlendMode,
    ctx: &Context,
    transform: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) -> Option<()> {
    let fill = path.fill()?;

    /* WHY: 水平または垂直だけのパスには塗りつぶし領域がない。 */
    if path.data().bounds().width() == 0.0 || path.data().bounds().height() == 0.0 {
        return None;
    }

    let rule = match fill.rule() {
        crate::svg_engine::usvg::FillRule::NonZero => tiny_skia::FillRule::Winding,
        crate::svg_engine::usvg::FillRule::EvenOdd => tiny_skia::FillRule::EvenOdd,
    };

    with_path_paint(
        fill.paint(),
        || fill.opacity(),
        blend_mode,
        ctx,
        transform,
        path,
        |paint| pixmap.fill_path(path.data(), paint, rule, transform, None),
    )
}

pub(super) fn stroke_path(
    path: &crate::svg_engine::usvg::Path,
    blend_mode: tiny_skia::BlendMode,
    ctx: &Context,
    transform: tiny_skia::Transform,
    pixmap: &mut tiny_skia::PixmapMut,
) -> Option<()> {
    let stroke = path.stroke()?;
    with_path_paint(
        stroke.paint(),
        || stroke.opacity(),
        blend_mode,
        ctx,
        transform,
        path,
        |paint| pixmap.stroke_path(path.data(), paint, &stroke.to_tiny_skia(), transform, None),
    )
}

fn with_path_paint(
    source: &crate::svg_engine::usvg::Paint,
    opacity: impl Fn() -> crate::svg_engine::usvg::Opacity,
    blend_mode: tiny_skia::BlendMode,
    ctx: &Context,
    transform: tiny_skia::Transform,
    path: &crate::svg_engine::usvg::Path,
    draw: impl FnOnce(&tiny_skia::Paint),
) -> Option<()> {
    let pattern_pixmap;
    let mut paint = tiny_skia::Paint::default();
    match source {
        crate::svg_engine::usvg::Paint::Color(c) => {
            paint.set_color_rgba8(c.red, c.green, c.blue, opacity().to_u8());
        }
        crate::svg_engine::usvg::Paint::LinearGradient(lg) => {
            paint.shader = gradient::convert_linear_gradient(lg, opacity())?;
        }
        crate::svg_engine::usvg::Paint::RadialGradient(rg) => {
            paint.shader = gradient::convert_radial_gradient(rg, opacity())?;
        }
        crate::svg_engine::usvg::Paint::Pattern(pattern) => {
            let (patt_pix, patt_ts) = pattern::render_pattern_pixmap(pattern, ctx, transform)?;
            pattern_pixmap = patt_pix;
            paint.shader =
                pattern::path_pattern_shader(pattern_pixmap.as_ref(), opacity(), patt_ts);
        }
    }
    paint.anti_alias = path.rendering_mode().use_shape_antialiasing();
    paint.blend_mode = blend_mode;
    draw(&paint);
    Some(())
}
