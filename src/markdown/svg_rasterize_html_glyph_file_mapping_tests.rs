use super::HtmlGlyphRasterizer;
use crate::markdown::svg_rasterize::composite::TextRasterizer;
use crate::markdown::svg_rasterize::font_file_fixture;
use crate::markdown::svg_rasterize::html_glyph::baseline::resolved_policy;
use crate::markdown::svg_rasterize::physical_font_face::verification_support::font_with_only;
use resvg::usvg;
use resvg::usvg::fontdb::{Database, ID, Source};
use std::path::Path;
use std::sync::Arc;
use tiny_skia::{Pixmap, Transform};
use write_fonts::types::Tag;

const SHARED_FONT_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="32"><text id="run" x="1" y="24" font-family="Noto Sans" font-size="16">AV</text></svg>"#;
const SHARED_FONT_WIDTH: u32 = 64;
const SHARED_FONT_HEIGHT: u32 = 32;

fn shared_font_fixture() -> Result<(tempfile::TempDir, Database, ID), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let path = directory.path().join("font.ttf");
    std::fs::write(&path, font_file_fixture::FONT_BYTES).map_err(|error| error.to_string())?;
    let data = Arc::new(font_file_fixture::FONT_BYTES.to_vec());
    let mut database = Database::new();
    let ids = database.load_font_source(Source::SharedFile(path, data));
    let id = *ids.first().ok_or("shared fixture face missing")?;
    Ok((directory, database, id))
}

fn registered_file_matches(rasterizer: &HtmlGlyphRasterizer<'_>, id: ID, path: &Path) -> bool {
    rasterizer.map_face_data(id, path).is_ok()
}

fn assert_different_file_rejected(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
) -> Result<(), String> {
    let mismatch_path =
        std::env::temp_dir().join(format!("krr-font-mismatch-{}.ttf", std::process::id()));
    let mut mismatch = font_file_fixture::FONT_BYTES.to_vec();
    mismatch.push(0);
    std::fs::write(&mismatch_path, mismatch).map_err(|error| error.to_string())?;
    let result = assert_map_error(rasterizer, id, &mismatch_path, "differs from parsed face");
    std::fs::remove_file(&mismatch_path).map_err(|error| error.to_string())?;
    result
}

fn assert_missing_file_rejected(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
) -> Result<(), String> {
    let missing_path =
        std::env::temp_dir().join(format!("krr-font-missing-{}.ttf", std::process::id()));
    if missing_path.exists() {
        return Err("missing-font fixture path unexpectedly exists".to_owned());
    }
    assert_map_error(rasterizer, id, &missing_path, "cannot be mapped")
}

fn assert_map_error(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
    path: &Path,
    expected: &str,
) -> Result<(), String> {
    let error = rasterizer
        .map_face_data(id, path)
        .err()
        .ok_or_else(|| format!("physical font path unexpectedly accepted: {expected}"))?;
    if !error.contains(expected) {
        return Err(format!(
            "expected font error containing {expected:?}, got {error:?}"
        ));
    }
    Ok(())
}

#[path = "svg_rasterize_html_glyph_file_mapping_shared_source_tests.rs"]
mod shared_source_tests;
