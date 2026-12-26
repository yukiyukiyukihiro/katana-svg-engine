/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::ApproxEqUlps;
use crate::svg_engine::usvg::parser::converter;
use crate::svg_engine::usvg::parser::svgtree::{AId, SvgNode};

const DASH_TOLERANCE_ULPS: i32 = 4;

/* WHY: 線の破線パターンは SVG の規則に従って解決する。 */
pub(super) fn conv_dasharray(node: SvgNode, state: &converter::State) -> Option<Vec<f32>> {
    let node = node
        .ancestors()
        .find(|n| n.has_attribute(AId::StrokeDasharray))?;
    let list = super::super::units::convert_list(node, AId::StrokeDasharray, state)?;

    /* WHY: 負の長さを含むパターンは無効。 */
    if list.iter().any(|n| n.is_sign_negative()) {
        return None;
    }

    /* WHY: 合計がゼロなら破線を指定していない場合と同様に扱う。 */
    if dasharray_is_zero(&list) {
        return None;
    }

    /* WHY: 奇数個の長さは繰り返して線と空白の組を揃える。 */
    if list.len() % 2 != 0 {
        let mut tmp_list = list.clone();
        tmp_list.extend_from_slice(&list);
        return Some(tmp_list);
    }

    Some(list)
}

fn dasharray_is_zero(list: &[f32]) -> bool {
    /* WHY: 加算時の精度と順序を保つため個別に積算する。 */
    let mut sum: f32 = 0.0;
    for n in list.iter() {
        sum += *n;
    }
    sum.approx_eq_ulps(&0.0, DASH_TOLERANCE_ULPS)
}
