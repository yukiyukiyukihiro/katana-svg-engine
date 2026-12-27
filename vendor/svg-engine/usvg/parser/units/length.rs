/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use svgtypes::{Length, LengthUnit as Unit};

/* WHY: CSSの絶対単位を集約し、変換経路ごとの演算順と丸め結果を保つ。 */
const CM_PER_INCH: f32 = 2.54;
const MM_PER_INCH: f32 = 25.4;
const PT_PER_INCH: f32 = 72.0;
const PC_PER_INCH: f32 = 6.0;

/* WHY: 相対単位と百分率の基準は属性によって異なる。必要なものだけを遅延評価する。 */
pub(super) fn resolve_length(
    length: Length,
    dpi: f32,
    em: impl FnOnce() -> f32,
    ex: impl FnOnce() -> f32,
    percent: impl FnOnce() -> f32,
) -> f32 {
    let n = length.number as f32;
    match length.unit {
        Unit::None | Unit::Px => n,
        Unit::Em => n * em(),
        Unit::Ex => n * ex(),
        Unit::In => n * dpi,
        Unit::Cm => n * dpi / CM_PER_INCH,
        Unit::Mm => n * dpi / MM_PER_INCH,
        Unit::Pt => n * dpi / PT_PER_INCH,
        Unit::Pc => n * dpi / PC_PER_INCH,
        Unit::Percent => percent(),
    }
}
