/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::filter_pixel::{RGB_CHANNELS, RGBA_CHANNELS};
use super::{ImageRefMut, f32_bound};
use crate::svg_engine::usvg::filter::ColorMatrixKind as ColorMatrix;
use rgb::RGBA8;

/// Applies a color matrix filter.
///
/// Input image pixels should have an **unpremultiplied alpha**.
pub(super) fn apply(matrix: &ColorMatrix, src: ImageRefMut) {
    match matrix {
        ColorMatrix::Matrix(m) => apply_matrix(m, src),
        ColorMatrix::Saturate(v) => apply_saturate(v.get(), src),
        ColorMatrix::HueRotate(angle) => apply_hue_rotate(*angle, src),
        ColorMatrix::LuminanceToAlpha => apply_luminance(src),
    }
}

fn apply_matrix(m: &[f32], src: ImageRefMut) {
    const COLUMNS: usize = RGBA_CHANNELS + 1;
    let (rows, _) = m.as_chunks::<COLUMNS>();
    for pixel in src.data {
        let (r, g, b, a) = to_normalized_components(*pixel);
        let transform = |[cr, cg, cb, ca, bias]: [f32; COLUMNS]| {
            from_normalized(r * cr + g * cg + b * cb + a * ca + bias)
        };
        pixel.r = transform(rows[0]);
        pixel.g = transform(rows[1]);
        pixel.b = transform(rows[2]);
        pixel.a = transform(rows[RGBA_CHANNELS - 1]);
    }
}

/* WHY: SVG の彩度と色相回転で定義された係数を共有する。丸め差を避けるため補数も既定の値を使う。 */
const RED: f32 = 0.213;
const GREEN: f32 = 0.715;
const BLUE: f32 = 0.072;
const RED_COMPLEMENT: f32 = 0.787;
const GREEN_COMPLEMENT: f32 = 0.285;
const BLUE_COMPLEMENT: f32 = 0.928;
type RgbMatrix = [[f32; RGB_CHANNELS]; RGB_CHANNELS];

fn saturation(v: f32) -> RgbMatrix {
    [
        [RED + RED_COMPLEMENT * v, GREEN - GREEN * v, BLUE - BLUE * v],
        [RED - RED * v, GREEN + GREEN_COMPLEMENT * v, BLUE - BLUE * v],
        [RED - RED * v, GREEN - GREEN * v, BLUE + BLUE_COMPLEMENT * v],
    ]
}

fn apply_saturate(v: f32, src: ImageRefMut) {
    apply_rgb_matrix(saturation(v.max(0.0)), src);
}

fn apply_hue_rotate(angle: f32, src: ImageRefMut) {
    const HUE_GREEN_ROW: [f32; RGB_CHANNELS] = [0.143, 0.140, 0.283];
    let [gr, gg, gb] = HUE_GREEN_ROW;
    let angle = angle.to_radians();
    let [[rr, rg, rb], [r2, g2, b2], [br, bg, bb]] = saturation(angle.cos());
    let sin = angle.sin();
    let m = [
        [rr - RED * sin, rg - GREEN * sin, rb + BLUE_COMPLEMENT * sin],
        [r2 + gr * sin, g2 + gg * sin, b2 - gb * sin],
        [br - RED_COMPLEMENT * sin, bg + GREEN * sin, bb + BLUE * sin],
    ];
    apply_rgb_matrix(m, src);
}

fn apply_rgb_matrix([red, green, blue]: RgbMatrix, src: ImageRefMut) {
    for pixel in src.data {
        let (r, g, b, _) = to_normalized_components(*pixel);
        let transform =
            |[cr, cg, cb]: [f32; RGB_CHANNELS]| from_normalized(r * cr + g * cg + b * cb);
        pixel.r = transform(red);
        pixel.g = transform(green);
        pixel.b = transform(blue);
    }
}

fn apply_luminance(src: ImageRefMut) {
    const LUMINANCE_WEIGHTS: [f32; RGB_CHANNELS] = [0.2125, 0.7154, 0.0721];
    let [red, green, blue] = LUMINANCE_WEIGHTS;
    for pixel in src.data {
        let (r, g, b, _) = to_normalized_components(*pixel);

        let new_a = r * red + g * green + b * blue;

        pixel.r = 0;
        pixel.g = 0;
        pixel.b = 0;
        pixel.a = from_normalized(new_a);
    }
}

#[inline]
fn to_normalized_components(pixel: RGBA8) -> (f32, f32, f32, f32) {
    (
        pixel.r as f32 / f32::from(u8::MAX),
        pixel.g as f32 / f32::from(u8::MAX),
        pixel.b as f32 / f32::from(u8::MAX),
        pixel.a as f32 / f32::from(u8::MAX),
    )
}

#[inline]
fn from_normalized(c: f32) -> u8 {
    (f32_bound(0.0, c, 1.0) * f32::from(u8::MAX)) as u8
}
