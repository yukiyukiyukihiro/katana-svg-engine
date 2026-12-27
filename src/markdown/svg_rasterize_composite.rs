use super::provenance::AuthoredClipInfo;
use resvg::usvg;
use std::cell::RefCell;
use tiny_skia::Transform;
#[path = "svg_rasterize_composite_groups.rs"]
mod groups;
#[path = "svg_rasterize_composite_layers.rs"]
mod layers;
#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_linear_component_transfer.rs"]
mod linear_component_transfer;
#[path = "svg_rasterize_composite_mask.rs"]
mod mask;
#[path = "svg_rasterize_composite_nodes.rs"]
mod nodes;
use nodes::{render_children_at_origin, render_children_with_text};
#[path = "svg_rasterize_composite_path.rs"]
pub(super) mod path;
#[path = "svg_rasterize_composite_routing.rs"]
mod routing;
#[path = "svg_rasterize_composite_text.rs"]
mod text;
use routing::{
    contains_clip_ancestor_blend, is_traversable_group, render_root_children,
    render_traversable_group,
};
pub(crate) use text::TextRasterizer;
pub(crate) struct SvgCompositeRenderer;

#[derive(Clone, Copy)]
struct TileContext<'a> {
    origin: (i32, i32),
    frame: (i32, u32),
    scratch: &'a RefCell<Option<TileScratch>>,
}

enum TileScratch {
    #[cfg(target_os = "macos")]
    Mapped(memmap2::MmapMut),
    Heap(Vec<u8>),
}

impl TileScratch {
    /// macOSでは描画後に一時領域をOSへ返せるよう、匿名マッピングを優先する。
    fn new(size: usize) -> Self {
        let heap = || Self::Heap(vec![0; size]);
        #[cfg(target_os = "macos")]
        {
            memmap2::MmapMut::map_anon(size).map_or_else(|_| heap(), Self::Mapped)
        }
        #[cfg(not(target_os = "macos"))]
        heap()
    }
}

impl AsMut<[u8]> for TileScratch {
    fn as_mut(&mut self) -> &mut [u8] {
        match self {
            #[cfg(target_os = "macos")]
            Self::Mapped(mapping) => mapping,
            Self::Heap(bytes) => bytes,
        }
    }
}

fn pixmap_width(pixmap: &tiny_skia::PixmapMut<'_>) -> i32 {
    /* WHY: tiny-skiaは生成時にRGBAの行バイト数がi32に収まる幅だけを受け入れる。 */
    pixmap.width() as i32
}

impl TileContext<'_> {
    fn cropped(self, crop: tiny_skia::IntRect) -> Result<Self, String> {
        let x = self
            .origin
            .0
            .checked_add(crop.x())
            .ok_or("SVG crop origin overflow")?;
        let y = self
            .origin
            .1
            .checked_add(crop.y())
            .ok_or("SVG crop origin overflow")?;
        Ok(Self {
            origin: (x, y),
            ..self
        })
    }
}
impl SvgCompositeRenderer {
    #[cfg(test)]
    pub(crate) fn render(
        tree: &usvg::Tree,
        transform: Transform,
        pixmap: &mut tiny_skia::PixmapMut<'_>,
        authored_clip_info: &AuthoredClipInfo,
    ) -> Result<(), String> {
        Self::render_with_text(tree, transform, pixmap, authored_clip_info, None)
    }
    pub(crate) fn render_with_text(
        tree: &usvg::Tree,
        transform: Transform,
        pixmap: &mut tiny_skia::PixmapMut<'_>,
        authored_clip_info: &AuthoredClipInfo,
        text_rasterizer: Option<&dyn TextRasterizer>,
    ) -> Result<(), String> {
        #[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
        super::SvgRasterizeOps::record_render_dispatch(
            text_rasterizer.is_some(),
            authored_clip_info.has_object_bounding_box,
        );
        if authored_clip_info.has_object_bounding_box {
            resvg::SvgRenderer::render(tree, transform, pixmap);
            return Ok(());
        }
        render_root_children(tree, transform, pixmap, authored_clip_info, text_rasterizer)
    }
    pub(crate) fn needs_authored_clip_ids(tree: &usvg::Tree) -> bool {
        contains_clip_ancestor_blend(tree.root(), false, &AuthoredClipInfo::default())
    }
}

#[cfg(test)]
#[path = "svg_rasterize_composite_stroke_bounds_tests.rs"]
mod stroke_bounds_tests;

#[cfg(test)]
#[path = "svg_rasterize_composite_mask_tests.rs"]
mod mask_tests;

#[cfg(test)]
#[path = "svg_rasterize_composite_tests.rs"]
mod tests;
