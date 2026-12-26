/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::reference::{find_pattern_with_children, resolve_attr};
use super::{ServerOrColor, convert_units, resolve_number, update_paint_servers};
use crate::svg_engine::usvg::parser::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::parser::{OptionLog, converter};
use crate::svg_engine::usvg::{
    Group, Node, NonEmptyString, NonZeroRect, Paint, Pattern, Transform, Units, ViewBox,
};
use std::sync::Arc;
use svgtypes::Length;

#[inline(never)]
pub(super) fn convert_pattern(
    node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<ServerOrColor> {
    let node_with_children = find_pattern_with_children(node)?;

    let id = NonEmptyString::new(node.element_id().to_string())?;

    let view_box = pattern_view_box(node);

    let units = convert_units(node, AId::PatternUnits, Units::ObjectBoundingBox);
    let content_units = convert_units(node, AId::PatternContentUnits, Units::UserSpaceOnUse);

    let transform =
        resolve_attr(node, AId::PatternTransform).resolve_transform(AId::PatternTransform, state);

    let rect = pattern_rect(node, units, state)?;

    let mut patt = Pattern {
        id,
        units,
        content_units,
        transform,
        rect,
        view_box,
        root: Group::empty(),
    };

    populate_pattern(&mut patt, node_with_children, state, cache)?;
    finish_pattern(&mut patt, cache);
    Some(ServerOrColor::Server(Paint::Pattern(Arc::new(patt))))
}

fn finish_pattern(patt: &mut Pattern, cache: &mut converter::Cache) {
    patt.root.calculate_bounding_boxes();
    update_paint_servers(&mut patt.root, Transform::default(), None, None, cache);
}

fn pattern_view_box(node: SvgNode) -> Option<ViewBox> {
    let n1 = resolve_attr(node, AId::ViewBox);
    let n2 = resolve_attr(node, AId::PreserveAspectRatio);
    n1.parse_viewbox().map(|vb| ViewBox {
        rect: vb,
        aspect: n2.attribute(AId::PreserveAspectRatio).unwrap_or_default(),
    })
}

fn pattern_rect(node: SvgNode, units: Units, state: &converter::State) -> Option<NonZeroRect> {
    let rect = NonZeroRect::from_xywh(
        resolve_number(node, AId::X, units, state, Length::zero()),
        resolve_number(node, AId::Y, units, state, Length::zero()),
        resolve_number(node, AId::Width, units, state, Length::zero()),
        resolve_number(node, AId::Height, units, state, Length::zero()),
    );
    rect.log_none(|| {
        log::warn!(
            "Pattern '{}' has an invalid size. Skipped.",
            node.element_id()
        );
    })
}

fn populate_pattern(
    patt: &mut Pattern,
    node_with_children: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<()> {
    /* WHY: 境界矩形が未確定なので、ここで viewBox を変換できるのは利用者座標系のときに限る。 */
    if let Some(view_box) = patt.view_box
        && patt.units == Units::UserSpaceOnUse
        && patt.content_units == Units::UserSpaceOnUse
    {
        let mut g = Group::empty();
        g.transform = view_box.to_transform(patt.rect.size());
        g.abs_transform = g.transform;

        converter::convert_children(node_with_children, state, cache, &mut g);
        if !g.has_children() {
            return None;
        }

        g.calculate_bounding_boxes();
        patt.root.children.push(Node::Group(Box::new(g)));
    } else {
        converter::convert_children(node_with_children, state, cache, &mut patt.root);
        if !patt.root.has_children() {
            return None;
        }
    }

    Some(())
}
