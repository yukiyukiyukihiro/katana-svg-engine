/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    Error, Image, PixmapToImageRef, color_matrix, component_transfer, convolve_matrix,
    demultiply_alpha, morphology, multiply_alpha, scale_coordinates,
};
use rgb::FromSlice;

pub(super) fn apply_component_transfer(
    fe: &crate::svg_engine::usvg::filter::ComponentTransfer,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    input: Image,
) -> Result<Image, Error> {
    let mut pixmap = input.into_color_space(cs)?.take()?;

    demultiply_alpha(pixmap.data_mut().as_rgba_mut());
    component_transfer::apply(fe, pixmap.as_image_ref_mut());
    multiply_alpha(pixmap.data_mut().as_rgba_mut());

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_color_matrix(
    fe: &crate::svg_engine::usvg::filter::ColorMatrix,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    input: Image,
) -> Result<Image, Error> {
    let mut pixmap = input.into_color_space(cs)?.take()?;

    demultiply_alpha(pixmap.data_mut().as_rgba_mut());
    color_matrix::apply(fe.kind(), pixmap.as_image_ref_mut());
    multiply_alpha(pixmap.data_mut().as_rgba_mut());

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_convolve_matrix(
    fe: &crate::svg_engine::usvg::filter::ConvolveMatrix,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    input: Image,
) -> Result<Image, Error> {
    let mut pixmap = input.into_color_space(cs)?.take()?;

    if fe.preserve_alpha() {
        demultiply_alpha(pixmap.data_mut().as_rgba_mut());
    }

    convolve_matrix::apply(fe, pixmap.as_image_ref_mut());

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_morphology(
    fe: &crate::svg_engine::usvg::filter::Morphology,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    input: Image,
) -> Result<Image, Error> {
    let (rx, ry) = scale_coordinates(fe.radius_x().get(), fe.radius_y().get(), ts);
    if !rx.is_finite() || !ry.is_finite() {
        return Err(Error::InvalidRegion);
    }
    if rx == 0.0 && ry == 0.0 {
        return Ok(input);
    }
    let mut pixmap = input.into_color_space(cs)?.take()?;
    morphology::apply(fe.operator(), rx, ry, pixmap.as_image_ref_mut());

    Ok(Image::from_image(pixmap, cs))
}
