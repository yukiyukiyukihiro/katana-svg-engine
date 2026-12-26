/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use svgtypes::{AspectRatio, Length};

use super::super::OptionLog;
use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use super::resolver::get_href_data;
use crate::svg_engine::usvg::{
    Group, Image, ImageKind, ImageRendering, Node, NonZeroRect, Size, Transform, Visibility,
};

pub(in crate::svg_engine::usvg::parser) fn convert(
    node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
    parent: &mut Group,
) -> Option<()> {
    let href = node
        .try_attribute(AId::Href)
        .log_none(|| log::warn!("Image lacks the 'xlink:href' attribute. Skipped."))?;
    let kind = get_href_data(href, state)?;
    let (visible, rendering_mode, id) = image_display(node, state);
    let actual_size = kind.actual_size()?;
    let (x, y, width, height) = image_bounds(node, state, actual_size);
    let aspect: AspectRatio = node.attribute(AId::PreserveAspectRatio).unwrap_or_default();
    let rect = NonZeroRect::from_xywh(x, y, width, height);
    let rect = rect.log_none(|| log::warn!("Image has an invalid size. Skipped."))?;

    convert_inner(
        kind,
        id,
        visible,
        rendering_mode,
        aspect,
        actual_size,
        rect,
        cache,
        parent,
    )
}

fn image_display(node: SvgNode, state: &converter::State) -> (bool, ImageRendering, String) {
    let visibility: Visibility = node.find_attribute(AId::Visibility).unwrap_or_default();
    let visible = visibility == Visibility::Visible;
    let rendering_mode = node
        .find_attribute(AId::ImageRendering)
        .unwrap_or(state.opt.image_rendering);

    /* WHY: marker生成ノードはIDを持つと重複するため空IDにする。 */
    let id = if state.parent_markers.is_empty() {
        node.element_id().to_string()
    } else {
        String::new()
    };

    (visible, rendering_mode, id)
}

fn image_bounds(
    node: SvgNode,
    state: &converter::State,
    actual_size: Size,
) -> (f32, f32, f32, f32) {
    let x = node.convert_user_length(AId::X, state, Length::zero());
    let y = node.convert_user_length(AId::Y, state, Length::zero());
    let width = node.convert_user_length(
        AId::Width,
        state,
        Length::new_number(actual_size.width() as f64),
    );
    let height = node.convert_user_length(
        AId::Height,
        state,
        Length::new_number(actual_size.height() as f64),
    );

    let (width, height) = image_dimensions(node, actual_size, width, height);
    (x, y, width, height)
}

fn image_dimensions(
    node: SvgNode,
    actual_size: Size,
    mut width: f32,
    mut height: f32,
) -> (f32, f32) {
    match (
        node.attribute::<Length>(AId::Width),
        node.attribute::<Length>(AId::Height),
    ) {
        (Some(_), None) => {
            /* WHY: 幅だけ指定された場合は元画像の比率で高さを補う。 */
            height = actual_size.height() * (width / actual_size.width());
        }
        (None, Some(_)) => {
            /* WHY: 高さだけ指定された場合は元画像の比率で幅を補う。 */
            width = actual_size.width() * (height / actual_size.height());
        }
        _ => {}
    };

    (width, height)
}

pub(in crate::svg_engine::usvg::parser) fn convert_inner(
    kind: ImageKind,
    id: String,
    visible: bool,
    rendering_mode: ImageRendering,
    aspect: AspectRatio,
    actual_size: Size,
    rect: NonZeroRect,
    cache: &mut converter::Cache,
    parent: &mut Group,
) -> Option<()> {
    let aspect = source_image_aspect(&kind, aspect);
    let (image_ts, abs_transform, abs_bounding_box) =
        image_geometry(actual_size, rect, aspect, parent.abs_transform)?;
    let image = Image {
        id: String::new(),
        visible,
        size: actual_size,
        rendering_mode,
        is_bitmap_glyph: false,
        kind,
        abs_transform,
        abs_bounding_box,
    };
    let group = image_group(id, image_ts, image);
    super::slice::append_image_group(group, rect, aspect, cache, parent);
    Some(())
}

fn source_image_aspect(kind: &ImageKind, mut aspect: AspectRatio) -> AspectRatio {
    /* WHY: viewBoxがないSVGは置換画像のviewportへ拡大する。 */
    if matches!(kind, ImageKind::SVG(tree) if !tree.has_explicit_view_box) {
        aspect.align = svgtypes::Align::None;
        aspect.slice = false;
    }
    aspect
}

fn image_geometry(
    actual_size: Size,
    rect: NonZeroRect,
    aspect: AspectRatio,
    parent_transform: Transform,
) -> Option<(Transform, Transform, NonZeroRect)> {
    let aligned_size = super::slice::fit_view_box(actual_size, rect, aspect);
    let (aligned_x, aligned_y) = crate::svg_engine::usvg::aligned_pos(
        aspect.align,
        rect.x(),
        rect.y(),
        rect.width() - aligned_size.width(),
        rect.height() - aligned_size.height(),
    );
    let view_box = aligned_size.to_non_zero_rect(aligned_x, aligned_y);
    let image_ts = Transform::from_row(
        view_box.width() / actual_size.width(),
        0.0,
        0.0,
        view_box.height() / actual_size.height(),
        view_box.x(),
        view_box.y(),
    );

    let abs_transform = parent_transform.pre_concat(image_ts);
    let abs_bounding_box = view_box.transform(parent_transform)?;
    Some((image_ts, abs_transform, abs_bounding_box))
}

fn image_group(id: String, image_ts: Transform, image: Image) -> Group {
    let abs_transform = image.abs_transform;
    let mut group = Group::empty();
    group.id = id;
    group.children.push(Node::Image(Box::new(image)));
    group.transform = image_ts;
    group.abs_transform = abs_transform;
    group.calculate_bounding_boxes();
    group
}
