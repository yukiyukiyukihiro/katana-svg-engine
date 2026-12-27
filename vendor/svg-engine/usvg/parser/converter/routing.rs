/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    Cache, EId, Group, Node, State, SvgNode, convert_children, convert_group, convert_path,
};

enum ElementRoute {
    Use,
    Switch,
    NestedSvg,
    Grouped(GroupedElement),
}

enum GroupedElement {
    Shape,
    Image,
    Text,
    Children,
}

fn element_route(node: SvgNode) -> Option<ElementRoute> {
    let child = match node.tag_name()? {
        EId::Use => return Some(ElementRoute::Use),
        EId::Switch => return Some(ElementRoute::Switch),
        /* 入れ子のSVGは自身でグループを作り、変換を一度だけ適用する。 */
        EId::Svg if node.parent_element().is_some() => return Some(ElementRoute::NestedSvg),
        EId::Rect
        | EId::Circle
        | EId::Ellipse
        | EId::Line
        | EId::Polyline
        | EId::Polygon
        | EId::Path => GroupedElement::Shape,
        EId::Image => GroupedElement::Image,
        EId::Text => GroupedElement::Text,
        EId::Svg | EId::G => GroupedElement::Children,
        _ => return None,
    };
    Some(ElementRoute::Grouped(child))
}

#[inline(never)]
pub(in crate::svg_engine::usvg::parser) fn convert_element(
    node: SvgNode,
    state: &State,
    cache: &mut Cache,
    parent: &mut Group,
) {
    let Some(route) = element_route(node) else {
        return;
    };
    if !node.is_visible_element(state.opt) {
        return;
    }

    match route {
        ElementRoute::Use => super::super::use_node::convert(node, state, cache, parent),
        ElementRoute::Switch => {
            super::super::switch::convert(node, state, cache, parent);
        }
        ElementRoute::NestedSvg => super::super::use_node::convert_svg(node, state, cache, parent),
        ElementRoute::Grouped(child) => convert_grouped_element(child, node, state, cache, parent),
    }
}

fn convert_grouped_element(
    child: GroupedElement,
    node: SvgNode,
    state: &State,
    cache: &mut Cache,
    parent: &mut Group,
) {
    if let Some(g) = convert_group(node, state, false, cache, parent, &|cache, g| match child {
        GroupedElement::Shape => convert_shape(node, state, cache, g),
        GroupedElement::Image => {
            super::super::image::convert(node, state, cache, g);
        }
        GroupedElement::Text => super::super::text::convert(node, state, cache, g),
        GroupedElement::Children => convert_children(node, state, cache, g),
    }) {
        parent.children.push(Node::Group(Box::new(g)));
    }
}

fn convert_shape(node: SvgNode, state: &State, cache: &mut Cache, parent: &mut Group) {
    if let Some(path) = super::super::shapes::convert(node, state) {
        convert_path(node, path, state, cache, parent);
    }
}

/* `clipPath` can have only shape and `text` children. */
/* */
/* `line` doesn't impact rendering because stroke is always disabled */
/* for `clipPath` children. */
#[inline(never)]
pub(in crate::svg_engine::usvg::parser) fn convert_clip_path_elements(
    clip_node: SvgNode,
    state: &State,
    cache: &mut Cache,
    parent: &mut Group,
) {
    for node in clip_node.children() {
        let Some(tag_name) = node.tag_name().filter(|tag| tag.is_graphic()) else {
            continue;
        };

        if !node.is_visible_element(state.opt) {
            continue;
        }

        if tag_name == EId::Use {
            super::super::use_node::convert(node, state, cache, parent);
            continue;
        }

        if let Some(g) = convert_group(node, state, false, cache, parent, &|cache, g| {
            convert_clip_path_elements_impl(tag_name, node, state, cache, g);
        }) {
            parent.children.push(Node::Group(Box::new(g)));
        }
    }
}

#[inline(never)]
fn convert_clip_path_elements_impl(
    tag_name: EId,
    node: SvgNode,
    state: &State,
    cache: &mut Cache,
    parent: &mut Group,
) {
    match tag_name {
        EId::Rect | EId::Circle | EId::Ellipse | EId::Polyline | EId::Polygon | EId::Path => {
            if let Some(path) = super::super::shapes::convert(node, state) {
                convert_path(node, path, state, cache, parent);
            }
        }
        EId::Text => {
            super::super::text::convert(node, state, cache, parent);
        }
        _ => {
            log::warn!("'{}' is no a valid 'clip-path' child.", tag_name);
        }
    }
}
