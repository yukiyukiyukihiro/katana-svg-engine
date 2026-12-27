use super::super::font::{font_has_char, font_source_generation, matching_font_face};
use super::test_support::write_file_with_new_modified_time;
use super::{
    HtmlFallbackKey, MAX_FILE_DEPENDENCIES, cached_html_face,
    fallback_cache::{
        HtmlFallbackCacheEntry, MAX_CACHED_HTML_FALLBACK_DATABASES, MAX_CACHED_HTML_FALLBACK_FACES,
        insert_existing_html_face, insert_html_face,
    },
    fallback_generation::HtmlFallbackSelection,
    font_with_only_b_cmap, html_font_runs, table_record,
};
use crate::markdown::svg_rasterize::font::{bundled_font_db, html_font_db_for_text};
use resvg::usvg;
use std::collections::{HashMap, HashSet};
use std::sync::{
    Arc, Weak,
    atomic::{AtomicUsize, Ordering},
};

static TEMP_FONT_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempFontFile(std::path::PathBuf);

impl Drop for TempFontFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

type CmapFontFixture = (usvg::fontdb::FaceInfo, Vec<u8>, Vec<u8>);
type FixtureResult<T> = Result<T, Box<dyn std::error::Error>>;

fn cmap_font_fixture() -> FixtureResult<CmapFontFixture> {
    let bundled = bundled_font_db();
    let face = bundled
        .faces()
        .next()
        .ok_or("bundled face missing")?
        .clone();
    let original = bundled
        .with_face_data(face.id, |data, _| data.to_vec())
        .ok_or("font bytes missing")?;
    let replacement = font_with_only_b_cmap(&original)?;
    Ok((face, original, replacement))
}

#[test]
fn cmap_fixture_rejects_a_missing_table_tag() -> FixtureResult<()> {
    let (_, original, _) = cmap_font_fixture()?;
    assert!(table_record(&original, b"miss").is_err());
    Ok(())
}

fn temp_font_file(
    prefix: &str,
    bytes: &[u8],
) -> Result<(std::path::PathBuf, TempFontFile), std::io::Error> {
    let path = std::env::temp_dir().join(format!(
        "krr-fallback-generation-{prefix}-{}-{}.ttf",
        std::process::id(),
        TEMP_FONT_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, bytes)?;
    Ok((path.clone(), TempFontFile(path)))
}

fn three_face_file_database(
    face: usvg::fontdb::FaceInfo,
    third_face_bytes: &[u8],
    unsupported_bytes: &[u8],
    path: &std::path::Path,
    third_face_weight: Option<usvg::fontdb::Weight>,
) -> (
    Arc<usvg::fontdb::Database>,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
) {
    let mut base_face = face.clone();
    base_face.source = usvg::fontdb::Source::Binary(Arc::new(unsupported_bytes.to_vec()));
    let mut file_face = face.clone();
    file_face.source = usvg::fontdb::Source::File(path.to_path_buf());
    let mut third_face = face;
    third_face.source = usvg::fontdb::Source::Binary(Arc::new(third_face_bytes.to_vec()));
    if let Some(weight) = third_face_weight {
        third_face.weight = weight;
    }
    let mut database = usvg::fontdb::Database::new();
    let base = database.push_face_info(base_face);
    let file = database.push_face_info(file_face);
    let third = database.push_face_info(third_face);
    (Arc::new(database), base, file, third)
}

fn fallback_file_database(
    face: usvg::fontdb::FaceInfo,
    bytes: &[u8],
    unsupported_bytes: &[u8],
    path: &std::path::Path,
) -> (
    Arc<usvg::fontdb::Database>,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
) {
    three_face_file_database(face, bytes, unsupported_bytes, path, None)
}

fn base_file_database(
    face: usvg::fontdb::FaceInfo,
    bytes: &[u8],
    path: &std::path::Path,
) -> (
    Arc<usvg::fontdb::Database>,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
) {
    let mut base_face = face.clone();
    base_face.source = usvg::fontdb::Source::File(path.to_path_buf());
    let mut fallback_face = face;
    fallback_face.source = usvg::fontdb::Source::Binary(Arc::new(bytes.to_vec()));
    let mut database = usvg::fontdb::Database::new();
    let base = database.push_face_info(base_face);
    let fallback = database.push_face_info(fallback_face);
    (Arc::new(database), base, fallback)
}

fn better_file_database(
    face: usvg::fontdb::FaceInfo,
    original: &[u8],
    unsupported: &[u8],
    path: &std::path::Path,
) -> (
    Arc<usvg::fontdb::Database>,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
) {
    three_face_file_database(
        face,
        original,
        unsupported,
        path,
        Some(usvg::fontdb::Weight(700)),
    )
}

#[path = "svg_rasterize_text_fallback_basic_tests.rs"]
mod basic;

#[path = "svg_rasterize_text_fallback_generation_boundary_tests.rs"]
mod generation_boundary;

#[path = "svg_rasterize_text_fallback_recovery_tests.rs"]
mod recovery;

#[path = "svg_rasterize_text_fallback_eviction_tests.rs"]
mod eviction;
