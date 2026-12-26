use super::{FontFaceCacheScope, font_for_face};
use resvg::usvg::fontdb::{Database, Source};
use std::path::{Path, PathBuf};

const EMBEDDED_FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
const SINGLE_FACE_TTC_HEADER: &[u8] = b"ttcf\0\x01\0\0\0\0\0\x01";
const FIRST_SFNT_TABLE_OFFSET: std::ops::Range<usize> = 20..24;
const FIRST_SFNT_TABLE_LENGTH: std::ops::Range<usize> = 24..28;

fn temp_path(label: &str, extension: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    std::env::temp_dir().join(format!(
        "krr-lazy-directory-{label}-{}-{stamp}.{extension}",
        std::process::id()
    ))
}

fn database_with_replaced_file(
    valid_source: Source,
    source_index: u32,
    replacement: &Path,
    requested_index: u32,
) -> Result<(Database, resvg::usvg::fontdb::ID), String> {
    let mut source_database = Database::new();
    match valid_source {
        Source::File(path) => {
            source_database.load_font_source(Source::File(path));
        }
        Source::Binary(data) => {
            source_database.load_font_data(data.as_ref().as_ref().to_vec());
        }
        Source::SharedFile(_, _) => return Err("shared source is not a draft input".to_string()),
    }
    let mut info = source_database
        .faces()
        .find(|face| face.index == source_index)
        .cloned()
        .ok_or_else(|| format!("source face {source_index} missing"))?;
    info.source = Source::File(replacement.to_path_buf());
    info.index = requested_index;
    let mut database = Database::new();
    let face = database.push_face_info(info);
    Ok((database, face))
}

fn assert_rejected(database: &Database, face: resvg::usvg::fontdb::ID) {
    let _scope = FontFaceCacheScope::enter();
    assert!(font_for_face(database, face).is_none());
    assert!(super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_none()));
}

#[cfg(target_os = "macos")]
fn real_ttc_bytes() -> Result<Vec<u8>, String> {
    let source = Path::new("/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc");
    if !source.exists() {
        return Err("expected Hiragino W3 TTC path".to_string());
    }
    std::fs::read(source).map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
fn ttc_database(
    path: &Path,
    requested_index: u32,
) -> Result<(Database, resvg::usvg::fontdb::ID), String> {
    database_with_replaced_file(
        Source::File(Path::new("/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc").to_path_buf()),
        0,
        path,
        requested_index,
    )
}

#[cfg(target_os = "macos")]
fn assert_rejected_ttc_directory_case(
    label: &str,
    range: std::ops::Range<usize>,
    replacement: &[u8],
    requested_index: u32,
) -> Result<(), String> {
    let path = temp_path(label, "ttc");
    let mut bytes = real_ttc_bytes()?;
    bytes[range].copy_from_slice(replacement);
    std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
    let (database, face) = ttc_database(&path, requested_index)?;
    assert_rejected(&database, face);
    std::fs::remove_file(path).map_err(|error| error.to_string())
}

#[test]
fn deleted_font_poisons_lazy_table_source_and_fresh_source_recovers()
-> Result<(), Box<dyn std::error::Error>> {
    use read_fonts::TableProvider;
    use std::sync::atomic::Ordering;

    let directory = tempfile::tempdir()?;
    let path = directory.path().join("font.ttf");
    std::fs::write(&path, EMBEDDED_FONT_BYTES)?;
    let stale = super::lazy_table::load(&path, 0)?;
    std::fs::remove_file(&path)?;
    assert!(stale.font.tables().name().is_err());
    assert!(stale.poisoned.load(Ordering::Acquire));

    std::fs::write(&path, EMBEDDED_FONT_BYTES)?;
    let fresh = super::lazy_table::load(&path, 0)?;
    assert!(fresh.font.tables().name().is_ok());
    assert!(!fresh.poisoned.load(Ordering::Acquire));
    Ok(())
}

#[path = "svg_rasterize_text_harfrust_lazy_table_directory_table_format_tests.rs"]
mod table_format_tests;
