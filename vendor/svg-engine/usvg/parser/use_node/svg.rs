/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use svgtypes::{Length, LengthUnit};

use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use super::{clip_element, convert_children, get_clip_rect};
use crate::svg_engine::usvg::{Group, Node, NonZeroRect, Size, Transform, ViewBox};

pub(in crate::svg_engine::usvg::parser) fn convert_svg(
    node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    let viewport = override_use_size(use_node_size(node, state), state);
    if viewport.0 == 0.0 || viewport.1 == 0.0 {
        return;
    }
    /* WHY: clipPath生成前に元のtransformを保存しておく必要がある。 */
    let mut orig_ts = node.resolve_transform(AId::Transform, state);
    let mut new_ts = Transform::default();

    let x = node.convert_user_length(AId::X, state, Length::zero());
    let y = node.convert_user_length(AId::Y, state, Length::zero());
    new_ts = new_ts.pre_translate(x, y);

    if let Some(ts) = viewbox_transform(node, viewport) {
        new_ts = new_ts.pre_concat(ts);
    }

    let new_state = nested_svg_state(node, x, y, state, viewport);

    if let Some(clip_rect) = get_clip_rect(node, node, state, viewport) {
        let mut g = clip_element(node, clip_rect, orig_ts, state, cache);
        g.abs_transform = parent.abs_transform.pre_concat(orig_ts);
        convert_children(node, new_ts, &new_state, cache, false, &mut g);
        g.calculate_bounding_boxes();
        parent.children.push(Node::Group(Box::new(g)));
    } else {
        orig_ts = orig_ts.pre_concat(new_ts);
        convert_children(node, orig_ts, &new_state, cache, false, parent);
    }
}

fn nested_svg_state<'a>(
    node: SvgNode,
    x: f32,
    y: f32,
    state: &converter::State<'a>,
    viewport: (f32, f32),
) -> converter::State<'a> {
    let mut nested = state.clone();
    nested.view_box = if let Some(view_box) = node.parse_viewbox() {
        view_box
    } else {
        let (width, height) = viewport;
        NonZeroRect::from_xywh(x, y, width, height).unwrap_or(state.view_box)
    };
    nested
}

pub(super) fn use_node_size(node: SvgNode, state: &converter::State) -> (f32, f32) {
    let def = Length::new(100.0, LengthUnit::Percent);
    let w = node.convert_user_length(AId::Width, state, def);
    let h = node.convert_user_length(AId::Height, state, def);
    (w, h)
}

pub(super) fn viewbox_transform(linked: SvgNode, viewport: (f32, f32)) -> Option<Transform> {
    let (w, h) = viewport;
    let size = Size::from_wh(w, h)?;
    let rect = linked.parse_viewbox()?;
    let aspect = linked
        .attribute(AId::PreserveAspectRatio)
        .unwrap_or_default();
    let view_box = ViewBox { rect, aspect };

    Some(view_box.to_transform(size))
}

pub(super) fn override_use_size(
    (width, height): (f32, f32),
    state: &converter::State,
) -> (f32, f32) {
    /* WHY: useの各軸指定を、参照するSVGの対応する寸法へ適用する。 */
    (
        state.use_size.0.unwrap_or(width),
        state.use_size.1.unwrap_or(height),
    )
}
