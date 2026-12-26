/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::parser::converter::SvgColorExt;
use crate::svg_engine::usvg::parser::svgtree::{AId, EId, SvgNode};
use crate::svg_engine::usvg::{ApproxEqUlps, Opacity, Stop, StopOffset};
use std::str::FromStr;
use svgtypes::{Length, LengthUnit as Unit};

const STOP_TOLERANCE_ULPS: i32 = 4;
const CONSECUTIVE_STOPS: usize = 3;

pub(super) fn convert_stops(grad: SvgNode) -> Vec<Stop> {
    let mut stops = read_gradient_stops(grad);
    remove_middle_equal_stops(&mut stops);
    separate_zero_stops(&mut stops);
    shift_equal_stops(&mut stops);
    stops
}

fn read_gradient_stops(grad: SvgNode) -> Vec<Stop> {
    let mut stops = Vec::new();
    let mut prev_offset = Length::zero();
    for stop in grad.children() {
        if stop.tag_name() != Some(EId::Stop) {
            log::warn!("Invalid gradient child: '{:?}'.", stop.tag_name().unwrap());
            continue;
        }
        stops.push(read_gradient_stop(stop, &mut prev_offset));
    }
    stops
}

fn read_gradient_stop(stop: SvgNode, prev_offset: &mut Length) -> Stop {
    /* WHY: オフセットには数値と百分率の両方を指定できる。 */
    let offset = stop.attribute(AId::Offset).unwrap_or(*prev_offset);
    let offset = match offset.unit {
        Unit::None => offset.number,
        Unit::Percent => offset.number / 100.0,
        _ => prev_offset.number,
    };
    *prev_offset = Length::new_number(offset);
    let offset = crate::svg_engine::usvg::f32_bound(0.0, offset as f32, 1.0);
    let (color, opacity) = gradient_stop_color(stop).split_alpha();
    let stop_opacity = stop
        .attribute::<Opacity>(AId::StopOpacity)
        .unwrap_or(Opacity::ONE);
    Stop {
        offset: StopOffset::new_clamped(offset),
        color,
        opacity: opacity * stop_opacity,
    }
}

fn gradient_stop_color(stop: SvgNode) -> svgtypes::Color {
    match stop.attribute(AId::StopColor) {
        Some("currentColor") => stop
            .find_attribute(AId::Color)
            .unwrap_or_else(svgtypes::Color::black),
        Some(value) => svgtypes::Color::from_str(value).unwrap_or_else(|_| {
            log::warn!("Failed to parse stop-color value: '{}'.", value);
            svgtypes::Color::black()
        }),
        _ => svgtypes::Color::black(),
    }
}

fn remove_middle_equal_stops(stops: &mut Vec<Stop>) {
    /* WHY: 同一位置に停止色が連続するときは最初と最後を保持する。 */
    if stops.len() >= CONSECUTIVE_STOPS {
        let mut i = 0;
        while i < stops.len() - 2 {
            let offset1 = stops[i + 0].offset.get();
            let offset2 = stops[i + 1].offset.get();
            let offset3 = stops[i + 2].offset.get();

            if offset1.approx_eq_ulps(&offset2, STOP_TOLERANCE_ULPS)
                && offset2.approx_eq_ulps(&offset3, STOP_TOLERANCE_ULPS)
            {
                /* WHY: 連続する三つの停止色の中央を取り除く。 */
                stops.remove(i + 1);
            } else {
                i += 1;
            }
        }
    }
}

fn separate_zero_stops(stops: &mut [Stop]) {
    /* WHY: 先頭で重なるゼロ位置の停止色を分離する。 */
    if stops.len() >= 2 {
        let mut i = 0;
        while i < stops.len() - 1 {
            let offset1 = stops[i + 0].offset.get();
            let offset2 = stops[i + 1].offset.get();

            if offset1.approx_eq_ulps(&0.0, STOP_TOLERANCE_ULPS)
                && offset2.approx_eq_ulps(&0.0, STOP_TOLERANCE_ULPS)
            {
                stops[i + 1].offset = StopOffset::new_clamped(offset1 + f32::EPSILON);
            }

            i += 1;
        }
    }
}

fn shift_equal_stops(stops: &mut [Stop]) {
    /* WHY: 隣接する同一位置の停止色に差をつける。 */
    {
        let mut i = 1;
        while i < stops.len() {
            let offset1 = stops[i - 1].offset.get();
            let offset2 = stops[i - 0].offset.get();

            /* WHY: 停止位置が逆順か同一のときだけ隣接位置を補正する。 */
            if offset1 > offset2 || offset1.approx_eq_ulps(&offset2, STOP_TOLERANCE_ULPS) {
                /* WHY: 直前の停止位置をわずかに戻して順序を保つ。 */
                let new_offset = offset1 - f32::EPSILON;
                stops[i - 1].offset = StopOffset::new_clamped(new_offset);
                stops[i - 0].offset = StopOffset::new_clamped(offset1);
            }

            i += 1;
        }
    }
}
