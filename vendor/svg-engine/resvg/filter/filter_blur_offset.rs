/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    ApproxZeroUlps, Error, Image, PixmapExt, PixmapToImageRef, box_blur, iir_blur, resolve_std_dev,
    scale_coordinates,
};

pub(super) fn apply_blur(
    fe: &crate::svg_engine::usvg::filter::GaussianBlur,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    input: Image,
) -> Result<Image, Error> {
    let (std_dx, std_dy, use_box_blur) =
        match resolve_std_dev(fe.std_dev_x().get(), fe.std_dev_y().get(), ts) {
            Some(v) => v,
            None => return Ok(input),
        };

    let mut pixmap = input.into_color_space(cs)?.take()?;

    if use_box_blur {
        box_blur::apply(std_dx, std_dy, pixmap.as_image_ref_mut());
    } else {
        iir_blur::apply(std_dx, std_dy, pixmap.as_image_ref_mut());
    }

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_offset(
    fe: &crate::svg_engine::usvg::filter::Offset,
    ts: crate::svg_engine::usvg::Transform,
    input: Image,
) -> Result<Image, Error> {
    let (dx, dy) = scale_coordinates(fe.dx(), fe.dy(), ts);

    if dx.approx_zero_ulps(super::ZERO_TOLERANCE_ULPS)
        && dy.approx_zero_ulps(super::ZERO_TOLERANCE_ULPS)
    {
        return Ok(input);
    }

    let mut pixmap = tiny_skia::Pixmap::try_create(input.width(), input.height())?;
    pixmap.draw_pixmap(
        dx as i32,
        dy as i32,
        input.as_ref().as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );

    Ok(Image::from_image(pixmap, input.color_space))
}
