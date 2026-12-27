/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

const OPACITY_TOLERANCE_ULPS: i32 = 4;

use super::{
    AId, ApproxEqUlps, Arc, BlendMode, Cache, ClipPath, EId, FromValue, Group, Mask, NonZeroRect,
    Opacity, Rect, State, SvgNode, Transform, filter,
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Isolation {
    Auto,
    Isolate,
}

impl Default for Isolation {
    fn default() -> Self {
        Self::Auto
    }
}

impl<'a, 'input: 'a> FromValue<'a, 'input> for Isolation {
    fn parse(_: SvgNode, _: AId, value: &str) -> Option<Self> {
        match value {
            "auto" => Some(Isolation::Auto),
            "isolate" => Some(Isolation::Isolate),
            _ => None,
        }
    }
}

/* TODO: explain */
pub(in crate::svg_engine::usvg::parser) fn convert_group(
    node: SvgNode,
    state: &State,
    force: bool,
    cache: &mut Cache,
    parent: &mut Group,
    collect_children: &dyn Fn(&mut Cache, &mut Group),
) -> Option<Group> {
    let (mut group, is_g_or_use) = initial_group(node, state, parent);
    collect_children(cache, &mut group);
    let object_bbox = group.calculate_object_bbox();
    let clip_path = super::super::clippath::convert_reference(node, state, object_bbox, cache)?;
    let mask = group_mask(node, state, object_bbox, cache)?;
    let filters = group_filters(node, state, object_bbox, cache)?;
    if !group_required(&group, is_g_or_use, force, &clip_path, &mask, &filters) {
        parent.children.append(&mut group.children);
        return None;
    }
    group.clip_path = clip_path;
    group.mask = mask;
    group.filters = filters;
    group.calculate_bounding_boxes();
    Some(group)
}

fn initial_group(node: SvgNode, state: &State, parent: &Group) -> (Group, bool) {
    let opacity = group_opacity(node, state);
    let is_root_svg = node.tag_name() == Some(EId::Svg) && node.parent_element().is_none();
    let transform = if is_root_svg {
        Transform::default()
    } else {
        node.resolve_transform(AId::Transform, state)
    };
    let blend_mode: BlendMode = node.attribute(AId::MixBlendMode).unwrap_or_default();
    let isolation: Isolation = node.attribute(AId::Isolation).unwrap_or_default();
    let isolate = isolation == Isolation::Isolate;
    let is_g_or_use = matches!(node.tag_name(), Some(EId::G) | Some(EId::Use));
    let id = if is_g_or_use && state.parent_markers.is_empty() {
        node.element_id().to_string()
    } else {
        String::new()
    };
    let abs_transform = parent.abs_transform.pre_concat(transform);
    (
        group_from_properties(id, transform, abs_transform, opacity, blend_mode, isolate),
        is_g_or_use,
    )
}

fn group_opacity(node: SvgNode, state: &State) -> Opacity {
    if state.parent_clip_path.is_none() {
        node.attribute::<Opacity>(AId::Opacity)
            .unwrap_or(Opacity::ONE)
    } else {
        Opacity::ONE
    }
}

fn group_from_properties(
    id: String,
    transform: Transform,
    abs_transform: Transform,
    opacity: Opacity,
    blend_mode: BlendMode,
    isolate: bool,
) -> Group {
    let dummy = Rect::from_xywh(0.0, 0.0, 0.0, 0.0).unwrap();
    Group {
        id,
        transform,
        abs_transform,
        opacity,
        blend_mode,
        isolate,
        clip_path: None,
        mask: None,
        filters: Vec::new(),
        is_context_element: false,
        bounding_box: dummy,
        abs_bounding_box: dummy,
        stroke_bounding_box: dummy,
        abs_stroke_bounding_box: dummy,
        layer_bounding_box: NonZeroRect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap(),
        abs_layer_bounding_box: NonZeroRect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap(),
        children: Vec::new(),
    }
}

fn group_mask(
    node: SvgNode,
    state: &State,
    bbox: Option<NonZeroRect>,
    cache: &mut Cache,
) -> Option<Option<Arc<Mask>>> {
    let mut mask = None;
    if state.parent_clip_path.is_none() {
        if let Some(link) = node.attribute::<SvgNode>(AId::Mask) {
            mask = super::super::mask::convert(link, state, bbox, cache);
            if mask.is_none() {
                return None;
            }
        }
    }
    Some(mask)
}

fn group_filters(
    node: SvgNode,
    state: &State,
    bbox: Option<NonZeroRect>,
    cache: &mut Cache,
) -> Option<Vec<Arc<filter::Filter>>> {
    if state.parent_clip_path.is_some() || node.attribute(AId::Filter) == Some("none") {
        return Some(Vec::new());
    }
    super::super::filter::convert(node, state, bbox, cache).ok()
}

fn group_required(
    group: &Group,
    is_g_or_use: bool,
    force: bool,
    clip_path: &Option<Arc<ClipPath>>,
    mask: &Option<Arc<Mask>>,
    filters: &[Arc<filter::Filter>],
) -> bool {
    group
        .opacity
        .get()
        .approx_ne_ulps(&1.0, OPACITY_TOLERANCE_ULPS)
        || clip_path.is_some()
        || mask.is_some()
        || !filters.is_empty()
        || !group.transform.is_identity()
        || group.blend_mode != BlendMode::Normal
        || group.isolate
        || is_g_or_use
        || force
}
