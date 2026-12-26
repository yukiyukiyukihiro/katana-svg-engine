/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use svgtypes::AspectRatio;

use super::super::converter;
use crate::svg_engine::usvg::{ClipPath, Fill, Group, Node, NonZeroRect, Path, Size, Transform};

pub(super) fn append_image_group(
    group: Group,
    rect: NonZeroRect,
    aspect: AspectRatio,
    cache: &mut converter::Cache,
    parent: &mut Group,
) {
    if aspect.slice {
        let group = slice_image_group(group, rect, cache, parent.abs_transform);
        parent.children.push(Node::Group(Box::new(group)));
    } else {
        parent.children.push(Node::Group(Box::new(group)));
    }
}

fn slice_image_group(
    mut group: Group,
    rect: NonZeroRect,
    cache: &mut converter::Cache,
    parent_transform: Transform,
) -> Group {
    let clip = image_slice_clip(rect, cache);
    let mut sliced = Group::empty();
    std::mem::swap(&mut group.id, &mut sliced.id);
    sliced.abs_transform = parent_transform;
    sliced.clip_path = Some(Arc::new(clip));
    sliced.children.push(Node::Group(Box::new(group)));
    sliced.calculate_bounding_boxes();
    set_slice_bounds(&mut sliced, rect);
    sliced
}

fn image_slice_clip(rect: NonZeroRect, cache: &mut converter::Cache) -> ClipPath {
    let mut path = Path::from_rect(rect);
    path.fill = Some(Fill::default());
    let mut clip = ClipPath::empty(cache.gen_clip_path_id());
    clip.root.children.push(Node::Path(Box::new(path)));
    clip.root.calculate_bounding_boxes();
    clip
}

/* WHY: clip時は拡大画像ではなく表示領域を境界として保持する。
https://github.com/linebender/resvg/issues/1034 */
pub(super) fn set_slice_bounds(group: &mut Group, rect: NonZeroRect) {
    let bbox = rect.to_rect();
    group.bounding_box = bbox;
    group.stroke_bounding_box = bbox;
    if let Some(abs) = bbox.transform(group.abs_transform) {
        group.abs_bounding_box = abs;
        group.abs_stroke_bounding_box = abs;
    }
}

/// Fits size into a viewbox.
pub(super) fn fit_view_box(size: Size, rect: NonZeroRect, aspect: AspectRatio) -> Size {
    let target = rect.size();
    if aspect.align == svgtypes::Align::None {
        target
    } else if aspect.slice {
        size.expand_to(target)
    } else {
        size.scale_to(target)
    }
}
