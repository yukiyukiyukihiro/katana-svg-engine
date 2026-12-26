/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::parser::converter::Cache;
use crate::svg_engine::usvg::{Group, Node, NonZeroRect, Pattern, Transform, Units};
use std::sync::Arc;

pub(super) fn pattern_to_user_coordinates(
    patt: &mut Arc<Pattern>,
    bbox: NonZeroRect,
    cache: &mut Cache,
) {
    let rect = if patt.units == Units::ObjectBoundingBox {
        patt.rect.bbox_transform(bbox)
    } else {
        patt.rect
    };

    if let Some(patt) = Arc::get_mut(patt) {
        update_unique_pattern(patt, bbox, rect);
    } else {
        update_shared_pattern(patt, bbox, rect, cache);
    }
}

fn update_unique_pattern(patt: &mut Pattern, bbox: NonZeroRect, rect: NonZeroRect) {
    patt.rect = rect;
    patt.units = Units::UserSpaceOnUse;

    if patt.content_units == Units::ObjectBoundingBox && patt.view_box.is_none() {
        /* WHY: パターンの座標移動はここでは不要。 */
        let transform = Transform::from_scale(bbox.width(), bbox.height());
        push_pattern_transform(&mut patt.root, transform);
    }

    if let Some(view_box) = patt.view_box {
        push_pattern_transform(&mut patt.root, view_box.to_transform(rect.size()));
    }

    patt.content_units = Units::UserSpaceOnUse;
}

fn update_shared_pattern(
    patt: &mut Arc<Pattern>,
    bbox: NonZeroRect,
    rect: NonZeroRect,
    cache: &mut Cache,
) {
    let root = shared_pattern_root(patt, bbox, rect);
    *patt = Arc::new(Pattern {
        id: cache.gen_pattern_id(),
        units: Units::UserSpaceOnUse,
        content_units: Units::UserSpaceOnUse,
        transform: patt.transform,
        rect,
        view_box: patt.view_box,
        root,
    });
}

fn shared_pattern_root(patt: &Pattern, bbox: NonZeroRect, rect: NonZeroRect) -> Group {
    let mut root = if patt.content_units == Units::ObjectBoundingBox && patt.view_box.is_none() {
        /* WHY: パターンの座標移動はここでは不要。 */
        let transform = Transform::from_scale(bbox.width(), bbox.height());

        let mut g = patt.root.clone();
        push_pattern_transform(&mut g, transform);
        g
    } else {
        patt.root.clone()
    };

    if let Some(view_box) = patt.view_box {
        push_pattern_transform(&mut root, view_box.to_transform(rect.size()));
    }

    root
}

fn push_pattern_transform(root: &mut Group, transform: Transform) {
    /* WHY: 子孫の絶対変換の再計算は未対応。 */
    let mut g = std::mem::replace(root, Group::empty());
    g.transform = transform;
    g.abs_transform = transform;

    root.children.push(Node::Group(Box::new(g)));
    root.calculate_bounding_boxes();
}
