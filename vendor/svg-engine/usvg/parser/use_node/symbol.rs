/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use svgtypes::{Length, LengthUnit};

use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use super::{clip_element, convert_children, get_clip_rect, viewbox_transform};
use crate::svg_engine::usvg::{Group, Node, NonZeroRect, Transform};

pub(super) fn symbol_view_box(node: SvgNode, state: &converter::State) -> Option<NonZeroRect> {
    /* WHY: symbol内の相対寸法は参照元useの寸法を基準にする。 */
    let def = Length::new(100.0, LengthUnit::Percent);
    let x = state.view_box.x();
    let y = state.view_box.y();
    let width = if node.has_attribute(AId::Width) {
        node.convert_user_length(AId::Width, state, def)
    } else {
        state.view_box.width()
    };
    let height = if node.has_attribute(AId::Height) {
        node.convert_user_length(AId::Height, state, def)
    } else {
        state.view_box.height()
    };
    if width == 0.0 || height == 0.0 {
        return None;
    }
    Some(NonZeroRect::from_xywh(x, y, width, height).unwrap_or(state.view_box))
}

pub(super) fn convert_symbol(
    node: SvgNode,
    child: SvgNode,
    original: Transform,
    mut transform: Transform,
    state: &mut converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    let Some(view_box) = symbol_view_box(node, state) else {
        return;
    };
    state.view_box = view_box;
    let viewport = super::use_node_size(node, state);
    if let Some(viewbox) = viewbox_transform(child, viewport) {
        transform = transform.pre_concat(viewbox);
    }
    if let Some(rect) = get_clip_rect(node, child, state, viewport) {
        let mut group = clip_element(node, rect, original, state, cache);
        group.abs_transform = parent.abs_transform;
        populate_symbol_clip(node, child, transform, state, cache, &mut group);
        append_nonempty_symbol_clip(group, parent);
    } else {
        let transform = original.pre_concat(transform);
        append_symbol_group(node, child, transform, state, cache, parent);
    }
}

fn populate_symbol_clip(
    node: SvgNode,
    child: SvgNode,
    transform: Transform,
    state: &converter::State,
    cache: &mut converter::Cache,
    group: &mut Group,
) {
    if let Some(mut child_group) =
        converter::convert_group(node, state, true, cache, group, &|cache, child_group| {
            convert_children(child, transform, state, cache, false, child_group);
        })
    {
        /* WHY: clip用groupの変換とIDを子へ重複適用しない。 */
        group.is_context_element = true;
        child_group.id = String::new();
        child_group.transform = Transform::default();
        group.children.push(Node::Group(Box::new(child_group)));
    }
}

pub(super) fn append_nonempty_symbol_clip(mut group: Group, parent: &mut Group) {
    if group.children.is_empty() {
        return;
    }
    group.calculate_bounding_boxes();
    parent.children.push(Node::Group(Box::new(group)));
}

fn append_symbol_group(
    node: SvgNode,
    child: SvgNode,
    transform: Transform,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    if let Some(mut group) =
        converter::convert_group(node, state, false, cache, parent, &|cache, group| {
            convert_children(child, transform, state, cache, false, group);
        })
    {
        group.is_context_element = true;
        group.transform = Transform::default();
        parent.children.push(Node::Group(Box::new(group)));
    }
}
