/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

/* Based on https://github.com/fschutt/fastblur */

#![allow(clippy::needless_range_loop)]

use super::ImageRefMut;

mod coefficients;
mod edges;
mod line;
use line::{BlurLineSpec, blur_line};

/// Applies a box blur.
///
/// Input image pixels should have a **premultiplied alpha**.
///
/// A negative or zero `sigma_x`/`sigma_y` will disable the blur along that axis.
///
/// # Allocations
///
/// This method will allocate a copy of the `src` image as a back buffer.
pub(super) fn apply(sigma_x: f64, sigma_y: f64, mut src: ImageRefMut) {
    let boxes_horz = coefficients::create_box_gauss(sigma_x as f32);
    let boxes_vert = coefficients::create_box_gauss(sigma_y as f32);
    let mut backbuf = src.data.to_vec();
    let mut backbuf = ImageRefMut::new(src.width, src.height, &mut backbuf);

    for (box_size_horz, box_size_vert) in boxes_horz.iter().zip(boxes_vert.iter()) {
        let radius_horz = ((box_size_horz - 1) / 2) as usize;
        let radius_vert = ((box_size_vert - 1) / 2) as usize;
        box_blur_impl(radius_horz, radius_vert, &mut backbuf, &mut src);
    }
}

#[inline]
fn box_blur_impl(
    blur_radius_horz: usize,
    blur_radius_vert: usize,
    backbuf: &mut ImageRefMut,
    frontbuf: &mut ImageRefMut,
) {
    box_blur_vert(blur_radius_vert, frontbuf, backbuf);
    box_blur_horz(blur_radius_horz, backbuf, frontbuf);
}

#[inline]
fn box_blur_vert(blur_radius: usize, backbuf: &ImageRefMut, frontbuf: &mut ImageRefMut) {
    if blur_radius == 0 {
        frontbuf.data.copy_from_slice(backbuf.data);
        return;
    }
    let width = backbuf.width as usize;
    let height = backbuf.height as usize;
    let spec = BlurLineSpec::new(height, width, blur_radius);
    for i in 0..width {
        let start = i;
        let end = i + width * (height - 1);
        blur_line(&spec, start, end, backbuf, frontbuf);
    }
}

#[inline]
fn box_blur_horz(blur_radius: usize, backbuf: &ImageRefMut, frontbuf: &mut ImageRefMut) {
    if blur_radius == 0 {
        frontbuf.data.copy_from_slice(backbuf.data);
        return;
    }
    let width = backbuf.width as usize;
    let height = backbuf.height as usize;
    let spec = BlurLineSpec::new(width, 1, blur_radius);
    for i in 0..height {
        let start = i * width;
        let end = (i + 1) * width - 1;
        blur_line(&spec, start, end, backbuf, frontbuf);
    }
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../src/svg_engine_box_blur_axis_regression_tests.rs"
);
