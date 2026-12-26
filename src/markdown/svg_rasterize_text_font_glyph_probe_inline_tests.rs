use super::*;

fn assert_latin_glyph_predicate(database: &Database, base: ID) {
    assert!(font_has_char(database, base, 'A'));
    assert!(!font_has_char(database, base, '日'));
    assert!(!font_has_char(database, base, '\u{10ffff}'));
    for character in ['A', 'é', '日', '😀', '\u{10ffff}'] {
        assert_eq!(
            font_has_char(database, base, character),
            shaping_face_has_char(database, base, character)
        );
    }
}

fn assert_cjk_fallback_selection(database: &Database, base: ID) -> Result<(), String> {
    for (weight, italic) in [
        (REGULAR_WEIGHT, false),
        (BOLD_WEIGHT, false),
        (BOLD_WEIGHT, true),
    ] {
        let fallback = matching_fallback_face(database, base, '日', weight, italic)
            .ok_or("HTML Japanese fallback face must exist")?;
        assert_ne!(fallback, base);
        assert!(font_has_char(database, fallback, '日'));
        assert_eq!(
            Some(fallback),
            expected_html_cjk_fallback(database, base, '日', weight, italic)
        );
        for character in ['A', '日', '😀', '\u{10ffff}'] {
            assert_eq!(
                font_has_char(database, fallback, character),
                shaping_face_has_char(database, fallback, character)
            );
        }
    }
    Ok(())
}

fn assert_collection_glyph_predicate(database: &Database) {
    for face in database.faces().filter(|face| face.index > 0) {
        let is_collection = database
            .with_face_data(face.id, |data, _| data.starts_with(b"ttcf"))
            .unwrap_or(false);
        if is_collection {
            for character in ['A', '日', '\u{10ffff}'] {
                assert_eq!(
                    font_has_char(database, face.id, character),
                    shaping_face_has_char(database, face.id, character)
                );
            }
            break;
        }
    }
}

#[test]
fn glyph_probe_preserves_latin_cjk_and_styled_fallback_selection() -> Result<(), String> {
    let bundled = bundled_font_db();
    let base = matching_font_face(&bundled, "Noto Sans", REGULAR_WEIGHT, false)
        .ok_or("bundled Latin face must exist")?;
    assert_latin_glyph_predicate(&bundled, base);
    let html = html_font_db_for_text("Noto Sans", "日本😀");
    let base = matching_font_face(&html, "Noto Sans", REGULAR_WEIGHT, false)
        .ok_or("HTML Latin face must exist")?;
    assert_cjk_fallback_selection(&html, base)?;
    assert_collection_glyph_predicate(&html);
    Ok(())
}

#[test]
fn glyph_probe_matches_shaping_for_bundled_ttc_face_data() -> Result<(), String> {
    let bundled = bundled_font_db();
    let face_id = matching_font_face(&bundled, "Noto Sans", REGULAR_WEIGHT, false)
        .ok_or("bundled Latin face must exist")?;
    let sfnt = bundled
        .with_face_data(face_id, |data, _| data.to_vec())
        .ok_or("bundled Latin face bytes must exist")?;
    let ttc = duplicate_sfnt_as_two_face_ttc(&sfnt)?;
    let mut collection_face = bundled
        .face(face_id)
        .cloned()
        .ok_or("bundled face must exist")?;
    collection_face.index = 1;
    collection_face.source = Source::Binary(Arc::new(ttc));
    let mut database = Database::new();
    let collection_id = database.push_face_info(collection_face);

    assert!(font_has_char(&database, collection_id, 'A'));
    assert!(!font_has_char(&database, collection_id, '\u{10ffff}'));
    for character in ['A', '\u{10ffff}'] {
        assert_eq!(
            font_has_char(&database, collection_id, character),
            shaping_face_has_char(&database, collection_id, character)
        );
    }
    assert_collection_glyph_predicate(&database);
    Ok(())
}

#[test]
fn ttc_fixture_rejects_missing_and_truncated_sfnt_directories() {
    assert!(duplicate_sfnt_as_two_face_ttc(&[]).is_err());
    assert!(duplicate_sfnt_as_two_face_ttc(&[0, 1, 0, 0, 0, 1]).is_err());
}

#[test]
fn ttc_fixture_rejects_table_offset_overflow() {
    let mut ttc = vec![0; 44];
    ttc[40..44].copy_from_slice(&u32::MAX.to_be_bytes());

    assert!(relocate_ttc_table_offsets(&mut ttc, 1).is_err());
}

#[test]
fn glyph_probe_rejects_missing_face_corrupt_data_and_invalid_collection_index() -> Result<(), String>
{
    let bundled = bundled_font_db();
    let base = matching_font_face(&bundled, "Noto Sans", REGULAR_WEIGHT, false)
        .ok_or("bundled Latin face must exist")?;
    let face = bundled
        .face(base)
        .cloned()
        .ok_or("bundled face must exist")?;
    let mut database = Database::new();
    assert!(!font_has_char(&database, ID::dummy(), 'A'));

    let mut corrupt = face.clone();
    corrupt.source = Source::Binary(Arc::new(vec![0, 1, 2, 3]));
    let corrupt_id = database.push_face_info(corrupt);
    assert!(!font_has_char(&database, corrupt_id, 'A'));

    let mut invalid_index = face;
    invalid_index.index = u32::MAX;
    let invalid_id = database.push_face_info(invalid_index);
    assert!(!font_has_char(&database, invalid_id, 'A'));
    for identifier in [ID::dummy(), corrupt_id, invalid_id] {
        assert_eq!(
            font_has_char(&database, identifier, 'A'),
            shaping_face_has_char(&database, identifier, 'A')
        );
    }
    assert_collection_glyph_predicate(&database);
    Ok(())
}
