use super::nodes::{render_children_at_origin, render_children_with_text};
use super::{
    AuthoredClipInfo, SvgCompositeRenderer, TextRasterizer, TileContext, layers, pixmap_width,
};
use resvg::usvg;
use std::cell::RefCell;
use tiny_skia::Transform;

pub(super) fn render_root_children(
    tree: &usvg::Tree,
    transform: Transform,
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    authored_clip_info: &AuthoredClipInfo,
    text_rasterizer: Option<&dyn TextRasterizer>,
) -> Result<(), String> {
    let needs_authored_clip_ids = SvgCompositeRenderer::needs_authored_clip_ids(tree);
    let scratch = RefCell::default();
    let origin = Some(TileContext {
        origin: (0, 0),
        frame: (pixmap_width(pixmap), pixmap.height()),
        scratch: &scratch,
    });
    match text_rasterizer {
        Some(text_rasterizer) => render_root_with_text(
            tree,
            transform,
            pixmap,
            authored_clip_info,
            text_rasterizer,
            origin,
        ),
        None if needs_authored_clip_ids => {
            render_children_with_text(tree.root(), transform, pixmap, authored_clip_info, None)
        }
        None => {
            resvg::SvgRenderer::render(tree, transform, pixmap);
            Ok(())
        }
    }
}

fn render_root_with_text(
    tree: &usvg::Tree,
    transform: Transform,
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    authored_clip_info: &AuthoredClipInfo,
    text_rasterizer: &dyn TextRasterizer,
    origin: Option<TileContext<'_>>,
) -> Result<(), String> {
    render_children_at_origin(
        tree.root(),
        transform.pre_concat(tree.root().transform()),
        pixmap,
        authored_clip_info,
        Some(text_rasterizer),
        origin,
    )
}

pub(super) fn contains_clip_ancestor_blend(
    group: &usvg::Group,
    clip_ancestor: bool,
    authored_clip_info: &AuthoredClipInfo,
) -> bool {
    for node in group.children() {
        let usvg::Node::Group(child) = node else {
            continue;
        };
        if !is_traversable_group(child) {
            if has_nonisolating_blend(child, clip_ancestor) {
                return true;
            }
            continue;
        }
        let generated_clip = generated_viewport_clip(child, authored_clip_info);
        if child.clip_path().is_some() && !generated_clip {
            continue;
        }
        let has_clip = clip_ancestor || generated_clip;
        if contains_clip_ancestor_blend(child, has_clip, authored_clip_info) {
            return true;
        }
    }
    false
}

pub(super) fn is_traversable_group(group: &usvg::Group) -> bool {
    group.opacity().get() == 1.0
        && group.blend_mode() == usvg::BlendMode::Normal
        && !group.isolate()
        && group.filters().is_empty()
        && group.mask().is_none()
}

fn has_nonisolating_blend(group: &usvg::Group, clip_ancestor: bool) -> bool {
    clip_ancestor
        && group.opacity().get() == 1.0
        && group.blend_mode() != usvg::BlendMode::Normal
        && !group.isolate()
        && group.filters().is_empty()
        && group.mask().is_none()
        && group.clip_path().is_none()
}

fn generated_viewport_clip(group: &usvg::Group, authored_clip_info: &AuthoredClipInfo) -> bool {
    group
        .clip_path()
        .is_some_and(|clip| is_generated_viewport_clip(clip, authored_clip_info))
}

pub(super) fn render_traversable_group(
    node: &usvg::Node,
    group: &usvg::Group,
    transform: Transform,
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    authored_clip_info: &AuthoredClipInfo,
    text_rasterizer: Option<&dyn TextRasterizer>,
    origin: Option<TileContext<'_>>,
) -> Result<(), String> {
    let child_transform = transform.pre_concat(group.transform());
    let clip = group.clip_path();
    if clip.is_some_and(|clip| !is_generated_viewport_clip(clip, authored_clip_info)) {
        layers::render_existing_node(node, transform, pixmap);
        return Ok(());
    }
    layers::render_group_with_viewport_clip(
        group,
        (clip, child_transform),
        pixmap,
        authored_clip_info,
        text_rasterizer,
        origin,
    )
}

fn is_generated_viewport_clip(
    clip: &usvg::ClipPath,
    authored_clip_info: &AuthoredClipInfo,
) -> bool {
    authored_clip_info.generated_ids.contains(clip.id())
        || (!authored_clip_info.ids.contains(clip.id()) && clip.transform().is_identity())
}
