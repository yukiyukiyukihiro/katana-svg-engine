use super::*;

#[test]
fn exact_database_snapshot_tracks_arc_mutation_and_new_identity() -> Result<(), String> {
    let path = temp_font_path();
    let unselected_path = temp_font_path();
    std::fs::write(&path, FONT_BYTES).map_err(|error| error.to_string())?;
    std::fs::write(&unselected_path, FONT_BYTES).map_err(|error| error.to_string())?;
    let (database, face, unselected_face) = file_database_pair(&path, &unselected_path)?;
    let expected =
        initial_snapshot_checks(&database, face, unselected_face, &path, &unselected_path)?;
    assert!(snapshot_matches(&database, &expected));
    let same_arc = Arc::clone(&database);
    assert!(Arc::ptr_eq(&database, &same_arc));
    let unselected_expected = expected
        .iter()
        .find(|(id, _)| *id == unselected_face)
        .ok_or("unselected face snapshot missing")?;
    assert_unselected_mutation(
        &database,
        unselected_face,
        &unselected_expected.1,
        &expected,
        &unselected_path,
    )?;
    assert_selected_deletion(&database, face, &expected, &path)?;
    assert_new_database_identity(&database, face)?;
    std::fs::remove_file(unselected_path).map_err(|error| error.to_string())?;
    Ok(())
}

fn initial_snapshot_checks(
    database: &Arc<Database>,
    face: ID,
    unselected_face: ID,
    path: &Path,
    unselected_path: &Path,
) -> Result<Vec<(ID, FontSourceGeneration)>, String> {
    let expected = snapshot(database);
    assert_reusable(&expected);
    let selected = expected
        .iter()
        .find(|(id, _)| *id == face)
        .ok_or("selected face snapshot missing")?;
    let unselected = expected
        .iter()
        .find(|(id, _)| *id == unselected_face)
        .ok_or("unselected face snapshot missing")?;
    assert_eq!(
        selected.1.durable_reusable(),
        super::super::file_stamp_durable_reusable(path)
    );
    assert_eq!(
        unselected.1.durable_reusable(),
        super::super::file_stamp_durable_reusable(unselected_path)
    );
    Ok(expected)
}

fn assert_unselected_mutation(
    database: &Arc<Database>,
    face: ID,
    expected_generation: &FontSourceGeneration,
    expected: &[(ID, FontSourceGeneration)],
    path: &Path,
) -> Result<(), String> {
    std::fs::write(path, &FONT_BYTES[..FONT_BYTES.len() - 1]).map_err(|error| error.to_string())?;
    assert_ne!(
        &font_source_generation_uncached(database, face),
        expected_generation
    );
    assert!(!snapshot_matches(database, expected));
    Ok(())
}

fn assert_selected_deletion(
    database: &Arc<Database>,
    face: ID,
    expected: &[(ID, FontSourceGeneration)],
    path: &Path,
) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|error| error.to_string())?;
    let deleted = font_source_generation_uncached(database, face);
    assert!(!deleted.reusable());
    assert!(!snapshot_matches(database, expected));
    Ok(())
}

fn assert_new_database_identity(database: &Arc<Database>, face: ID) -> Result<(), String> {
    let replacement = temp_font_path();
    std::fs::write(&replacement, FONT_BYTES).map_err(|error| error.to_string())?;
    let result = (|| {
        let (new_database, new_face) = file_database(&replacement)?;
        assert!(!Arc::ptr_eq(database, &new_database));
        assert_ne!(
            font_source_generation_uncached(database, face),
            font_source_generation_uncached(&new_database, new_face)
        );
        Ok(())
    })();
    std::fs::remove_file(replacement).map_err(|error| error.to_string())?;
    result
}
