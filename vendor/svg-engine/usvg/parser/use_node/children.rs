/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::converter;
use super::super::svgtree::SvgNode;
use crate::svg_engine::usvg::{Group, Node, Transform};

pub(super) fn convert_children(
    node: SvgNode,
    transform: Transform,
    state: &converter::State,
    cache: &mut converter::Cache,
    is_context_element: bool,
    parent: &mut Group,
) {
    /* WHY: 子変換前に親の絶対transformを保存し、子groupへ同じ順序で適用する。 */
    let parent_abs_transform = parent.abs_transform;

    let required = !transform.is_identity();

    let Some(g) = converter::convert_group(node, state, required, cache, parent, &|cache, g| {
        /* WHY: 子groupのtransformとcontext属性を設定してから子要素を変換する。 */
        g.transform = transform;
        g.abs_transform = parent_abs_transform.pre_concat(transform);
        g.is_context_element = is_context_element;

        if state.parent_clip_path.is_some() {
            converter::convert_clip_path_elements(node, state, cache, g);
        } else {
            converter::convert_children(node, state, cache, g);
        }
    }) else {
        return;
    };

    parent.children.push(Node::Group(Box::new(g)));
}
