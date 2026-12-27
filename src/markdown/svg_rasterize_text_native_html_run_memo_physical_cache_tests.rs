use super::*;

#[test]
fn native_face_cache_rejects_new_entries_at_the_physical_face_limit() -> Result<(), Box<dyn Error>>
{
    let directory = tempfile::tempdir()?;
    let fixture = roboto_flex(&directory)?;
    let face = fixture_face(&fixture)?;
    let mut memo = Memo {
        faces: vec![face.clone(); MAX_PHYSICAL_FONTS],
        ..Memo::default()
    };
    let selection = system_selection()?;
    let metadata = actual_font_metadata_for(&selection.font).ok_or("physical metadata missing")?;
    assert!(
        memo.load_face(&selection.font, &metadata, face.stamp)
            .is_none()
    );
    Ok(())
}

#[test]
fn physical_font_database_reuses_only_session_cache_between_frames() -> Result<(), Box<dyn Error>> {
    let cache = HtmlFontFrameCache::default();
    let first = frame_face(&cache, true)?;
    let second = frame_face(&cache, false)?;
    let fresh = frame_face(&HtmlFontFrameCache::default(), false)?;
    assert!(first.glyphs_were_empty && second.glyphs_were_empty);
    assert!(Arc::ptr_eq(&first.database, &second.database));
    assert_eq!(first.face_id, second.face_id);
    assert!(!Arc::ptr_eq(&first.database, &fresh.database));
    Ok(())
}

#[test]
fn physical_font_cache_rejects_changed_file_stamp_and_name_table() -> Result<(), Box<dyn Error>> {
    let (memo, _) = stored_face()?;
    let selection = system_selection()?;
    let metadata = actual_font_metadata_for(&selection.font).ok_or("physical metadata missing")?;
    let stamp = observe_path_stamp(&metadata.canonical_path).map_err(|()| "font stamp missing")?;
    let name_table = name_table_digest(&selection.font).ok_or("name table missing")?;
    let directory = tempfile::tempdir()?;
    let other = roboto_flex(&directory)?;
    let changed = observe_path_stamp(&other.path).map_err(|()| "changed stamp missing")?;
    let mut different_name_table = name_table;
    different_name_table[0] ^= 1;
    assert!(memo.files.find(&metadata, &changed, name_table).is_none());
    assert!(
        memo.files
            .find(&metadata, &stamp, different_name_table)
            .is_none()
    );
    Ok(())
}

#[test]
fn physical_font_cache_replaces_old_identities_and_evicts_at_its_limit()
-> Result<(), Box<dyn Error>> {
    let (memo, original) = stored_face()?;
    for index in 0..MAX_PHYSICAL_FONTS {
        memo.files.store(FileFace {
            name: format!("face {index}"),
            ..original.clone()
        });
    }
    let faces = memo.files.0.borrow();
    assert_eq!(faces.len(), MAX_PHYSICAL_FONTS);
    assert!(faces.iter().all(|face| face.name != original.name));
    drop(faces);
    memo.files.store(FileFace {
        name: "face 0".into(),
        ..original
    });
    let replacements = memo.files.0.borrow();
    assert_eq!(
        replacements
            .iter()
            .filter(|face| face.name == "face 0")
            .count(),
        1
    );
    Ok(())
}
