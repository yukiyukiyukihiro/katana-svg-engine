/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::ApproxZeroUlps;

const FREQUENCY_TOLERANCE_ULPS: i64 = 4;

use super::{PERLIN_N, ROUNDING_OFFSET, StitchInfo, TILE_COMPONENTS};

pub(super) fn advance_stitch(stitch: &mut StitchInfo) {
    /* WHY: PerlinNの前に減算してから乗算し、後で加算する順序を保つと、1回の減算に簡約できる。 */
    stitch.width *= 2;
    stitch.wrap_x = 2 * stitch.wrap_x - PERLIN_N;
    stitch.height *= 2;
    stitch.wrap_y = 2 * stitch.wrap_y - PERLIN_N;
}

fn adjust_stitch_frequency(frequency: &mut f64, tile_size: f64) {
    if !frequency.approx_zero_ulps(FREQUENCY_TOLERANCE_ULPS) {
        let lo_freq = (tile_size * *frequency).floor() / tile_size;
        let hi_freq = (tile_size * *frequency).ceil() / tile_size;
        if *frequency / lo_freq < hi_freq / *frequency {
            *frequency = lo_freq;
        } else {
            *frequency = hi_freq;
        }
    }
}

pub(super) fn initial_stitch(
    tile: [f64; TILE_COMPONENTS],
    base_freq_x: &mut f64,
    base_freq_y: &mut f64,
) -> StitchInfo {
    let [tile_x, tile_y, tile_width, tile_height] = tile;
    adjust_stitch_frequency(base_freq_x, tile_width);
    adjust_stitch_frequency(base_freq_y, tile_height);
    let width = (tile_width * *base_freq_x + ROUNDING_OFFSET) as i32;
    let height = (tile_height * *base_freq_y + ROUNDING_OFFSET) as i32;
    let wrap_x = (tile_x * *base_freq_x + PERLIN_N as f64 + width as f64) as i32;
    let wrap_y = (tile_y * *base_freq_y + PERLIN_N as f64 + height as f64) as i32;
    StitchInfo {
        width,
        height,
        wrap_x,
        wrap_y,
    }
}
