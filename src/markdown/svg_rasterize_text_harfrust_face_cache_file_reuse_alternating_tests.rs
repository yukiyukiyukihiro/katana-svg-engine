use super::*;

#[test]
fn alternating_real_file_faces_share_library_metrics_and_keep_bounded_sources()
-> Result<(), Box<dyn std::error::Error>> {
    let paths = [
        super::super::temp_font_path("two-face-a"),
        super::super::temp_font_path("two-face-b"),
    ];
    let result = check_alternating_real_files(&paths);
    for path in paths {
        if path.exists() {
            std::fs::remove_file(path)?;
        }
    }
    result
}
fn check_alternating_real_files(
    paths: &[std::path::PathBuf; 2],
) -> Result<(), Box<dyn std::error::Error>> {
    for path in paths {
        std::fs::write(path, super::super::FONT_BYTES)?;
    }
    let (first_db, first_id) = super::super::file_database(&paths[0])?;
    let (second_db, second_id) = super::super::file_database(&paths[1])?;
    check_cached_file_pair(&first_db, first_id, &second_db, second_id)?;
    check_repopulated_file_pair(&first_db, first_id, &second_db, second_id)?;
    check_malformed_file_fallback(&first_db, first_id)
}
fn check_cached_file_pair(
    first_db: &Database,
    first_id: resvg::usvg::fontdb::ID,
    second_db: &Database,
    second_id: resvg::usvg::fontdb::ID,
) -> Result<(), Box<dyn std::error::Error>> {
    let scope = FontFaceCacheScope::enter();
    let first = font_for_face(first_db, first_id).ok_or("first real face missing")?;
    shape_and_commit(first_db, first_id, &first, "first").map_err(std::io::Error::other)?;
    let second = font_for_face(second_db, second_id).ok_or("second real face missing")?;
    shape_and_commit(second_db, second_id, &second, "second").map_err(std::io::Error::other)?;
    if font_source_generation(first_db, first_id).durable_reusable()
        && font_source_generation(second_db, second_id).durable_reusable()
    {
        assert_reused_file_handle(first_db, first_id, &first)?;
        assert_reused_file_handle(second_db, second_id, &second)?;
        assert_two_file_cache_budget(Some(super::super::FONT_BYTES.len() * 2));
    }
    drop(scope);
    assert_all_handles_cleared();
    Ok(())
}
fn assert_reused_file_handle(
    database: &Database,
    id: resvg::usvg::fontdb::ID,
    held: &super::super::super::FontHandle,
) -> Result<(), Box<dyn std::error::Error>> {
    let repeated = font_for_face(database, id).ok_or("repeated real face missing")?;
    assert!(std::ptr::eq(held.metrics(), repeated.metrics()));
    assert_eq!(held.metrics(), repeated.metrics());
    assert_eq!(
        super::super::shape_width(held, 18.25, "AVoffice")?,
        super::super::shape_width(&repeated, 18.25, "AVoffice")?
    );
    assert!(super::super::super::commit_file_font(
        database, id, &repeated
    ));
    Ok(())
}
pub(super) fn assert_two_file_cache_budget(expected_retained_bytes: Option<usize>) {
    super::super::super::ACTIVE_SCOPE.with(|cache| {
        let cache = cache.borrow();
        assert!(cache.entry.is_some() && cache.spare.is_some());
        let retained = cache
            .entry
            .iter()
            .chain(cache.spare.iter())
            .map(|entry| entry.font.retained_source_bytes)
            .sum::<usize>();
        if let Some(expected) = expected_retained_bytes {
            assert_eq!(retained, expected);
        }
        assert!(retained <= super::super::MAX_SOURCE_BYTES);
    });
}
fn check_repopulated_file_pair(
    first_db: &Database,
    first_id: resvg::usvg::fontdb::ID,
    second_db: &Database,
    second_id: resvg::usvg::fontdb::ID,
) -> Result<(), Box<dyn std::error::Error>> {
    let scope = FontFaceCacheScope::enter();
    for (database, id) in [(&first_db, first_id), (&second_db, second_id)] {
        let font = font_for_face(database, id).ok_or("repopulated real face missing")?;
        shape_and_commit(database, id, &font, "repopulated").map_err(std::io::Error::other)?;
    }
    drop(scope);
    assert_all_handles_cleared();
    Ok(())
}
fn check_malformed_file_fallback(
    first_db: &Database,
    first_id: resvg::usvg::fontdb::ID,
) -> Result<(), Box<dyn std::error::Error>> {
    let scope = FontFaceCacheScope::enter();
    /* WHY: malformed binaryへの切替は、2つの正常library handleも残さない。 */
    let mut info = first_db
        .face(first_id)
        .ok_or("first face info missing")?
        .clone();
    let mut malformed = super::super::FONT_BYTES.to_vec();
    malformed[0] = !malformed[0];
    info.source = Source::Binary(std::sync::Arc::new(malformed));
    let mut malformed_db = Database::new();
    malformed_db.push_face_info(info);
    let malformed_id = malformed_db
        .faces()
        .next()
        .ok_or("malformed face info missing")?
        .id;
    assert!(font_for_face(&malformed_db, malformed_id).is_none());
    assert_all_handles_cleared();
    drop(scope);
    assert_all_handles_cleared();
    Ok(())
}
