use super::*;

#[test]
fn mac_roman_postscript_names_require_ascii() {
    let record = mac_roman_name(b"Helvetica-Bold");
    assert_eq!(postscript_name(record).as_deref(), Some("Helvetica-Bold"));
    let maximum_length_name = postscript_name(mac_roman_name(&[b'A'; 63]));
    assert_eq!(maximum_length_name.as_ref().map(String::len), Some(63));
    assert!(maximum_length_name.is_some_and(|name| name.bytes().all(|byte| byte == b'A')));
    assert_eq!(postscript_name(mac_roman_name(&[b'A'; 64])), None);
    for invalid in [
        mac_roman_name(b"\xff"),
        ttf_parser::name::Name {
            encoding_id: 1,
            ..record
        },
        mac_roman_name(b"bad name"),
        mac_roman_name(b"bad/name"),
    ] {
        assert_eq!(postscript_name(invalid), None);
    }
}

#[test]
fn bundled_font_postscript_identity_rejects_missing_name_and_truncated_font() -> Result<(), String>
{
    let face = ttf_parser::Face::parse(FONT, 0).map_err(|error| format!("{error:?}"))?;
    let name = face
        .names()
        .into_iter()
        .filter(|record| record.name_id == name_id::POST_SCRIPT_NAME)
        .find_map(postscript_name)
        .ok_or("bundled font has no PostScript name")?;
    assert_eq!(unique_postscript_index(FONT, &name), Some(0));
    let collection = super::super::super::super::tests::duplicate_sfnt_as_two_face_ttc(FONT)?;
    assert_eq!(ttf_parser::fonts_in_collection(&collection), Some(2));
    assert!(ttf_parser::Face::parse(&collection, 1).is_ok());
    assert_eq!(unique_postscript_index(&collection, &name), None);
    assert_eq!(
        unique_postscript_index(FONT, "Definitely-Not-The-Bundled-Font"),
        None
    );
    assert_eq!(
        unique_postscript_index(&FONT[..SFNT_HEADER_BYTES], &name),
        None
    );
    Ok(())
}

#[test]
fn duplicate_coretext_name_tables_do_not_identify_one_face() -> Result<(), String> {
    let font = memory_font()?;
    let borrowed = borrowed_font(&font);
    assert_eq!(unique_name_table_index(FONT, borrowed), Some(0));
    let collection = super::super::super::super::tests::duplicate_sfnt_as_two_face_ttc(FONT)?;
    assert!(ttf_parser::Face::parse(&collection, 0).is_ok());
    assert!(ttf_parser::Face::parse(&collection, 1).is_ok());
    assert_eq!(unique_name_table_index(&collection, borrowed), None);
    Ok(())
}

#[test]
fn binary_and_removed_font_faces_cannot_match_coretext() -> Result<(), String> {
    let font = helvetica_coretext_font();
    let mut database = Database::new();
    database.load_font_data(FONT.to_vec());
    let id = database.faces().next().ok_or("bundled font missing")?.id;
    assert!(matches!(
        database.face(id).map(|face| &face.source),
        Some(Source::Binary(_))
    ));
    assert!(!matches(&database, id, &font));
    database.remove_face(id);
    assert!(database.face(id).is_none());
    assert!(!matches(&database, id, &font));
    Ok(())
}

#[test]
fn current_helvetica_file_face_matches_coretext() -> Result<(), String> {
    let database =
        crate::markdown::svg_rasterize::font::html_font_db_for_text(HELVETICA_FAMILY, "A");
    let id = normal_file_face(&database, HELVETICA_FAMILY)
        .ok_or("normal Helvetica file face missing")?;
    let font = helvetica_coretext_font();
    assert!(matches(&database, id, &font));
    Ok(())
}

#[test]
fn physical_face_index_is_reused_by_the_same_session() -> Result<(), String> {
    let cache = super::super::FaceIndexCache::default();
    let font = helvetica_coretext_font();
    for expected_size in [1, 1] {
        let database = helvetica_file_database()?;
        let id = normal_file_face(&database, HELVETICA_FAMILY).ok_or("Helvetica face missing")?;
        assert!(super::super::matches_with_cache(
            &database,
            id,
            &font,
            Some(&cache)
        ));
        assert_eq!(cache.0.borrow().len(), expected_size);
    }
    assert!(
        super::super::FaceIndexCache::default()
            .0
            .borrow()
            .is_empty()
    );
    Ok(())
}

#[test]
fn matching_file_font_respects_database_memo_registration() -> Result<(), String> {
    use super::super::super::super::super::fallback_memo as memo;
    let database = helvetica_file_database()?;
    let id = normal_file_face(&database, HELVETICA_FAMILY).ok_or("Helvetica face missing")?;
    let font = helvetica_coretext_font();
    memo::with_validated_tree_parse(|| {
        let generation = super::super::super::super::font_source_generation_uncached(&database, id);
        assert!(super::super::super::super::memo_usable());
        assert!(generation.durable_reusable());
        assert!(matches(&database, id, &font));
        assert_eq!(memo::physical_face_lookup(&database, id, &generation), None);
        let mut options = resvg::usvg::Options::default();
        memo::install(&mut options);
        let mut selected = Arc::clone(&database);
        (options.font_resolver.select_fallback)('魚', &[id], &mut selected);
        assert!(Arc::ptr_eq(&database, &selected));
        assert!(matches(&database, id, &font));
        assert_eq!(
            memo::physical_face_lookup(&database, id, &generation),
            Some(true)
        );
        assert!(matches(&database, id, &font));
    });
    Ok(())
}
