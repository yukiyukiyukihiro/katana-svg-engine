use super::*;

#[test]
fn changed_owned_real_arial_file_invalidates_known_admission() -> Result<(), String> {
    let (database, proof, copied) = copied_arial_database()?;
    assert!(regular_admitted(&database, &proof).is_some());
    let original_len = std::fs::metadata(&copied.path)
        .map_err(|error| error.to_string())?
        .len();
    copied.append_sentinel(FILE_SENTINEL)?;
    assert!(regular_admitted(&database, &proof).is_none());
    copied.restore_len(original_len)?;
    assert!(regular_admitted(&database, &proof).is_none());
    assert!(!proof.current(&database));
    Ok(())
}

#[test]
fn face_metadata_rejects_memory_backed_font() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(include_bytes!("../../assets/fonts/NotoSans-Regular.ttf").to_vec());
    let id = database
        .faces()
        .next()
        .map(|face| face.id)
        .ok_or_else(|| "bundled Noto Sans face missing".to_owned())?;
    let error = face_metadata(&database, id)
        .err()
        .ok_or_else(|| "memory-backed face must not report a file path".to_owned())?;
    assert_eq!(error, "selected face is not File-backed");
    database.remove_face(id);
    assert_eq!(
        face_metadata(&database, id).err().as_deref(),
        Some("selected face disappeared")
    );
    Ok(())
}

#[test]
fn owned_font_mutation_helpers_report_missing_file() -> Result<(), String> {
    let copied = OwnedFontCopy::from_real_arial()?;
    let original_len = std::fs::metadata(&copied.path)
        .map_err(|error| error.to_string())?
        .len();
    std::fs::remove_file(&copied.path).map_err(|error| error.to_string())?;
    assert!(copied.append_sentinel(FILE_SENTINEL).is_err());
    assert!(copied.restore_len(original_len).is_err());
    Ok(())
}
