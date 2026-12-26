/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use svgtypes::Length;
use tiny_skia_path::Path;

use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use super::geometry::PathBuilderExt;
use crate::svg_engine::usvg::IsValidLength;

const ARC_ROTATION: f32 = 0.0;
const ARC_LARGE: bool = false;
const ARC_SWEEP: bool = true;

pub(super) fn convert_circle(node: SvgNode, state: &converter::State) -> Option<Arc<Path>> {
    let cx = node.convert_user_length(AId::Cx, state, Length::zero());
    let cy = node.convert_user_length(AId::Cy, state, Length::zero());
    let r = node.convert_user_length(AId::R, state, Length::zero());
    if !r.is_valid_length() {
        log::warn!(
            "Circle '{}' has an invalid 'r' value. Skipped.",
            node.element_id()
        );
        return None;
    }
    ellipse_to_path(cx, cy, r, r)
}

pub(super) fn convert_ellipse(node: SvgNode, state: &converter::State) -> Option<Arc<Path>> {
    let cx = node.convert_user_length(AId::Cx, state, Length::zero());
    let cy = node.convert_user_length(AId::Cy, state, Length::zero());
    let (rx, ry) = super::rect::resolve_rx_ry(node, state);
    if !rx.is_valid_length() {
        log::warn!(
            "Ellipse '{}' has an invalid 'rx' value. Skipped.",
            node.element_id()
        );
        return None;
    }
    if !ry.is_valid_length() {
        log::warn!(
            "Ellipse '{}' has an invalid 'ry' value. Skipped.",
            node.element_id()
        );
        return None;
    }
    ellipse_to_path(cx, cy, rx, ry)
}

fn ellipse_to_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Arc<Path>> {
    let mut builder = tiny_skia_path::PathBuilder::new();
    builder.move_to(cx + rx, cy);
    builder.arc_to(rx, ry, ARC_ROTATION, ARC_LARGE, ARC_SWEEP, cx, cy + ry);
    builder.arc_to(rx, ry, ARC_ROTATION, ARC_LARGE, ARC_SWEEP, cx - rx, cy);
    builder.arc_to(rx, ry, ARC_ROTATION, ARC_LARGE, ARC_SWEEP, cx, cy - ry);
    builder.arc_to(rx, ry, ARC_ROTATION, ARC_LARGE, ARC_SWEEP, cx + rx, cy);
    builder.close();
    builder.finish().map(Arc::new)
}
