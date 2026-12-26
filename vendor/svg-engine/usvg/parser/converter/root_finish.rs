/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    AId, Arc, Cache, Color, Database, Error, Fill, Group, Length, Node, NonZeroRect, NormalizedF32,
    Options, Paint, Path, Rc, RefCell, Size, State, SvgNode, Transform, Tree, Unit, Units, ViewBox,
    convert_element, root_state, svgtree,
};

pub(super) fn convert_svg_root(
    svg_doc: &svgtree::Document,
    state: &State,
    cache: &mut Cache,
    tree: &mut Tree,
    view_box: ViewBox,
    background_color: Option<svgtypes::Color>,
) {
    let root_state = State {
        view_box: tree.size.to_non_zero_rect(0.0, 0.0),
        ..state.clone()
    };
    let svg_ts = svg_doc
        .root_element()
        .resolve_transform(AId::Transform, &root_state);
    let root_ts = svg_ts.pre_concat(view_box.to_transform(tree.size()));
    if root_ts.is_identity() && background_color.is_none() {
        convert_children(svg_doc.root(), state, cache, &mut tree.root);
    } else {
        append_svg_root_group(
            svg_doc,
            state,
            cache,
            tree,
            view_box,
            background_color,
            root_ts,
        );
    }
}

fn append_svg_root_group(
    svg_doc: &svgtree::Document,
    state: &State,
    cache: &mut Cache,
    tree: &mut Tree,
    view_box: ViewBox,
    background_color: Option<svgtypes::Color>,
    root_ts: Transform,
) {
    let mut g = Group::empty();
    if let Some(background_color) = background_color {
        let path = background_path(background_color, view_box.rect);
        g.children.push(Node::Path(Box::new(path)));
    }
    g.transform = root_ts;
    g.abs_transform = root_ts;
    convert_children(svg_doc.root(), state, cache, &mut g);
    g.calculate_bounding_boxes();
    tree.root.children.push(Node::Group(Box::new(g)));
}

pub(super) fn finish_svg_tree(tree: &mut Tree, mut cache: Cache, restore_viewbox: bool) {
    cache.clip_paths.clear();
    cache.masks.clear();
    cache.filters.clear();
    cache.paint.clear();
    super::super::paint_server::update_paint_servers(
        &mut tree.root,
        Transform::default(),
        None,
        None,
        &mut cache,
    );
    tree.collect_paint_servers();
    tree.root.collect_clip_paths(&mut tree.clip_paths);
    tree.root.collect_masks(&mut tree.masks);
    tree.root.collect_filters(&mut tree.filters);
    tree.root.calculate_bounding_boxes();
    tree.fontdb = cache.fontdb;
    if restore_viewbox {
        calculate_svg_bbox(tree);
    }
}

fn background_path(background_color: svgtypes::Color, area: NonZeroRect) -> Path {
    let fill = Fill {
        paint: Paint::Color(Color::new_rgb(
            background_color.red,
            background_color.green,
            background_color.blue,
        )),
        opacity: NormalizedF32::new_clamped(background_color.alpha as f32 / f32::from(u8::MAX)),
        ..Default::default()
    };

    let mut path = Path::from_rect(area);
    path.fill = Some(fill);

    path
}

pub(super) fn resolve_svg_size(
    svg: &SvgNode,
    opt: &Options,
    shared_fontdb: Rc<RefCell<Arc<Database>>>,
) -> (Result<Size, Error>, bool) {
    let default_view_box = NonZeroRect::from_xywh(0.0, 0.0, 100.0, 100.0).unwrap();
    let mut state = root_state(default_view_box, opt, shared_fontdb);
    let def = Length::new(100.0, Unit::Percent);
    let width: Length = svg.attribute(AId::Width).unwrap_or(def);
    let height: Length = svg.attribute(AId::Height).unwrap_or(def);
    let view_box = svg.parse_viewbox();
    let restore_viewbox =
        view_box.is_none() && (width.unit == Unit::Percent || height.unit == Unit::Percent);
    let size = if let Some(vbox) = view_box {
        state.view_box = vbox;
        size_with_view_box(svg, &state, vbox, width, height, def)
    } else {
        Size::from_wh(
            svg.convert_user_length(AId::Width, &state, def),
            svg.convert_user_length(AId::Height, &state, def),
        )
    };
    (size.ok_or(Error::InvalidSize), restore_viewbox)
}

fn size_with_view_box(
    svg: &SvgNode,
    state: &State,
    vbox: NonZeroRect,
    width: Length,
    height: Length,
    def: Length,
) -> Option<Size> {
    let w = if width.unit == Unit::Percent {
        vbox.width() * (width.number as f32 / 100.0)
    } else {
        svg.convert_user_length(AId::Width, state, def)
    };
    let h = if height.unit == Unit::Percent {
        vbox.height() * (height.number as f32 / 100.0)
    } else {
        svg.convert_user_length(AId::Height, state, def)
    };
    size_from_view_box(svg, vbox, w, h)
}

fn size_from_view_box(svg: &SvgNode, vbox: NonZeroRect, w: f32, h: f32) -> Option<Size> {
    match (
        svg.attribute::<Length>(AId::Width),
        svg.attribute::<Length>(AId::Height),
    ) {
        (Some(_), None) => Size::from_wh(w, vbox.height() * w / vbox.width()),
        (None, Some(_)) => Size::from_wh(vbox.width() * h / vbox.height(), h),
        (_, _) => Size::from_wh(w, h),
    }
}

/// Calculates SVG's size and viewBox in case there were not set.
///
/// Simply iterates over all nodes and calculates a bounding box.
fn calculate_svg_bbox(tree: &mut Tree) {
    let bbox = tree.root.abs_bounding_box();
    if let Some(size) = Size::from_wh(bbox.right(), bbox.bottom()) {
        tree.size = size;
    }
}

#[inline(never)]
pub(in crate::svg_engine::usvg::parser) fn convert_children(
    parent_node: SvgNode,
    state: &State,
    cache: &mut Cache,
    parent: &mut Group,
) {
    for node in parent_node.children() {
        convert_element(node, state, cache, parent);
    }
}
