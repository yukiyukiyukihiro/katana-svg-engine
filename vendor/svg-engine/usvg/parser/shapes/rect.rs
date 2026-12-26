/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use svgtypes::Length;
use tiny_skia_path::Path;

use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use super::super::units;
use super::geometry::PathBuilderExt;
use crate::svg_engine::usvg::{ApproxEqUlps, IsValidLength, Rect};

const RECT_RADIUS_DIVISOR: f32 = 2.0;
const ZERO_TOLERANCE_ULPS: i32 = 4;

pub(super) fn convert_rect(node: SvgNode, state: &converter::State) -> Option<Arc<Path>> {
    let (width, height) = rect_size(node, state)?;
    let x = node.convert_user_length(AId::X, state, Length::zero());
    let y = node.convert_user_length(AId::Y, state, Length::zero());
    let (mut rx, mut ry) = resolve_rx_ry(node, state);

    /* WHY: SVGの角丸半径は解決後に辺の半分を上限として扱う。 */
    if rx > width / RECT_RADIUS_DIVISOR {
        rx = width / RECT_RADIUS_DIVISOR;
    }
    if ry > height / RECT_RADIUS_DIVISOR {
        ry = height / RECT_RADIUS_DIVISOR;
    }

    let path = rect_path(x, y, width, height, rx, ry)?;
    Some(Arc::new(path))
}

fn rect_size(node: SvgNode, state: &converter::State) -> Option<(f32, f32)> {
    let width = node.convert_user_length(AId::Width, state, Length::zero());
    let height = node.convert_user_length(AId::Height, state, Length::zero());
    if !width.is_valid_length() {
        log::warn!(
            "Rect '{}' has an invalid 'width' value. Skipped.",
            node.element_id()
        );
        return None;
    }
    if !height.is_valid_length() {
        log::warn!(
            "Rect '{}' has an invalid 'height' value. Skipped.",
            node.element_id()
        );
        return None;
    }

    Some((width, height))
}

fn rect_path(x: f32, y: f32, width: f32, height: f32, rx: f32, ry: f32) -> Option<Path> {
    let path = if rx.approx_eq_ulps(&0.0, ZERO_TOLERANCE_ULPS) {
        tiny_skia_path::PathBuilder::from_rect(Rect::from_xywh(x, y, width, height)?)
    } else {
        let mut builder = tiny_skia_path::PathBuilder::new();
        builder.move_to(x + rx, y);
        builder.line_to(x + width - rx, y);
        builder.arc_to(rx, ry, 0.0, false, true, x + width, y + ry);
        builder.line_to(x + width, y + height - ry);
        builder.arc_to(rx, ry, 0.0, false, true, x + width - rx, y + height);
        builder.line_to(x + rx, y + height);
        builder.arc_to(rx, ry, 0.0, false, true, x, y + height - ry);
        builder.line_to(x, y + ry);
        builder.arc_to(rx, ry, 0.0, false, true, x + rx, y);
        builder.close();
        builder.finish()?
    };

    Some(path)
}

pub(super) fn resolve_rx_ry(node: SvgNode, state: &converter::State) -> (f32, f32) {
    let mut rx_opt = node.attribute::<Length>(AId::Rx);
    let mut ry_opt = node.attribute::<Length>(AId::Ry);
    if let Some(v) = rx_opt {
        if v.number.is_sign_negative() {
            rx_opt = None;
        }
    }
    if let Some(v) = ry_opt {
        if v.number.is_sign_negative() {
            ry_opt = None;
        }
    }
    resolve_rect_radii(node, state, rx_opt, ry_opt)
}

fn resolve_rect_radii(
    node: SvgNode,
    state: &converter::State,
    rx_opt: Option<Length>,
    ry_opt: Option<Length>,
) -> (f32, f32) {
    match (rx_opt, ry_opt) {
        (None, None) => (0.0, 0.0),
        (Some(rx), None) => {
            let rx = units::convert_user_length(rx, node, AId::Rx, state);
            (rx, rx)
        }
        (None, Some(ry)) => {
            let ry = units::convert_user_length(ry, node, AId::Ry, state);
            (ry, ry)
        }
        (Some(rx), Some(ry)) => (
            units::convert_user_length(rx, node, AId::Rx, state),
            units::convert_user_length(ry, node, AId::Ry, state),
        ),
    }
}
