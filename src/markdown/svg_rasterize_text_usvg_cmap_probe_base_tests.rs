use super::super::super::super::font::FontSourceGeneration;
use super::*;

#[test]
fn changed_file_fails_private_generation_validation() -> Result<(), String> {
    let file = file_database()?;
    let generation =
        super::super::super::super::font::font_source_generation(&file.database, file.face_id);
    let mut append = OpenOptions::new()
        .append(true)
        .open(&file._font.0)
        .map_err(|error| error.to_string())?;
    append
        .write_all(&[APPENDED_MUTATION_BYTE])
        .map_err(|error| error.to_string())?;
    assert!(
        super::super::validate_file_generation(&file.database, file.face_id, &generation).is_err()
    );
    Ok(())
}

#[test]
fn missing_selector_base_face_returns_none() {
    let selector = super::super::super::selector::html_selector();
    let mut database = Arc::new(Database::new());
    assert!(selector('A', &[ID::dummy()], &mut database).is_none());
}

#[test]
fn uncached_generation_distinguishes_binary_and_missing_face() -> Result<(), String> {
    let mut binary_database = Database::new();
    binary_database.load_font_data(FONT_BYTES.to_vec());
    let binary_face = binary_database
        .faces()
        .next()
        .ok_or("binary face missing")?;
    let binary = super::super::super::super::font::font_source_generation_uncached(
        &binary_database,
        binary_face.id,
    );
    assert!(!binary.is_file());
    assert!(binary.reusable());

    let missing_database = Database::new();
    let missing = super::super::super::super::font::font_source_generation_uncached(
        &missing_database,
        ID::dummy(),
    );
    assert!(!missing.is_file());
    assert!(!missing.reusable());
    Ok(())
}

#[test]
fn binary_font_probe_matches_bundled_font_character_map() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(FONT_BYTES.to_vec());
    let database = Arc::new(database);
    let face_id = database
        .faces()
        .next()
        .ok_or("binary font face missing")?
        .id;

    assert_eq!(super::super::has_char(&database, face_id, 'A'), Ok(true));
    assert_eq!(
        super::super::has_char(&database, face_id, '\u{10ffff}'),
        Ok(false)
    );
    Ok(())
}
#[test]
fn stale_excluded_base_face_does_not_fall_back_to_bundled_face() -> Result<(), String> {
    let mut font_database = Database::new();
    font_database.load_font_data(FONT_BYTES.to_vec());
    let database = Arc::new(font_database);
    let face_id = database
        .faces()
        .next()
        .ok_or("bundled font face missing")?
        .id;
    let stale_base = [ID::dummy()];
    let cached = super::super::super::selector::html_selector();

    assert!(database.face(face_id).is_some());
    assert!(database.face(stale_base[0]).is_none());
    assert_eq!(cached('A', &stale_base, &mut Arc::clone(&database)), None);
    Ok(())
}
pub(super) fn corrupt_cached_sfnt_is_removed_after_real_file_probe_body() -> Result<(), String> {
    let (_lock, _reset) = cache_test_guard()?;
    let file = file_database()?;
    let mut saved_generation = None;
    let result = with_validated_scope(|| {
        let generation =
            super::super::super::super::font::font_source_generation(&file.database, file.face_id);
        saved_generation = Some(generation.clone());
        if !super::super::super::storage::insert(
            &file.database,
            file.face_id,
            file.face_index,
            generation,
            CORRUPTED_CMAP_SFNT_BYTES.to_vec(),
            font_mapping(file.face_index).map_err(|_| ())?,
        ) {
            return Err(());
        }
        super::super::has_char(&file.database, file.face_id, 'A')
    });
    let generation = saved_generation.ok_or("file generation was not observed")?;
    assert_eq!(result, Err(()));
    assert_cache_evicted(&file, &generation)
}

fn assert_cache_evicted(
    file: &FileDatabase,
    generation: &FontSourceGeneration,
) -> Result<(), String> {
    assert!(
        super::super::super::storage::lookup(
            &file.database,
            file.face_id,
            file.face_index,
            generation,
        )
        .map_err(|_| "cmap cache lock poisoned")?
        .is_none()
    );
    Ok(())
}
