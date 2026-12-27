use super::*;

#[test]
fn reserved_internal_interface_family_cannot_be_selected_by_author_name() {
    let database = html_font_db_for_text("system-ui", "日本");
    assert!(
        matching_font_face(
            &database,
            "__krr_internal_system_ui_interface_bold_700",
            700,
            false
        )
        .is_none()
    );
}

#[test]
fn interface_family_bold_uses_the_coretext_alias_id() -> Result<(), String> {
    let database = html_font_db_for_text("system-ui", "日本");
    let id = matching_font_face(&database, ".Hiragino Kaku Gothic Interface", 700, false)
        .ok_or("CoreText interface alias was not selected")?;
    let face = database.face(id).ok_or("selected interface face missing")?;
    assert_eq!(face.post_script_name, ".HiraKakuInterface-W6");
    Ok(())
}

#[test]
fn explicit_native_interface_uses_coretext_bold_without_system_ui_primary() -> Result<(), String> {
    let database = html_font_db_for_text(".Hiragino Kaku Gothic Interface", "日本");
    let alias = super::super::super::super::font::bold_alias_id(&database)
        .ok_or("CoreText interface bold alias was not registered")?;
    assert_eq!(
        database
            .face(alias)
            .ok_or("CoreText interface alias face is missing")?
            .post_script_name,
        ".HiraKakuInterface-W6"
    );
    assert_eq!(
        matching_font_face(&database, ".Hiragino Kaku Gothic Interface", 700, false),
        Some(alias)
    );
    Ok(())
}

#[test]
fn system_ui_bold_fallback_keeps_registered_alias_after_shared_file_conversion()
-> Result<(), String> {
    let (database, base, alias) = test_support::shared_file_alias_fixture()?;
    let (selected, cacheable) = select_font_fallback(&database, base, '日', INTERFACE_BOLD_WEIGHT);
    assert_selected_alias(&database, base, alias, selected);
    assert!(cacheable);
    let character = alias_character(&database, alias, true)?;
    assert_eq!(
        requested_interface_preflight(&database, base, character, INTERFACE_BOLD_WEIGHT),
        Err((Some(alias), true))
    );
    Ok(())
}

#[test]
fn missing_alias_glyph_requires_non_interface_fallback() -> Result<(), String> {
    let (database, base, alias) = test_support::shared_file_alias_fixture()?;
    let face = database
        .face(base)
        .ok_or("system-ui primary face missing")?;
    assert!(super::super::super::super::font::is_system_ui_primary(face));
    assert_eq!(
        super::super::super::super::font::bold_alias_id(&database),
        Some(alias)
    );
    let character = alias_character(&database, alias, false)?;
    assert_eq!(
        requested_interface_preflight(&database, base, character, INTERFACE_BOLD_WEIGHT),
        Ok(true)
    );
    assert_real_non_interface_fallback(&database, base, character);
    Ok(())
}

#[test]
fn unreadable_alias_disables_requested_fallback_and_caching() -> Result<(), String> {
    let (mut database, base, alias) = test_support::shared_file_alias_fixture()?;
    let mut face = database
        .face(alias)
        .ok_or("interface alias missing")?
        .clone();
    let Source::SharedFile(path, _) = &face.source else {
        return Err("interface fixture is not shared-file backed".into());
    };
    face.source = Source::File(path.join("unavailable-font"));
    database.remove_face(alias);
    let alias = database.push_face_info(face);
    assert_eq!(
        super::super::super::super::font::bold_alias_id(&database),
        Some(alias)
    );
    assert_eq!(
        super::super::probe_font_has_char(&database, alias, 'A'),
        None
    );
    assert_eq!(
        requested_interface_preflight(&database, base, 'A', INTERFACE_BOLD_WEIGHT),
        Err((None, false))
    );
    assert_eq!(
        select_font_fallback(&database, base, 'A', INTERFACE_BOLD_WEIGHT),
        (None, false)
    );
    Ok(())
}
