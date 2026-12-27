use super::HtmlGlyphRasterizer;
use super::{ALPHA_CHANNEL, PreparedSpan, RGBA_CHANNELS, paint};
use resvg::usvg::{
    Node, Options, Tree,
    fontdb::{Database, ID, Weight},
};
use skia_safe::{AlphaType, ColorType, Font, FontMgr, ImageInfo, surfaces};
use std::sync::Arc;

#[path = "svg_rasterize_coretext_raster_candidate_tests.rs"]
mod coretext_raster_candidate_tests;
#[path = "svg_rasterize_html_glyph_file_cache_probe_tests.rs"]
mod file_cache_probe_tests;
#[path = "svg_rasterize_html_glyph_typeface_helvetica_tests.rs"]
mod helvetica_tests;
#[path = "svg_rasterize_html_glyph_native_ttc_probe_tests.rs"]
mod native_ttc_probe_tests;
#[path = "svg_rasterize_html_glyph_typeface_report.rs"]
mod report;
#[path = "svg_rasterize_html_glyph_system_cache_probe_tests.rs"]
mod system_cache_probe_tests;
use report::report_typeface;

const FAMILY: &str = "Trebuchet MS";
const SAMPLE: &str = "AV";
const SAMPLE_FONT_SIZE: f32 = 16.0;
const PIXEL_WIDTH: i32 = 128;
const PIXEL_HEIGHT: i32 = 64;
const OPAQUE_ALPHA: u8 = 255;

#[test]
fn file_and_coretext_typefaces_are_compared_for_regular_and_bold() -> Result<(), String> {
    let database = super::super::font::html_font_db_for_text(FAMILY, SAMPLE);
    let rasterizer = HtmlGlyphRasterizer::new(&database);
    for weight in [Weight::NORMAL, Weight::BOLD] {
        compare_family_weight(&database, &rasterizer, FAMILY, weight)?;
    }
    Ok(())
}

pub(super) fn compare_family_weight(
    database: &Database,
    rasterizer: &HtmlGlyphRasterizer<'_>,
    family: &str,
    weight: Weight,
) -> Result<(), String> {
    let id = find_face(database, family, weight)?;
    let cached = rasterizer
        .ensure_face(id)?
        .ok_or("file typeface unavailable")?;
    let typeface = cached.typeface.as_skia();
    let system = FontMgr::default()
        .legacy_make_typeface(Some(family), typeface.font_style())
        .ok_or("CoreText typeface unavailable")?;
    compare_typefaces(database, rasterizer, id, typeface, &system, family, weight)
}

fn find_face(database: &Database, family: &str, weight: Weight) -> Result<ID, String> {
    database
        .faces()
        .find(|face| face.weight == weight && face.families.iter().any(|(name, _)| name == family))
        .map(|face| face.id)
        .ok_or_else(|| format!("{family} weight {} missing", weight.0))
}

fn physical_source(
    database: &Database,
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
    typeface: &skia_safe::Typeface,
) -> Result<Option<SourceProof>, String> {
    let (_, index) = rasterizer
        .face_file(id)?
        .ok_or("fontdb face is not file-backed")?;
    let Some((data, actual_index)) = typeface.to_existing_font_data() else {
        return Ok(None);
    };
    let same_bytes = database
        .with_face_data(id, |bytes, _| bytes == data.as_bytes())
        .ok_or("fontdb face data missing")?;
    Ok(Some(SourceProof {
        bytes_equal: same_bytes,
        index_equal: index == actual_index,
    }))
}

#[derive(Clone, Copy)]
struct SourceProof {
    bytes_equal: bool,
    index_equal: bool,
}

struct TypefaceMetrics {
    file_glyph_count: usize,
    system_glyph_count: usize,
    width_delta: f32,
    pixel_delta: (usize, u8),
}

pub(super) fn parse_pixel_tree(
    database: &Database,
    family: &str,
    weight: Weight,
) -> Result<Tree, String> {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="run" x="0" y="32" font-family="{family}" font-weight="{}" font-size="{SAMPLE_FONT_SIZE}">AV</text></svg>"#,
        weight.0,
    );
    Tree::from_str(
        &svg,
        &Options {
            fontdb: Arc::new(database.clone()),
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())
}

pub(super) fn prepare_pixel_span(
    text: &resvg::usvg::Text,
    id: ID,
    upem: f32,
    typeface: &skia_safe::Typeface,
) -> Result<PreparedSpan, String> {
    let [span, ..] = text.layouted() else {
        return Err("pixel fixture span missing".into());
    };
    Ok(PreparedSpan {
        fill: [0, 0, 0, OPAQUE_ALPHA],
        font: id,
        typeface: super::CachedTypeface::Skia(typeface.clone()),
        glyphs: span.positioned_glyphs.clone(),
        glyph_ids: pixel_glyph_ids(&span.positioned_glyphs)?,
        upem,
        font_size: SAMPLE_FONT_SIZE,
        synthetic_italic: false,
        baseline_shift: 0.0,
        x_alignment: None,
        chunk_alignment: None,
        fallback_alignment: None,
        effects: None,
        variable_instance: None,
    })
}

fn pixel_glyph_ids(glyphs: &[resvg::usvg::layout::PositionedGlyph]) -> Result<Vec<u16>, String> {
    glyphs
        .iter()
        .map(|glyph| u16::try_from(glyph.id.0).map_err(|_| "glyph id overflow".to_string()))
        .collect()
}

pub(super) fn draw_pixels(
    span: &PreparedSpan,
    typeface: &skia_safe::Typeface,
) -> Result<Vec<u8>, String> {
    let mut pixels = vec![0; PIXEL_WIDTH as usize * PIXEL_HEIGHT as usize * RGBA_CHANNELS];
    let info = ImageInfo::new(
        (PIXEL_WIDTH, PIXEL_HEIGHT),
        ColorType::RGBA8888,
        AlphaType::Premul,
        None,
    );
    let mut surface =
        surfaces::wrap_pixels(&info, pixels.as_mut_slice(), info.min_row_bytes(), None)
            .ok_or("pixel surface allocation failed")?;
    paint::draw_span(surface.canvas(), span, typeface, 1.0)?;
    drop(surface);
    let (rgba, _) = pixels.as_chunks::<RGBA_CHANNELS>();
    if !rgba.iter().any(|pixel| pixel[ALPHA_CHANNEL] != 0) {
        return Err("typeface produced an empty glyph mask".to_string());
    }
    Ok(pixels)
}

pub(super) fn pixel_difference(left: &[u8], right: &[u8]) -> (usize, u8) {
    left.iter()
        .zip(right)
        .fold((0, 0), |(count, maximum), (a, b)| {
            let delta = a.abs_diff(*b);
            (count + usize::from(delta != 0), maximum.max(delta))
        })
}

#[path = "svg_rasterize_html_glyph_typeface_comparison_tests.rs"]
mod comparison_tests;
use comparison_tests::compare_typefaces;

use comparison_tests::combined_typeface_metrics;
