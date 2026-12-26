use super::super::super::composite::TextRasterizer;
use super::{skia_matrix, transformed_text_bounds};
use resvg::usvg::{Node, Options, Tree};
use skia_safe::Point as SkiaPoint;
use tiny_skia::{Color, Pixmap, Transform};

const OFFSCREEN_WIDTH: u32 = 80;
const OFFSCREEN_HEIGHT: u32 = 40;
const OFFSCREEN_TRANSLATION: f32 = 4096.0;

fn font_with_vertical_outline() -> Result<Vec<u8>, String> {
    use crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES;
    use write_fonts::{
        FontBuilder,
        read::{FontRef, TableProvider},
        types::Tag,
    };

    const GLYF: Tag = Tag::new(b"glyf");
    /* WHY: 点 (100, 0) と (100, 600) を閉じ、幅ゼロのTrueType輪郭を作る。 */
    const VERTICAL_OUTLINE: &[u8] = &[
        0, 1, 0, 100, 0, 0, 0, 100, 2, 88, 0, 1, 0, 0, 0x33, 0x11, 100, 2, 88,
    ];
    let original = FontRef::new(FONT_BYTES).map_err(|error| error.to_string())?;
    let range = outline_range(&original, 'A')?;
    let mut outlines = original
        .data_for_tag(GLYF)
        .ok_or("glyf missing")?
        .as_bytes()
        .to_vec();
    let slot = outlines.get_mut(range).ok_or("glyph slot missing")?;
    assert!(VERTICAL_OUTLINE.len() <= slot.len());
    slot.fill(0);
    slot[..VERTICAL_OUTLINE.len()].copy_from_slice(VERTICAL_OUTLINE);
    let mut builder = FontBuilder::new();
    builder.add_raw(GLYF, &outlines);
    Ok(builder.copy_missing_tables(original).build())
}

fn outline_range(
    font: &write_fonts::read::FontRef<'_>,
    character: char,
) -> Result<std::ops::Range<usize>, String> {
    use write_fonts::read::TableProvider;

    let index = font
        .cmap()
        .map_err(|error| error.to_string())?
        .map_codepoint(character)
        .ok_or("character mapping missing")?
        .to_u32() as usize;
    let loca = font.loca(None).map_err(|error| error.to_string())?;
    let start = loca.get_raw(index).ok_or("glyph start missing")? as usize;
    let end = loca.get_raw(index + 1).ok_or("glyph end missing")? as usize;
    Ok(start..end)
}

#[path = "svg_rasterize_html_glyph_surface_crop_tests.rs"]
mod crop_tests;
