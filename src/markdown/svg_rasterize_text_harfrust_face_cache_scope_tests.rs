use super::*;

#[test]
fn binary_face_reuse_preserves_shaping_across_font_inputs() -> Result<(), String> {
    let (database, face) = binary_database()?;
    let scope = FontFaceCacheScope::enter();
    let first = font_for_face(&database, face).ok_or("binary face missing from cache")?;
    assert_cached_widths(&database, face, &first)?;
    assert_variation_metrics(&first)?;
    drop(scope);
    Ok(())
}

fn assert_cached_widths(
    database: &Database,
    face: resvg::usvg::fontdb::ID,
    first: &harfrust::font::Font,
) -> Result<(), String> {
    for (size, text) in SAMPLE_SIZES.into_iter().zip(["AV", "漢字", "office"]) {
        let cached = font_for_face(database, face).ok_or("cached binary face missing")?;
        let expected = shape_width(first, size, text)?;
        let actual = shape_width(&cached, size, text)?;
        assert!(
            (expected - actual).abs() < 0.001,
            "width changed for {text}"
        );
    }
    Ok(())
}

#[test]
fn font_lookup_outside_scope_does_not_retain_real_face() -> Result<(), String> {
    let (database, face) = binary_database()?;
    let scope = FontFaceCacheScope::enter();
    assert!(font_for_face(&database, face).is_some());
    drop(scope);
    assert!(font_for_face(&database, face).is_some());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| {
        let cache = cache.borrow();
        cache.depth == 0 && cache.entry.is_none()
    }));
    Ok(())
}

#[test]
fn shared_file_face_is_not_retained_by_render_cache() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(FONT_BYTES.to_vec());
    let mut info = database.faces().next().ok_or("font face missing")?.clone();
    info.source = Source::SharedFile(
        "shared-cache-test.ttf".into(),
        Arc::new(FONT_BYTES.to_vec()),
    );
    let mut database = Database::new();
    database.push_face_info(info);
    let face = database.faces().next().ok_or("shared face missing")?.id;
    let _scope = FontFaceCacheScope::enter();
    assert!(font_for_face(&database, face).is_some());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_none()));
    assert!(font_for_face(&database, face).is_some());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_none()));
    Ok(())
}

#[test]
fn oversize_binary_source_is_not_retained() -> Result<(), String> {
    let mut bytes = Vec::with_capacity(MAX_SOURCE_BYTES + FONT_BYTES.len());
    bytes.extend_from_slice(FONT_BYTES);
    bytes.resize(MAX_SOURCE_BYTES + 1, 0);
    let mut database = Database::new();
    database.load_font_data(bytes);
    let face = database
        .faces()
        .next()
        .ok_or("oversize binary face missing")?
        .id;
    let _scope = FontFaceCacheScope::enter();
    assert!(font_for_face(&database, face).is_some());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_none()));
    Ok(())
}

#[test]
fn malformed_oversize_binary_source_clears_warm_entry_and_allows_reload() -> Result<(), String> {
    let (mut database, id) = binary_database()?;
    let mut invalid = database.face(id).ok_or("control face missing")?.clone();
    invalid.source = Source::Binary(Arc::new(vec![0_u8; MAX_SOURCE_BYTES + 1]));
    let invalid = database.push_face_info(invalid);
    let _scope = FontFaceCacheScope::enter();

    assert!(font_for_face(&database, id).is_some());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_some()));
    assert!(font_for_face(&database, invalid).is_none());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| {
        let cache = cache.borrow();
        cache.entry.is_none() && cache.spare.is_none()
    }));
    assert!(font_for_face(&database, id).is_some());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_some()));
    Ok(())
}

#[test]
fn nested_scopes_share_the_active_face_entry_and_cleanup() -> Result<(), String> {
    let (database, face) = binary_database()?;
    let outer = FontFaceCacheScope::enter();
    let outer_font = font_for_face(&database, face).ok_or("outer face missing")?;
    let outer_key = super::super::ACTIVE_SCOPE
        .with(|cache| cache.borrow().entry.as_ref().map(|entry| entry.key.clone()));
    let inner = FontFaceCacheScope::enter();
    let inner_font = font_for_face(&database, face).ok_or("inner face missing")?;
    let inner_key = super::super::ACTIVE_SCOPE
        .with(|cache| cache.borrow().entry.as_ref().map(|entry| entry.key.clone()));
    assert_eq!(outer_key, inner_key);
    assert!(
        (shape_width(&outer_font, 16.0, "AV")? - shape_width(&inner_font, 16.0, "AV")?).abs()
            < 0.001
    );
    drop(inner);
    drop(outer);
    assert!(super::super::ACTIVE_SCOPE.with(|cache| {
        let cache = cache.borrow();
        cache.depth == 0 && cache.entry.is_none()
    }));
    Ok(())
}

#[test]
fn missing_face_clears_previous_real_entry() -> Result<(), String> {
    let (database, face) = binary_database()?;
    let mut other = Database::new();
    let scope = FontFaceCacheScope::enter();
    assert!(font_for_face(&database, face).is_some());
    assert!(font_for_face(&other, face).is_none());
    assert!(super::super::ACTIVE_SCOPE.with(|cache| cache.borrow().entry.is_none()));
    other.load_font_data(FONT_BYTES.to_vec());
    let replacement = other.faces().next().ok_or("replacement face missing")?.id;
    assert!(font_for_face(&other, replacement).is_some());
    drop(scope);
    Ok(())
}
