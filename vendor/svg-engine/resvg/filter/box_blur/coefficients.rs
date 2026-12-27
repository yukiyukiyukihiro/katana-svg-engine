/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

const STEPS: usize = 5;
const IDEAL_WIDTH_FACTOR: f32 = 12.0;
const WIDTH_CORRECTION: f32 = 4.0;
const WIDTH_OFFSET: f32 = 3.0;

#[inline(never)]
pub(super) fn create_box_gauss(sigma: f32) -> [i32; STEPS] {
    if sigma > 0.0 {
        let n_float = STEPS as f32;

        /* WHY: ガウス近似の理想幅は fastblur の原式と同じ演算順を保つ。 */
        let w_ideal = (IDEAL_WIDTH_FACTOR * sigma * sigma / n_float).sqrt() + 1.0;
        let mut wl = w_ideal.floor() as i32;
        if wl % 2 == 0 {
            wl -= 1;
        }

        let wu = wl + 2;

        let wl_float = wl as f32;
        let m_ideal = (IDEAL_WIDTH_FACTOR * sigma * sigma
            - n_float * wl_float * wl_float
            - WIDTH_CORRECTION * n_float * wl_float
            - WIDTH_OFFSET * n_float)
            / (-WIDTH_CORRECTION * wl_float - WIDTH_CORRECTION);
        let m = m_ideal.round() as usize;

        box_sizes(wl, wu, m)
    } else {
        [1; STEPS]
    }
}

fn box_sizes(wl: i32, wu: i32, m: usize) -> [i32; STEPS] {
    let mut sizes = [0; STEPS];
    for i in 0..STEPS {
        sizes[i] = if i < m { wl } else { wu };
    }
    sizes
}
