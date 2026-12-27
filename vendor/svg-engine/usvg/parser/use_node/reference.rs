/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use svgtypes::{Length, LengthUnit};

use super::super::svgtree::{AId, EId, SvgNode};
use super::super::{converter, style};
use super::{convert_children, convert_symbol};
use crate::svg_engine::usvg::tree::ContextElement;
use crate::svg_engine::usvg::{Group, Transform};

pub(in crate::svg_engine::usvg::parser) fn convert(
    node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    let child = match node.first_child() {
        Some(v) => v,
        None => return,
    };

    if state.parent_clip_path.is_some() && child.tag_name() == Some(EId::Symbol) {
        /* WHY: clipPath内のsymbolは後段で無視されるため、重複clipPath生成も避ける。 */
        return;
    }

    let mut use_state = use_node_state(node, state, cache);
    convert_use_reference(node, child, state, &mut use_state, cache, parent);
}

fn convert_use_reference(
    node: SvgNode,
    child: SvgNode,
    state: &converter::State,
    use_state: &mut converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    let original = node.resolve_transform(AId::Transform, state);
    let translation = use_node_translation(node, use_state);
    if child.tag_name() == Some(EId::Symbol) {
        convert_symbol(node, child, original, translation, use_state, cache, parent);
    } else {
        let transform = original.pre_concat(translation);
        convert_regular_use(node, child, transform, use_state, cache, parent);
    }
}

fn use_node_state<'a>(
    node: SvgNode,
    state: &converter::State<'a>,
    cache: &mut converter::Cache,
) -> converter::State<'a> {
    let mut use_state = state.clone();
    use_state.context_element = Some((
        style::resolve_fill(node, true, state, cache).map(|mut f| {
            f.context_element = Some(ContextElement::UseNode);
            f
        }),
        style::resolve_stroke(node, true, state, cache).map(|mut s| {
            s.context_element = Some(ContextElement::UseNode);
            s
        }),
    ));

    use_state
}

fn use_node_translation(node: SvgNode, state: &converter::State) -> Transform {
    let x = node.convert_user_length(AId::X, state, Length::zero());
    let y = node.convert_user_length(AId::Y, state, Length::zero());
    Transform::default().pre_translate(x, y)
}

fn convert_regular_use(
    node: SvgNode,
    child: SvgNode,
    transform: Transform,
    state: &mut converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    if child.tag_name() == Some(EId::Svg) {
        set_use_size(node, state);
    }
    convert_children(node, transform, state, cache, true, parent);
}

fn set_use_size(node: SvgNode, state: &mut converter::State) {
    let def = Length::new(100.0, LengthUnit::Percent);
    /* WHY: 入れ子のuseでは外側の片軸指定を引き継がず、各軸を独立に設定する。 */
    state.use_size = (None, None);
    if node.has_attribute(AId::Width) {
        state.use_size.0 = Some(node.convert_user_length(AId::Width, state, def));
    }
    if node.has_attribute(AId::Height) {
        state.use_size.1 = Some(node.convert_user_length(AId::Height, state, def));
    }
}
