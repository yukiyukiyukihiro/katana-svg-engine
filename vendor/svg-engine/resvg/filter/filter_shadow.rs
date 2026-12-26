/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    Error, Image, PixmapExt, PixmapToImageRef, box_blur, iir_blur, resolve_std_dev,
    scale_coordinates,
};

pub(super) fn apply_drop_shadow(
    fe: &crate::svg_engine::usvg::filter::DropShadow,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    input: Image,
) -> Result<Image, Error> {
    let (dx, dy) = scale_coordinates(fe.dx(), fe.dy(), ts);

    let mut pixmap = tiny_skia::Pixmap::try_create(input.width(), input.height())?;
    let input_pixmap = input.into_color_space(cs)?.take()?;
    let mut shadow_pixmap = input_pixmap.clone();
    prepare_drop_shadow(fe, cs, ts, &mut shadow_pixmap);

    pixmap.draw_pixmap(
        dx as i32,
        dy as i32,
        shadow_pixmap.as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );

    pixmap.draw_pixmap(
        0,
        0,
        input_pixmap.as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );

    Ok(Image::from_image(pixmap, cs))
}

fn prepare_drop_shadow(
    fe: &crate::svg_engine::usvg::filter::DropShadow,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    shadow_pixmap: &mut tiny_skia::Pixmap,
) {
    if let Some((std_dx, std_dy, use_box_blur)) =
        resolve_std_dev(fe.std_dev_x().get(), fe.std_dev_y().get(), ts)
    {
        if use_box_blur {
            box_blur::apply(std_dx, std_dy, shadow_pixmap.as_image_ref_mut());
        } else {
            iir_blur::apply(std_dx, std_dy, shadow_pixmap.as_image_ref_mut());
        }
    }

    flood_drop_shadow(fe, shadow_pixmap);

    match cs {
        crate::svg_engine::usvg::filter::ColorInterpolation::SRGB => shadow_pixmap.into_srgb(),
        crate::svg_engine::usvg::filter::ColorInterpolation::LinearRGB => {
            shadow_pixmap.into_linear_rgb()
        }
    }
}

fn flood_drop_shadow(
    fe: &crate::svg_engine::usvg::filter::DropShadow,
    shadow_pixmap: &mut tiny_skia::Pixmap,
) {
    /* flood */
    let color = tiny_skia::Color::from_rgba8(
        fe.color().red,
        fe.color().green,
        fe.color().blue,
        fe.opacity().to_u8(),
    );
    for p in shadow_pixmap.pixels_mut() {
        let mut color = color;
        color.apply_opacity(p.alpha() as f32 / f32::from(u8::MAX));
        *p = color.premultiply().to_color_u8();
    }
}
