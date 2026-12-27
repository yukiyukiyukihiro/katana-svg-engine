/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{ApproxEqUlps, Error, Image, IntRect, PixmapExt};

pub(super) fn apply_to_canvas(
    input: Image,
    region: IntRect,
    pixmap: &mut tiny_skia::Pixmap,
) -> Result<(), Error> {
    let input =
        input.into_color_space(crate::svg_engine::usvg::filter::ColorInterpolation::SRGB)?;

    PixmapExt::clear(pixmap);
    pixmap.draw_pixmap(
        region.x(),
        region.y(),
        input.as_ref().as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );

    Ok(())
}

/// Calculates Gaussian blur sigmas for the current world transform.
///
/// If the last flag is set, then a box blur should be used. Or IIR otherwise.
pub(super) fn resolve_std_dev(
    std_dx: f32,
    std_dy: f32,
    ts: crate::svg_engine::usvg::Transform,
) -> Option<(f64, f64, bool)> {
    let (mut std_dx, mut std_dy) = scale_coordinates(std_dx, std_dy, ts);

    /* 'A negative value or a value of zero disables the effect of the given filter primitive */
    /* (i.e., the result is the filter input image).' */
    if std_dx.approx_eq_ulps(&0.0, super::ZERO_TOLERANCE_ULPS)
        && std_dy.approx_eq_ulps(&0.0, super::ZERO_TOLERANCE_ULPS)
    {
        return None;
    }

    /* Ignore tiny sigmas. In case of IIR blur it can lead to a transparent image. */
    if std_dx < MIN_SIGMA {
        std_dx = 0.0;
    }

    if std_dy < MIN_SIGMA {
        std_dy = 0.0;
    }

    const MIN_SIGMA: f32 = 0.05;
    const BLUR_SIGMA_THRESHOLD: f32 = 2.0;
    /* Check that the current feGaussianBlur filter can be applied using a box blur. */
    let box_blur = std_dx >= BLUR_SIGMA_THRESHOLD || std_dy >= BLUR_SIGMA_THRESHOLD;

    Some((std_dx as f64, std_dy as f64, box_blur))
}

pub(super) fn scale_coordinates(
    x: f32,
    y: f32,
    ts: crate::svg_engine::usvg::Transform,
) -> (f32, f32) {
    let (sx, sy) = ts.get_scale();
    (x * sx, y * sy)
}
