/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    B_LEN, B_SIZE, B_SIZE_32, GRADIENT_COMPONENTS, NOISE_CHANNELS, NOISE_TABLE_PADDING, RAND_A,
    RAND_M, RAND_Q, RAND_R,
};

pub(super) fn init(mut seed: i32) -> (Vec<usize>, Vec<Vec<Vec<f64>>>) {
    let mut lattice_selector = vec![0; B_LEN];
    let mut gradient = vec![vec![vec![0.0; GRADIENT_COMPONENTS]; B_LEN]; NOISE_CHANNELS];

    if seed <= 0 {
        seed = -seed % (RAND_M - 1) + 1;
    }

    if seed > RAND_M - 1 {
        seed = RAND_M - 1;
    }

    seed = initialize_gradients(seed, &mut lattice_selector, &mut gradient);

    for i in (1..B_SIZE).rev() {
        let k = lattice_selector[i];
        seed = random(seed);
        let j = (seed % B_SIZE_32) as usize;
        lattice_selector[i] = lattice_selector[j];
        lattice_selector[j] = k;
    }

    extend_noise_tables(&mut lattice_selector, &mut gradient);
    (lattice_selector, gradient)
}

fn extend_noise_tables(lattice_selector: &mut [usize], gradient: &mut [Vec<Vec<f64>>]) {
    for i in 0..B_SIZE + NOISE_TABLE_PADDING {
        lattice_selector[B_SIZE + i] = lattice_selector[i];
        for g in gradient.iter_mut().take(NOISE_CHANNELS) {
            for j in 0..GRADIENT_COMPONENTS {
                g[B_SIZE + i][j] = g[i][j];
            }
        }
    }
}

fn initialize_gradients(
    mut seed: i32,
    lattice_selector: &mut [usize],
    gradient: &mut [Vec<Vec<f64>>],
) -> i32 {
    for k in 0..NOISE_CHANNELS {
        for i in 0..B_SIZE {
            lattice_selector[i] = i;
            for j in 0..GRADIENT_COMPONENTS {
                seed = random(seed);
                gradient[k][i][j] =
                    ((seed % (B_SIZE_32 + B_SIZE_32)) - B_SIZE_32) as f64 / B_SIZE_32 as f64;
            }

            let s = (gradient[k][i][0] * gradient[k][i][0] + gradient[k][i][1] * gradient[k][i][1])
                .sqrt();

            gradient[k][i][0] /= s;
            gradient[k][i][1] /= s;
        }
    }

    seed
}

fn random(seed: i32) -> i32 {
    let mut result = RAND_A * (seed % RAND_Q) - RAND_R * (seed / RAND_Q);
    if result <= 0 {
        result += RAND_M;
    }

    result
}
