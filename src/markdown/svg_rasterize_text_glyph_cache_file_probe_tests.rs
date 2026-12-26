use super::*;

#[test]
fn changed_file_source_rechecks_glyphs_for_a_new_style() -> Result<(), Box<dyn std::error::Error>> {
    use super::super::super::super::super::fallback::html_font_runs;
    let (database, file_id, fallback_id, path, _guard, replacement) = file_fixture("refresh")?;

    assert_eq!(
        html_font_runs(&database, file_id, "A", 400, false),
        [(file_id, "A".into())]
    );

    write_file_with_new_modified_time(&path, &replacement)?;
    assert_eq!(
        html_font_runs(&database, file_id, "A", 700, true),
        [(fallback_id, "A".into())]
    );
    assert_eq!(cached_font_has_char(&database, file_id, 'A'), Some(false));
    Ok(())
}

#[test]
fn missing_file_expires_glyphs_and_valid_replacement_recovers()
-> Result<(), Box<dyn std::error::Error>> {
    let (database, id, path, _guard, replacement) = file_recovery_fixture()?;

    assert_eq!(cached_font_has_char(&database, id, 'A'), Some(true));
    std::fs::remove_file(&path)?;
    assert_eq!(cached_font_has_char(&database, id, 'A'), None);
    std::fs::write(&path, replacement)?;
    assert_eq!(cached_font_has_char(&database, id, 'A'), Some(false));
    Ok(())
}

#[test]
fn unavailable_file_restored_after_stamp_is_rechecked_without_caching()
-> Result<(), Box<dyn std::error::Error>> {
    let (database, id, path, guard, replacement) = file_recovery_fixture()?;
    let restore = std::fs::read(&path)?;
    std::fs::remove_file(&path)?;
    let restore_path = path.clone();
    let restored = std::rc::Rc::new(std::cell::RefCell::new(None));
    let restore_result = restored.clone();
    super::super::super::set_after_file_stamp_for_test(move || {
        *restore_result.borrow_mut() = Some(std::fs::write(&restore_path, &restore));
    });
    assert_eq!(cached_font_has_char(&database, id, 'A'), Some(true));
    restored
        .borrow_mut()
        .take()
        .ok_or("restore hook did not run")??;
    super::super::super::GLYPH_CACHE.with(|entries| {
        assert!(
            !entries
                .borrow()
                .iter()
                .any(|entry| super::super::super::same_database(entry, &database))
        );
    });
    std::fs::write(&path, replacement)?;
    assert_eq!(cached_font_has_char(&database, id, 'A'), Some(false));
    drop(guard);
    Ok(())
}

#[test]
fn file_stamp_capacity_evicts_the_matching_glyphs() -> Result<(), Box<dyn std::error::Error>> {
    let (entries, _database) = full_stamp_cache()?;
    assert_eq!(entries[0].file_stamps.len(), MAX_FILE_STAMPS);
    assert_eq!(entries[0].glyphs.len(), MAX_FILE_STAMPS);
    assert!(
        entries[0]
            .glyphs
            .keys()
            .all(|(id, _)| entries[0].file_stamps.contains_key(id))
    );
    Ok(())
}

#[test]
fn missing_file_stamp_removes_only_that_face_cache() -> Result<(), Box<dyn std::error::Error>> {
    let (database, file_id, binary_id, _path, _guard, _) = file_fixture("missing-stamp")?;
    let (is_file, stamp, _) = file_source_stamp(&database, file_id);
    assert!(is_file);
    let stamp = stamp.ok_or("file stamp missing")?;
    let mut entries = Vec::new();
    insert(&mut entries, &database, (file_id, 'A'), true, Some(stamp));
    insert(&mut entries, &database, (binary_id, 'A'), true, None);

    assert_eq!(
        lookup(&mut entries, &database, (file_id, 'A'), true, None),
        None
    );
    assert!(entries[0].glyphs.keys().all(|(id, _)| *id != file_id));
    assert!(!entries[0].file_stamps.contains_key(&file_id));
    assert_eq!(
        lookup(&mut entries, &database, (binary_id, 'A'), false, None),
        Some(true)
    );
    Ok(())
}
