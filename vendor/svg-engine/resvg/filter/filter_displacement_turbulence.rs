/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    ApproxZeroUlps, Error, Image, IntRect, PixmapExt, PixmapToImageRef, demultiply_alpha,
    displacement_map, multiply_alpha, scale_coordinates, turbulence,
};
use rgb::FromSlice;

pub(super) fn apply_displacement_map(
    fe: &crate::svg_engine::usvg::filter::DisplacementMap,
    region: IntRect,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    input1: Image,
    input2: Image,
) -> Result<Image, Error> {
    let pixmap1 = input1.into_color_space(cs)?.take()?;
    let mut pixmap2 = input2.into_color_space(cs)?.take()?;
    /* WHY: channel selectorはstraight RGBで評価し、alpha値はそのまま使う。 */
    demultiply_alpha(pixmap2.data_mut().as_rgba_mut());

    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    let (sx, sy) = scale_coordinates(fe.scale(), fe.scale(), ts);

    displacement_map::apply(
        fe,
        sx,
        sy,
        pixmap1.as_image_ref(),
        pixmap2.as_image_ref(),
        pixmap.as_image_ref_mut(),
    );

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_turbulence(
    fe: &crate::svg_engine::usvg::filter::Turbulence,
    region: IntRect,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
) -> Result<Image, Error> {
    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    let (sx, sy) = ts.get_scale();
    if sx.approx_zero_ulps(super::ZERO_TOLERANCE_ULPS)
        || sy.approx_zero_ulps(super::ZERO_TOLERANCE_ULPS)
    {
        return Ok(Image::from_image(pixmap, cs));
    }

    turbulence::apply(
        region.x() as f64 - ts.tx as f64,
        region.y() as f64 - ts.ty as f64,
        sx as f64,
        sy as f64,
        fe.base_frequency_x().get() as f64,
        fe.base_frequency_y().get() as f64,
        fe.num_octaves(),
        fe.seed(),
        fe.stitch_tiles(),
        fe.kind() == crate::svg_engine::usvg::filter::TurbulenceKind::FractalNoise,
        pixmap.as_image_ref_mut(),
    );

    multiply_alpha(pixmap.data_mut().as_rgba_mut());

    Ok(Image::from_image(pixmap, cs))
}
