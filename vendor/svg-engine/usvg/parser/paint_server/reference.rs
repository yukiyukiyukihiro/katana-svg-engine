/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::parser::svgtree::{AId, EId, SvgNode};

pub(super) fn find_gradient_with_stops<'a, 'input: 'a>(
    node: SvgNode<'a, 'input>,
) -> Option<SvgNode<'a, 'input>> {
    for link in node.href_iter() {
        if !link.tag_name().unwrap().is_gradient() {
            log::warn!(
                "Gradient '{}' cannot reference '{}' via 'xlink:href'.",
                node.element_id(),
                link.tag_name().unwrap()
            );
            return None;
        }

        if link.children().any(|n| n.tag_name() == Some(EId::Stop)) {
            return Some(link);
        }
    }

    None
}

pub(super) fn find_pattern_with_children<'a, 'input: 'a>(
    node: SvgNode<'a, 'input>,
) -> Option<SvgNode<'a, 'input>> {
    for link in node.href_iter() {
        if link.tag_name() != Some(EId::Pattern) {
            log::warn!(
                "Pattern '{}' cannot reference '{}' via 'xlink:href'.",
                node.element_id(),
                link.tag_name().unwrap()
            );
            return None;
        }

        if link.has_children() {
            return Some(link);
        }
    }

    None
}

pub(super) fn resolve_attr<'a, 'input: 'a>(
    node: SvgNode<'a, 'input>,
    name: AId,
) -> SvgNode<'a, 'input> {
    if node.has_attribute(name) {
        return node;
    }

    let owner = node.tag_name();
    for link in node.href_iter() {
        if !accepts_reference_attribute(owner, name, link.tag_name()) {
            break;
        }
        if link.has_attribute(name) {
            return link;
        }
    }
    node
}

fn accepts_reference_attribute(owner: Option<EId>, name: AId, target: Option<EId>) -> bool {
    use EId::{Filter, LinearGradient, Pattern, RadialGradient};

    matches!(
        (owner, name, target),
        /* WHY: 座標の継承は同じ種類のグラデーションに限る。 */
        (
            Some(LinearGradient),
            AId::X1 | AId::Y1 | AId::X2 | AId::Y2,
            Some(LinearGradient)
        ) | (
            Some(RadialGradient),
            AId::Cx | AId::Cy | AId::R | AId::Fx | AId::Fy | AId::Fr,
            Some(RadialGradient)
        ) | (
            Some(LinearGradient | RadialGradient),
            AId::GradientUnits | AId::SpreadMethod | AId::GradientTransform,
            Some(LinearGradient | RadialGradient)
        ) | (Some(Pattern), _, Some(Pattern))
            | (Some(Filter), _, Some(Filter))
    )
}
