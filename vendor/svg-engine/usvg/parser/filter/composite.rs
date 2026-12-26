/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, SvgNode};
use super::input::resolve_input;
use crate::svg_engine::usvg::ApproxZeroUlps;
use crate::svg_engine::usvg::NonZeroF32;
use crate::svg_engine::usvg::filter::{
    Composite, CompositeOperator, ConvolveMatrix, ConvolveMatrixData, EdgeMode, Kind, Primitive,
};

const DEFAULT_ORDER: u32 = 3;
const KERNEL_PRECISION: f32 = 1_000_000.0;
const DIVISOR_TOLERANCE_ULPS: i32 = 4;

pub(super) fn convert_composite(fe: SvgNode, primitives: &[Primitive]) -> Kind {
    let operator = match fe.attribute(AId::Operator).unwrap_or("over") {
        "in" => CompositeOperator::In,
        "out" => CompositeOperator::Out,
        "atop" => CompositeOperator::Atop,
        "xor" => CompositeOperator::Xor,
        "lighter" => CompositeOperator::Lighter,
        "arithmetic" => CompositeOperator::Arithmetic {
            k1: fe.attribute(AId::K1).unwrap_or(0.0),
            k2: fe.attribute(AId::K2).unwrap_or(0.0),
            k3: fe.attribute(AId::K3).unwrap_or(0.0),
            k4: fe.attribute(AId::K4).unwrap_or(0.0),
        },
        _ => CompositeOperator::Over,
    };

    let input1 = resolve_input(fe, AId::In, primitives);
    let input2 = resolve_input(fe, AId::In2, primitives);

    Kind::Composite(Composite {
        operator,
        input1,
        input2,
    })
}

pub(super) fn convert_convolve_matrix(fe: SvgNode, primitives: &[Primitive]) -> Option<Kind> {
    let (order_x, order_y) = convolve_order(fe);
    let matrix = convolve_kernel(fe, order_x, order_y);
    let divisor = convolve_divisor(fe, &matrix)?;
    let bias = fe.attribute(AId::Bias).unwrap_or(0.0);
    let target_x = parse_convolve_target(fe.attribute(AId::TargetX), order_x)?;
    let target_y = parse_convolve_target(fe.attribute(AId::TargetY), order_y)?;
    let kernel_matrix = ConvolveMatrixData::new(target_x, target_y, order_x, order_y, matrix)?;
    let edge_mode = match fe.attribute(AId::EdgeMode).unwrap_or("duplicate") {
        "none" => EdgeMode::None,
        "wrap" => EdgeMode::Wrap,
        _ => EdgeMode::Duplicate,
    };
    let preserve_alpha = fe.attribute(AId::PreserveAlpha).unwrap_or("false") == "true";
    Some(Kind::ConvolveMatrix(ConvolveMatrix {
        input: resolve_input(fe, AId::In, primitives),
        matrix: kernel_matrix,
        divisor: NonZeroF32::new(divisor).unwrap(),
        bias,
        edge_mode,
        preserve_alpha,
    }))
}

fn convolve_order(fe: SvgNode) -> (u32, u32) {
    let mut order_x = DEFAULT_ORDER;
    let mut order_y = DEFAULT_ORDER;
    if let Some(value) = fe.attribute::<&str>(AId::Order) {
        let mut s = svgtypes::NumberListParser::from(value);
        let x = s
            .next()
            .and_then(|a| a.ok())
            .map(|n| n as i32)
            .unwrap_or(DEFAULT_ORDER as i32);
        let y = s.next().and_then(|a| a.ok()).map(|n| n as i32).unwrap_or(x);
        if x > 0 && y > 0 {
            order_x = x as u32;
            order_y = y as u32;
        }
    }

    (order_x, order_y)
}

fn convolve_kernel(fe: SvgNode, order_x: u32, order_y: u32) -> Vec<f32> {
    let mut matrix = Vec::new();
    if let Some(list) = fe.attribute::<Vec<f32>>(AId::KernelMatrix) {
        if list.len() == (order_x * order_y) as usize {
            matrix = list;
        }
    }

    matrix
}

fn convolve_divisor(fe: SvgNode, matrix: &[f32]) -> Option<f32> {
    let mut kernel_sum: f32 = matrix.iter().sum();
    /* WHY: 丸め誤差を抑えてから除数を判定する。 */
    kernel_sum = (kernel_sum * KERNEL_PRECISION).round() / KERNEL_PRECISION;
    if kernel_sum.approx_zero_ulps(DIVISOR_TOLERANCE_ULPS) {
        kernel_sum = 1.0;
    }

    let divisor = fe.attribute(AId::Divisor).unwrap_or(kernel_sum);
    if divisor.approx_zero_ulps(DIVISOR_TOLERANCE_ULPS) {
        return None;
    }

    Some(divisor)
}

fn parse_convolve_target(target: Option<f32>, order: u32) -> Option<u32> {
    let default_target = (order as f32 / 2.0).floor() as u32;
    let target = target.unwrap_or(default_target as f32) as i32;
    if target < 0 || target >= order as i32 {
        None
    } else {
        Some(target as u32)
    }
}
