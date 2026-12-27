use std::sync::Arc;

use fontdb::{Database, Source};
use fontique::{SourceCache, SourceId, SourceInfo, SourceKind};
use harfrust::Font;

use super::{FontOpticalSizing, Glyph, ResolvedFont, cached_shaping};
use crate::svg_engine::usvg::FontVariation;

struct ShapeInput<'a> {
    text: &'a str,
    font: &'a Arc<ResolvedFont>,
    small_caps: bool,
    apply_kerning: bool,
    variations: &'a [FontVariation],
    font_size: f32,
    font_optical_sizing: FontOpticalSizing,
    fontdb: &'a Database,
}

pub(super) fn shape_text_with_font(
    text: &str,
    font: Arc<ResolvedFont>,
    small_caps: bool,
    apply_kerning: bool,
    variations: &[crate::svg_engine::usvg::FontVariation],
    font_size: f32,
    font_optical_sizing: crate::svg_engine::usvg::FontOpticalSizing,
    fontdb: &fontdb::Database,
) -> Option<Vec<Glyph>> {
    let input = ShapeInput {
        text,
        font: &font,
        small_caps,
        apply_kerning,
        variations,
        font_size,
        font_optical_sizing,
        fontdb,
    };
    #[cfg(target_os = "macos")]
    if let Some(result) =
        super::super::font_loader::with_font(fontdb, font.id, |base| input.shape(base))
    {
        return result;
    }
    input.shape(&input.load_font()?)
}

impl ShapeInput<'_> {
    fn load_font(&self) -> Option<Font> {
        let (source, index) = self.fontdb.face_source(self.font.id)?;
        match source {
            Source::Binary(data) | Source::SharedFile(_, data) => Font::new(data, index),
            Source::File(path) => {
                /* WHY: 大きなTTCを複製せず、マッピングの寿命はこの字形選択の間に限定する。 */
                let source = SourceInfo::new(SourceId::new(), SourceKind::Path(Arc::from(path)));
                let mapped = SourceCache::default().get(&source)?;
                Font::new(mapped.into_raw_parts().0, index)
            }
        }
    }

    fn shape(&self, base: &Font) -> Option<Vec<Glyph>> {
        cached_shaping::shape(
            base,
            self.text,
            self.font,
            self.small_caps,
            self.apply_kerning,
            self.variations,
            self.font_size,
            self.font_optical_sizing,
        )
    }
}
