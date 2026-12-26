/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

pub(super) const RAND_M: i32 = 2147483647;
pub(super) const RAND_A: i32 = 16807;
pub(super) const RAND_Q: i32 = 127773;
pub(super) const RAND_R: i32 = 2836;
pub(super) const B_SIZE: usize = 0x100;
pub(super) const B_SIZE_32: i32 = 0x100;
pub(super) const BM: i32 = 0xff;
pub(super) const PERLIN_N: i32 = 0x1000;
pub(super) const NOISE_CHANNELS: usize = 4;
pub(super) const GRADIENT_COMPONENTS: usize = 2;
pub(super) const NOISE_TABLE_PADDING: usize = 2;
pub(super) const B_LEN: usize = B_SIZE + B_SIZE + NOISE_TABLE_PADDING;
pub(super) const OCTAVE_SCALE: f64 = 2.0;
pub(super) const COLOR_SCALE: f64 = 255.0;
pub(super) const FRACTAL_DIVISOR: f64 = 2.0;
pub(super) const ROUNDING_OFFSET: f64 = 0.5;

#[derive(Clone, Copy)]
pub(super) struct StitchInfo {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) wrap_x: i32,
    pub(super) wrap_y: i32,
}
