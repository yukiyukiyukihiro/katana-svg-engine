use super::*;

pub(super) fn verify_rewrite_reprobes(
    fixture: &FileDatabase,
    replacement: &[u8],
) -> Result<(), String> {
    let before = generation(&fixture.database, fixture.file_id);
    assert_eq!(
        before.durable_reusable(),
        super::super::super::super::super::font::file_stamp_durable_reusable(&fixture.file.0)
    );
    assert_probe_policy(&fixture.database, fixture.file_id, true);
    assert_selector_matches_stock(&fixture.database, fixture.base_id, Some(fixture.file_id));
    rewrite_same_modified_time(&fixture.file.0, replacement)?;
    #[cfg(windows)]
    assert_eq!(before, generation(&fixture.database, fixture.file_id));
    assert_probe_policy(&fixture.database, fixture.file_id, false);
    assert_selector_matches_stock(&fixture.database, fixture.base_id, None);
    Ok(())
}

fn assert_probe_policy(database: &Arc<Database>, id: ID, _supported: bool) {
    #[cfg(windows)]
    {
        assert_eq!(
            probe_character(database, id, 'A'),
            Err("file cmap probe failed".into())
        );
        assert_global_cache_empty();
    }
    #[cfg(not(windows))]
    assert_eq!(probe_character(database, id, 'A'), Ok(_supported));
}

#[cfg(windows)]
fn assert_global_cache_empty() {
    assert!(cache().lock().is_ok_and(|cache| cache.entries.is_empty()));
}

fn assert_selector_matches_stock(database: &Arc<Database>, base_id: ID, expected: Option<ID>) {
    let excluded = [base_id];
    let stock = resvg::usvg::FontResolver::default_fallback_selector();
    let optimized = super::super::super::super::selector::html_selector();
    let (stock_result, optimized_result) =
        super::super::super::super::super::with_validated_tree_parse(|| {
            (
                stock('A', &excluded, &mut Arc::clone(database)),
                optimized('A', &excluded, &mut Arc::clone(database)),
            )
        });
    assert_eq!((stock_result, optimized_result), (expected, expected));
    #[cfg(windows)]
    assert_global_cache_empty();
}

fn probe_character(database: &Arc<Database>, id: ID, character: char) -> Result<bool, String> {
    super::super::super::super::super::with_validated_tree_parse(|| {
        super::super::super::super::probe::has_char(database, id, character)
    })
    .map_err(|_| "file cmap probe failed".to_string())
}

fn rewrite_same_modified_time(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let original_len = std::fs::metadata(path)
        .map_err(|error| error.to_string())?
        .len();
    if u64::try_from(bytes.len()).map_err(|error| error.to_string())? != original_len {
        return Err("rewrite changed font length".into());
    }
    rewrite_with_same_modified_time(path, bytes).map_err(|error| error.to_string())
}

#[test]
fn existing_font_file_is_preserved_until_owner_cleanup() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = file_database(FONT_BYTES)?;
    let path = fixture.file.0.clone();
    let original = std::fs::read(&path)?;
    let expected = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .err()
        .ok_or("exclusive create unexpectedly succeeded")?;
    assert_eq!(expected.kind(), std::io::ErrorKind::AlreadyExists);
    let actual = create_test_font_file(path.clone(), b"replacement")
        .err()
        .ok_or("existing fixture unexpectedly replaced")?;
    assert_eq!(actual, expected.to_string());
    assert_eq!(std::fs::read(&path)?, original);
    drop(fixture);
    assert!(!path.exists());
    Ok(())
}

#[test]
fn rewrite_preserves_bytes_and_modified_time() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = file_database(FONT_BYTES)?;
    let path = &fixture.file.0;
    let original = std::fs::read(path)?;
    let modified = std::fs::metadata(path)?.modified()?;
    let mut replacement = original.clone();
    replacement[0] ^= 1;
    rewrite_with_same_modified_time(path, &replacement)?;
    assert_ne!(original, replacement);
    assert_eq!(original.len(), replacement.len());
    assert_eq!(std::fs::read(path)?, replacement);
    assert_eq!(std::fs::metadata(path)?.modified()?, modified);
    Ok(())
}

#[test]
fn rewrite_missing_file_returns_not_found() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = file_database(FONT_BYTES)?;
    let path = &fixture.file.0;
    case_bodies::remove_font_file(path)?;
    case_bodies::assert_missing_font_removal(path)?;
    let error = rewrite_with_same_modified_time(path, b"replacement")
        .err()
        .ok_or("missing rewrite unexpectedly succeeded")?;
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(!path.exists());
    Ok(())
}
