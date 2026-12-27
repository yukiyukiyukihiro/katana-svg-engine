/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use super::converter;
use super::svgtree::{AId, EId, SvgNode};
use crate::svg_engine::usvg::{
    Group, Mask, MaskType, Node, NonEmptyString, NonZeroRect, Transform, Units,
};

mod region;
use region::{mask_units, resolved_mask_rect};

pub(super) fn convert(
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    cache: &mut converter::Cache,
) -> Option<Arc<Mask>> {
    if node.tag_name() != Some(EId::Mask) {
        return None;
    }
    let (units, content_units) = mask_units(node);
    /* WHY: objectBoundingBox は対象ごとに座標が変わるため共有しない。 */
    let cacheable = units == Units::UserSpaceOnUse && content_units == Units::UserSpaceOnUse;
    if cacheable {
        if let Some(mask) = cache.masks.get(node.element_id()) {
            return Some(mask.clone());
        }
    }
    let (rect, mask_all) = resolved_mask_rect(node, units, state, object_bbox)?;
    let id = mask_id(node, cacheable, cache)?;
    let id_copy = id.get().to_string();
    let mask = if mask_all {
        empty_mask(id, rect)
    } else {
        build_mask(node, state, object_bbox, cache, id, rect, content_units)?
    };
    let mask = Arc::new(mask);
    cache.masks.insert(id_copy, mask.clone());
    Some(mask)
}

fn mask_id(node: SvgNode, cacheable: bool, cache: &mut converter::Cache) -> Option<NonEmptyString> {
    let mut id = NonEmptyString::new(node.element_id().to_string())?;
    /* WHY: 同じマスクを異なる境界矩形に再利用するときだけ新しい識別子を作る。 */
    if !cacheable && cache.masks.contains_key(id.get()) {
        id = cache.gen_mask_id();
    }
    Some(id)
}

fn empty_mask(id: NonEmptyString, rect: NonZeroRect) -> Mask {
    Mask {
        id,
        rect,
        kind: MaskType::Luminance,
        mask: None,
        root: Group::empty(),
    }
}

fn linked_mask(
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    cache: &mut converter::Cache,
) -> Option<Option<Arc<Mask>>> {
    let mut mask = None;
    if let Some(link) = node.attribute::<SvgNode>(AId::Mask) {
        mask = convert(link, state, object_bbox, cache);

        /* WHY: 参照先が無効な場合は現在のマスクも構築できない。 */
        if mask.is_none() {
            return None;
        }
    }

    Some(mask)
}

fn build_mask(
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    cache: &mut converter::Cache,
    id: NonEmptyString,
    rect: NonZeroRect,
    content_units: Units,
) -> Option<Mask> {
    let mask = linked_mask(node, state, object_bbox, cache)?;
    let kind = if node.attribute(AId::MaskType) == Some("alpha") {
        MaskType::Alpha
    } else {
        MaskType::Luminance
    };

    let mut mask = Mask {
        id,
        rect,
        kind,
        mask,
        root: Group::empty(),
    };
    populate_mask_root(
        &mut mask.root,
        node,
        state,
        object_bbox,
        content_units,
        cache,
    )?;
    Some(mask)
}

fn mask_subroot(content_units: Units, object_bbox: Option<NonZeroRect>) -> Option<Option<Group>> {
    if content_units != Units::ObjectBoundingBox {
        return Some(None);
    }
    let object_bbox = match object_bbox {
        Some(v) => v,
        None => {
            log::warn!("Masking of zero-sized shapes is not allowed.");
            return None;
        }
    };
    /* WHY: 子要素の境界を換算するため、絶対変換を先に初期化する。 */
    let mut group = Group::empty();
    group.transform = Transform::from_bbox(object_bbox);
    group.abs_transform = group.transform;
    Some(Some(group))
}

fn populate_mask_root(
    root: &mut Group,
    node: SvgNode,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
    content_units: Units,
    cache: &mut converter::Cache,
) -> Option<()> {
    let mut subroot = mask_subroot(content_units, object_bbox)?;
    {
        let real_root = subroot.as_mut().unwrap_or(&mut *root);
        converter::convert_children(node, state, cache, real_root);

        /* WHY: 境界矩形がゼロの場合を除き、子のないマスクは無効。 */
        if !real_root.has_children() {
            return None;
        }
    }

    if let Some(mut subroot) = subroot {
        subroot.calculate_bounding_boxes();
        root.children.push(Node::Group(Box::new(subroot)));
    }

    root.calculate_bounding_boxes();
    super::paint_server::update_paint_servers(root, Transform::default(), None, None, cache);

    Some(())
}
