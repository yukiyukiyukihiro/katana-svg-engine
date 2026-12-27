/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use svgtypes::Length;

use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::{ClipPath, Group, Node, NonZeroRect, Path, Transform};

pub(super) fn clip_element(
    node: SvgNode,
    clip_rect: NonZeroRect,
    transform: Transform,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Group {
    /* WHY: clip-pathを要素自身へ付けるとtransformの影響を受けるため、追加groupを作る。 */
    let clip_path = clip_path_for_rect(clip_rect, cache);

    /* WHY: marker生成nodeにIDを付けると重複するため、空IDを使う。 */
    let id = if state.parent_markers.is_empty() {
        node.element_id().to_string()
    } else {
        String::new()
    };

    Group {
        id,
        transform,
        clip_path: Some(Arc::new(clip_path)),
        ..Group::empty()
    }
}

fn clip_path_for_rect(clip_rect: NonZeroRect, cache: &mut converter::Cache) -> ClipPath {
    /* WHY: 入れ子viewportを矩形clipPathとgroupへ変換し、生成IDと境界を保持する。 */
    let mut clip_path = ClipPath::empty(cache.gen_clip_path_id());

    let mut path = Path::from_rect(clip_rect);
    path.fill = Some(crate::svg_engine::usvg::Fill::default());
    clip_path.root.children.push(Node::Path(Box::new(path)));
    clip_path.root.calculate_bounding_boxes();

    clip_path
}

pub(super) fn get_clip_rect(
    use_node: SvgNode,
    symbol_node: SvgNode,
    state: &converter::State,
    viewport: (f32, f32),
) -> Option<NonZeroRect> {
    if !requires_clip_rect(use_node, symbol_node, state) {
        return None;
    }
    let x = use_node.convert_user_length(AId::X, state, Length::zero());
    let y = use_node.convert_user_length(AId::Y, state, Length::zero());
    let (width, height) = viewport;
    NonZeroRect::from_xywh(x, y, width, height)
}

fn requires_clip_rect(use_node: SvgNode, symbol_node: SvgNode, state: &converter::State) -> bool {
    /* WHY: overflow:visible/autoの要素にはclipを追加しない。 */
    if matches!(
        symbol_node.attribute(AId::Overflow),
        Some("visible") | Some("auto")
    ) {
        return false;
    }

    /* WHY: viewBoxだけのnested svgは矩形がないためclipしない。 */
    if use_node.tag_name() == Some(super::super::svgtree::EId::Svg) {
        /* WHY: use経由のnested svgはuseのboundsでclipする。 */
        if state.use_size.0.is_none() && state.use_size.1.is_none() {
            if !(use_node.has_attribute(AId::Width) && use_node.has_attribute(AId::Height)) {
                return false;
            }
        }
    }

    true
}
