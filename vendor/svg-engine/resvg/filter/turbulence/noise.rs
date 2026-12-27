/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    BM, COLOR_SCALE, FRACTAL_DIVISOR, OCTAVE_SCALE, PERLIN_N, ROUNDING_OFFSET, StitchInfo,
    advance_stitch, initial_stitch,
};

pub(super) fn turbulence(
    color_channel: usize,
    mut x: f64,
    mut y: f64,
    tile_x: f64,
    tile_y: f64,
    tile_width: f64,
    tile_height: f64,
    mut base_freq_x: f64,
    mut base_freq_y: f64,
    num_octaves: u32,
    fractal_sum: bool,
    do_stitching: bool,
    lattice_selector: &[usize],
    gradient: &[Vec<Vec<f64>>],
) -> f64 {
    /* WHY: stitching時だけtile境界に合わせてbase frequencyを調整する。 */
    let mut stitch = if do_stitching {
        Some(initial_stitch(
            [tile_x, tile_y, tile_width, tile_height],
            &mut base_freq_x,
            &mut base_freq_y,
        ))
    } else {
        None
    };

    let mut sum = 0.0;
    x *= base_freq_x;
    y *= base_freq_y;
    let mut ratio = 1.0;
    for _ in 0..num_octaves {
        let noise = noise2(color_channel, x, y, lattice_selector, gradient, stitch);
        let noise = if fractal_sum { noise } else { noise.abs() };
        sum += noise / ratio;
        x *= OCTAVE_SCALE;
        y *= OCTAVE_SCALE;
        ratio *= OCTAVE_SCALE;

        if let Some(ref mut stitch) = stitch {
            advance_stitch(stitch);
        }
    }

    sum
}

pub(super) fn turbulence_sample(n: f64, fractal_noise: bool) -> u8 {
    let n = if fractal_noise {
        (n * COLOR_SCALE + COLOR_SCALE) / FRACTAL_DIVISOR
    } else {
        n * COLOR_SCALE
    };
    (super::f32_bound(0.0, n as f32, COLOR_SCALE as f32) + ROUNDING_OFFSET as f32) as u8
}

const CELL_CORNERS: usize = 4;
const AXIS_OFFSETS: usize = 4;

fn lattice_axis(value: f64) -> (i32, i32, f64, f64) {
    let t = value + PERLIN_N as f64;
    let base = t as i32;
    let offset = t - t as i64 as f64;
    (base, base + 1, offset, offset - 1.0)
}

fn noise2(
    color_channel: usize,
    x: f64,
    y: f64,
    lattice_selector: &[usize],
    gradient: &[Vec<Vec<f64>>],
    stitch_info: Option<StitchInfo>,
) -> f64 {
    let (mut bx0, mut bx1, rx0, rx1) = lattice_axis(x);
    let (mut by0, mut by1, ry0, ry1) = lattice_axis(y);

    /* WHY: stitching時は各lattice点をtile境界へwrapして周期性を保つ。 */
    if let Some(info) = stitch_info {
        wrap_lattice(&mut bx0, &mut bx1, info.wrap_x, info.width);
        wrap_lattice(&mut by0, &mut by1, info.wrap_y, info.height);
    }

    bx0 &= BM;
    bx1 &= BM;
    by0 &= BM;
    by1 &= BM;
    let i = lattice_selector[bx0 as usize];
    let j = lattice_selector[bx1 as usize];
    let b00 = lattice_selector[i + by0 as usize];
    let b10 = lattice_selector[j + by0 as usize];
    let b01 = lattice_selector[i + by1 as usize];
    let b11 = lattice_selector[j + by1 as usize];
    interpolate_noise(
        color_channel,
        [b00, b10, b01, b11],
        [rx0, rx1, ry0, ry1],
        gradient,
    )
}

fn interpolate_noise(
    color_channel: usize,
    indices: [usize; CELL_CORNERS],
    offsets: [f64; AXIS_OFFSETS],
    gradient: &[Vec<Vec<f64>>],
) -> f64 {
    let [b00, b10, b01, b11] = indices;
    let [rx0, rx1, ry0, ry1] = offsets;
    let sx = s_curve(rx0);
    let sy = s_curve(ry0);
    let q = &gradient[color_channel][b00];
    let u = rx0 * q[0] + ry0 * q[1];
    let q = &gradient[color_channel][b10];
    let v = rx1 * q[0] + ry0 * q[1];
    let a = lerp(sx, u, v);
    let q = &gradient[color_channel][b01];
    let u = rx0 * q[0] + ry1 * q[1];
    let q = &gradient[color_channel][b11];
    let v = rx1 * q[0] + ry1 * q[1];
    let b = lerp(sx, u, v);
    lerp(sy, a, b)
}

fn wrap_lattice(first: &mut i32, second: &mut i32, wrap: i32, extent: i32) {
    if *first >= wrap {
        *first -= extent;
    }
    if *second >= wrap {
        *second -= extent;
    }
}

#[inline]
fn s_curve(t: f64) -> f64 {
    const SMOOTHSTEP_QUADRATIC: f64 = 3.0;
    t * t * (SMOOTHSTEP_QUADRATIC - 2.0 * t)
}

#[inline]
fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}
