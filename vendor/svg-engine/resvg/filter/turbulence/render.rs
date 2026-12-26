/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::TILE_COMPONENTS;
const GEOMETRY_COMPONENTS: usize = 4;
const ALPHA_CHANNEL: usize = 3;
use super::{ImageRefMut, init, turbulence, turbulence_sample};

/// Applies a turbulence filter.
///
/// `dest` image pixels will have an **unpremultiplied alpha**.
///
/// - `offset_x` and `offset_y` indicate filter region offset.
/// - `sx` and `sy` indicate canvas scale.
pub(in crate::svg_engine::resvg::filter) fn apply(
    offset_x: f64,
    offset_y: f64,
    sx: f64,
    sy: f64,
    base_frequency_x: f64,
    base_frequency_y: f64,
    num_octaves: u32,
    seed: i32,
    stitch_tiles: bool,
    fractal_noise: bool,
    dest: ImageRefMut,
) {
    let (lattice_selector, gradient) = init(seed);
    let width = dest.width;
    let height = dest.height;
    let mut x = 0;
    let mut y = 0;
    for pixel in dest.data.iter_mut() {
        let turb = |channel| {
            turbulence_channel(
                channel,
                [x as f64, y as f64, width as f64, height as f64],
                [offset_x, offset_y, sx, sy],
                [base_frequency_x, base_frequency_y],
                num_octaves,
                fractal_noise,
                stitch_tiles,
                &lattice_selector,
                &gradient,
            )
        };

        paint_turbulence_pixel(pixel, turb);

        x += 1;
        if x == dest.width {
            x = 0;
            y += 1;
        }
    }
}

fn paint_turbulence_pixel(pixel: &mut rgb::RGBA8, channel: impl Fn(usize) -> u8) {
    pixel.r = channel(0);
    pixel.g = channel(1);
    pixel.b = channel(2);
    pixel.a = channel(ALPHA_CHANNEL);
}

fn turbulence_channel(
    channel: usize,
    tile: [f64; TILE_COMPONENTS],
    geometry: [f64; GEOMETRY_COMPONENTS],
    frequency: [f64; 2],
    num_octaves: u32,
    fractal_noise: bool,
    stitch_tiles: bool,
    lattice_selector: &[usize],
    gradient: &[Vec<Vec<f64>>],
) -> u8 {
    let [x, y, width, height] = tile;
    let [offset_x, offset_y, sx, sy] = geometry;
    let [base_frequency_x, base_frequency_y] = frequency;
    let (tx, ty) = ((x + offset_x) / sx, (y + offset_y) / sy);
    let n = turbulence(
        channel,
        tx,
        ty,
        x,
        y,
        width,
        height,
        base_frequency_x,
        base_frequency_y,
        num_octaves,
        fractal_noise,
        stitch_tiles,
        lattice_selector,
        gradient,
    );
    turbulence_sample(n, fractal_noise)
}
