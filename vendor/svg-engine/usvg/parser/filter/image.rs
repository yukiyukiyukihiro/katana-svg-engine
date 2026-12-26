/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::OptionLog;
use super::super::converter;
use super::super::svgtree::{AId, SvgNode};
use super::input::create_dummy_primitive;
use crate::svg_engine::usvg::filter::{Image, Kind};
use crate::svg_engine::usvg::{Group, Node, NonZeroRect, Transform};
use svgtypes::AspectRatio;

pub(super) fn convert_image(
    fe: SvgNode,
    filter_subregion: NonZeroRect,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Kind {
    match convert_image_inner(fe, filter_subregion, state, cache) {
        Some(kind) => kind,
        None => create_dummy_primitive(),
    }
}

fn convert_image_inner(
    fe: SvgNode,
    filter_subregion: NonZeroRect,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<Kind> {
    let rendering_mode = fe
        .find_attribute(AId::ImageRendering)
        .unwrap_or(state.opt.image_rendering);

    if let Some(node) = fe.try_attribute::<SvgNode>(AId::Href) {
        return convert_image_node(node, state, cache);
    }
    convert_external_image(fe, filter_subregion, state, cache, rendering_mode)
}

fn convert_external_image(
    fe: SvgNode,
    filter_subregion: NonZeroRect,
    state: &converter::State,
    cache: &mut converter::Cache,
    rendering_mode: crate::svg_engine::usvg::ImageRendering,
) -> Option<Kind> {
    let href = fe.try_attribute(AId::Href).log_none(|| {
        log::warn!("The 'feImage' element lacks the 'xlink:href' attribute. Skipped.");
    })?;
    let img_data = super::super::image::get_href_data(href, state)?;
    let actual_size = img_data.actual_size()?;

    let aspect: AspectRatio = fe.attribute(AId::PreserveAspectRatio).unwrap_or_default();

    let mut root = Group::empty();
    /* WHY: 新規rootの絶対変換は恒等で、convert_innerは子の追加まで進む。 */
    super::super::image::convert_inner(
        img_data,
        cache.gen_image_id().take(),
        true,
        rendering_mode,
        aspect,
        actual_size,
        filter_subregion.translate_to(0.0, 0.0)?,
        cache,
        &mut root,
    );
    root.calculate_bounding_boxes();

    Some(Kind::Image(Image { root }))
}

fn convert_image_node(
    node: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<Kind> {
    let mut state = state.clone();
    state.fe_image_link = true;
    let mut root = Group::empty();
    converter::convert_element(node, &state, cache, &mut root);
    if root.has_children() {
        root.calculate_bounding_boxes();
        super::super::paint_server::update_paint_servers(
            &mut root,
            Transform::default(),
            None,
            None,
            cache,
        );
        transfer_image_node_id(&mut root);
        Some(Kind::Image(Image { root }))
    } else {
        None
    }
}

pub(super) fn transfer_image_node_id(root: &mut Group) {
    /* WHY: 描画結果を参照できるよう、空のグループ ID にだけ最初の子の ID を移す。 */
    let Some(Node::Group(group)) = root.children.first_mut() else {
        return;
    };
    let Some(child) = group.children.first_mut() else {
        return;
    };
    if !group.id.is_empty() || child.id().is_empty() {
        return;
    }
    group.id = child.id().to_string();
    match child {
        Node::Group(g) => g.id.clear(),
        Node::Path(path) => path.id.clear(),
        Node::Image(image) => image.id.clear(),
        Node::Text(text) => text.id.clear(),
    }
}
