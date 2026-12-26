/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    AId, Arc, Cache, Database, EId, Error, Group, NonZeroRect, Options, Rc, RefCell, Size, State,
    SvgNode, Tree, Unit, ViewBox, convert_svg_root, finish_svg_tree, resolve_svg_size, string_hash,
    svgtree,
};

/// - If `Document` doesn't have a valid size - returns `Error::InvalidSize`.
pub(in crate::svg_engine::usvg::parser) fn convert_doc(
    svg_doc: &svgtree::Document,
    opt: &Options,
) -> Result<Tree, Error> {
    let svg = svg_doc.root_element();
    let shared_fontdb = Rc::new(RefCell::new(opt.fontdb.clone()));
    let (size, restore_viewbox) = resolve_svg_size(&svg, opt, shared_fontdb.clone());
    let size = size?;
    let view_box = svg_view_box(svg, size);
    let background_color = svg_background(svg);
    let mut tree = empty_svg_tree(size, opt);
    tree.has_explicit_view_box = svg.parse_viewbox().is_some();
    if !svg.is_visible_element(opt) {
        return Ok(tree);
    }
    let state = root_state(view_box.rect, opt, shared_fontdb.clone());
    let shared_fontdb = state.fontdb.clone();
    let mut cache = Cache::new(opt.fontdb.clone(), shared_fontdb);
    collect_source_ids(svg_doc, &mut cache);
    convert_svg_root(
        svg_doc,
        &state,
        &mut cache,
        &mut tree,
        view_box,
        background_color,
    );
    finish_svg_tree(&mut tree, cache, restore_viewbox);
    Ok(tree)
}

fn svg_view_box(svg: SvgNode, size: Size) -> ViewBox {
    ViewBox {
        rect: svg
            .parse_viewbox()
            .unwrap_or_else(|| size.to_non_zero_rect(0.0, 0.0)),
        aspect: svg.attribute(AId::PreserveAspectRatio).unwrap_or_default(),
    }
}

fn svg_background(svg: SvgNode) -> Option<svgtypes::Color> {
    svg.attribute::<&str>(AId::BackgroundColor)
        .and_then(|s| svgtypes::Paint::from_str(s).ok())
        .and_then(|paint| match paint {
            svgtypes::Paint::Color(c) => Some(c),
            _ => None,
        })
}

fn empty_svg_tree(size: Size, opt: &Options) -> Tree {
    Tree {
        size,
        has_explicit_view_box: false,
        root: Group::empty(),
        linear_gradients: Vec::new(),
        radial_gradients: Vec::new(),
        patterns: Vec::new(),
        clip_paths: Vec::new(),
        masks: Vec::new(),
        filters: Vec::new(),
        fontdb: opt.fontdb.clone(),
    }
}

pub(super) fn root_state<'a>(
    view_box: NonZeroRect,
    opt: &'a Options<'a>,
    fontdb: Rc<RefCell<Arc<Database>>>,
) -> State<'a> {
    State {
        parent_clip_path: None,
        context_element: None,
        parent_markers: Vec::new(),
        fe_image_link: false,
        view_box,
        use_size: (None, None),
        opt,
        fontdb,
    }
}

pub(super) fn collect_source_ids(svg_doc: &svgtree::Document, cache: &mut Cache) {
    for node in svg_doc.descendants() {
        let Some(tag) = node.tag_name() else {
            continue;
        };
        if matches!(
            tag,
            EId::ClipPath
                | EId::Filter
                | EId::LinearGradient
                | EId::Mask
                | EId::Pattern
                | EId::RadialGradient
                | EId::Image
        ) && !node.element_id().is_empty()
        {
            cache.all_ids.insert(string_hash(node.element_id()));
        }
    }
}
