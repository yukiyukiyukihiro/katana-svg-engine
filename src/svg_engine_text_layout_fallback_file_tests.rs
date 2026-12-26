use super::TestResult;
use super::{FONT_SIZE, PRIMARY, requested_font, usvg};
use crate::svg_engine::usvg::layout::DatabaseExt;
use std::sync::Arc;

#[test]
fn removed_font_file_produces_no_glyphs_after_face_resolution() -> TestResult<()> {
    let file = tempfile::NamedTempFile::new()?;
    std::fs::write(file.path(), PRIMARY)?;
    let mut database = usvg::fontdb::Database::new();
    database.load_font_file(file.path())?;
    let id = database.faces().next().ok_or("font file has no face")?.id;
    let font = database
        .load_font(id, &[])
        .ok_or("font cannot be resolved")?;
    file.close()?;
    let mut database = Arc::new(database);
    assert!(database.face(id).is_some());
    let glyphs = usvg::layout::Glyph::shape_text(
        "A",
        Arc::new(font),
        false,
        false,
        &requested_font()?,
        FONT_SIZE,
        usvg::FontOpticalSizing::Auto,
        &usvg::FontResolver::default(),
        &mut database,
    );
    assert!(glyphs.is_empty());
    Ok(())
}
