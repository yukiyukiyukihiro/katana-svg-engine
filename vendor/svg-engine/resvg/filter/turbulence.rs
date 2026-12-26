/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

#![allow(clippy::needless_range_loop)]

use super::{ImageRefMut, f32_bound};

const TILE_COMPONENTS: usize = 4;

mod constants;
mod noise;
mod render;
mod stitch;
mod tables;

use constants::{
    B_LEN, B_SIZE, B_SIZE_32, BM, COLOR_SCALE, FRACTAL_DIVISOR, GRADIENT_COMPONENTS,
    NOISE_CHANNELS, NOISE_TABLE_PADDING, OCTAVE_SCALE, PERLIN_N, RAND_A, RAND_M, RAND_Q, RAND_R,
    ROUNDING_OFFSET, StitchInfo,
};
use noise::{turbulence, turbulence_sample};
use stitch::{advance_stitch, initial_stitch};
use tables::init;

pub(super) use render::apply;
