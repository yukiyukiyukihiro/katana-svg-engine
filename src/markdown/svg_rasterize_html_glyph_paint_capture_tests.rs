use super::super::{HtmlGlyphRasterizer, Prepared, PreparedSpan};
use super::{
    PaintCaptureScope, capture, draw_identity_glyphs, draw_transformed_glyphs, text_font,
    text_paint,
};
use resvg::usvg::{Node, Options, Tree};
use skia_safe::{Data, Font, FontMgr, M44, Point, Typeface, surfaces};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "svg_rasterize_html_glyph_paint_capture_selection_tests.rs"]
mod selection_tests;
#[path = "svg_rasterize_html_glyph_paint_capture_source_tests.rs"]
mod source_tests;

const FAMILY: &str = "Noto Sans";
const SAMPLE: &str = "AV";
static TEMP_FONT_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn prepared_fixture(
    transformed: bool,
) -> Result<
    (
        PreparedSpan,
        Typeface,
        crate::markdown::svg_rasterize::font_file_fixture::FontFileFixture,
    ),
    String,
> {
    let fixture = crate::markdown::svg_rasterize::font_file_fixture::create(
        temp_font_path(),
        crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES,
    )
    .map_err(|error| error.to_string())?;
    let tree = parse_fixture_tree(&fixture, transformed)?;
    let (span, typeface) = prepare_first_span(&tree)?;
    Ok((span, typeface, fixture))
}

fn parse_fixture_tree(
    fixture: &crate::markdown::svg_rasterize::font_file_fixture::FontFileFixture,
    transformed: bool,
) -> Result<Tree, String> {
    let transform = if transformed {
        r#" rotate="12 12""#
    } else {
        ""
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="capture" x="10" y="24" font-family="{FAMILY}" font-size="14"{transform}>{SAMPLE}</text></svg>"#
    );
    Tree::from_str(
        &svg,
        &Options {
            fontdb: Arc::new(fixture.database.clone()),
            ..Options::default()
        },
    )
    .map_err(|error| error.to_string())
}

fn prepare_first_span(tree: &Tree) -> Result<(PreparedSpan, Typeface), String> {
    let Some(Node::Text(text)) = tree.node_by_id("capture") else {
        return Err("capture fixture text missing".into());
    };
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("capture fixture text was not prepared".into());
    };
    let span = spans
        .into_iter()
        .next()
        .ok_or("capture fixture span missing")?;
    let face = rasterizer
        .ensure_face(span.font)?
        .ok_or("capture fixture face unavailable")?;
    let typeface = face.typeface.as_skia().clone();
    Ok((span, typeface))
}

pub(super) fn capture_fixture_draw(
    transformed: bool,
) -> Result<(PreparedSpan, capture::Snapshot), String> {
    let (span, typeface, _fixture) = prepared_fixture(transformed)?;
    let mut surface =
        surfaces::raster_n32_premul((128, 64)).ok_or("capture test surface unavailable")?;
    let scope = PaintCaptureScope::enter();
    let font = text_font(&span, &typeface, 1.0);
    let paint = text_paint(&span);
    if transformed {
        draw_transformed_glyphs(surface.canvas(), &span, &font, &paint, 1.0)?;
    } else {
        draw_identity_glyphs(surface.canvas(), &span, &font, &paint, 1.0)?;
    }
    Ok((span, scope.snapshot()))
}

pub(super) fn bundled_typeface() -> Result<Typeface, String> {
    FontMgr::default()
        .new_from_data(
            Data::new_copy(crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES),
            Some(0),
        )
        .ok_or_else(|| "bundled capture test typeface unavailable".to_owned())
}

pub(super) fn record_test_event(font: &Font, coordinate: f32) {
    let glyph_ids = [1_u16];
    let positions = [Point::new(coordinate, coordinate + 1.0)];
    capture::record_draw(
        font,
        &glyph_ids,
        &positions,
        Point::new(coordinate + 2.0, coordinate + 3.0),
        M44::default(),
    );
}

fn temp_font_path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "krr-glyph-paint-capture-{}-{}.ttf",
        std::process::id(),
        TEMP_FONT_COUNTER.fetch_add(1, Ordering::Relaxed)
    ))
}

#[path = "svg_rasterize_html_glyph_paint_capture_events_tests.rs"]
mod events_tests;

use events_tests::assert_transformed_capture;
