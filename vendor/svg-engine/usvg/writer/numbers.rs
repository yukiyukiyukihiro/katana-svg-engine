/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::ApproxZeroUlps;
use std::io::Write;

pub(super) const ZERO_TOLERANCE_ULPS: i32 = 4;

static POW_VEC: &[f32] = &[
    1.0,
    10.0,
    100.0,
    1_000.0,
    10_000.0,
    100_000.0,
    1_000_000.0,
    10_000_000.0,
    100_000_000.0,
    1_000_000_000.0,
    10_000_000_000.0,
    100_000_000_000.0,
    1_000_000_000_000.0,
];

pub(super) fn write_num(num: f32, buf: &mut Vec<u8>, precision: u8) {
    /* WHY: 整数値は小数部なしで効率よく出力できる。 */
    if num.fract().approx_zero_ulps(ZERO_TOLERANCE_ULPS) {
        write!(buf, "{}", num as i32).unwrap();
        return;
    }

    /* WHY: 浮動小数点の丸め誤差やビルド間の差が出力に残らないよう指定の精度に揃える。 */

    let v = (num * POW_VEC[precision as usize]).round() / POW_VEC[precision as usize];

    write!(buf, "{}", v).unwrap();
}
