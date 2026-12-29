use super::*;

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn macos_system_aliases_query_the_system_font_family() {
    for alias in ["system-ui", "-apple-system", "BlinkMacSystemFont"] {
        assert!(matches!(
            super::super::fontdb_family(alias),
            usvg::fontdb::Family::Name("System Font")
        ));
    }
}

#[test]
fn named_font_lookup_is_case_insensitive() -> Result<(), String> {
    let database = bundled_font_db();
    let face_id = super::super::matching_font_face(&database, "noto sans", 700, false)
        .ok_or("bundled family must match case-insensitively")?;
    assert!(
        database.face(face_id).is_some_and(|face| face
            .families
            .iter()
            .any(|(family, _)| family.eq_ignore_ascii_case("noto sans"))),
        "the selected face must belong to Noto Sans"
    );
    Ok(())
}

#[test]
fn family_list_skips_empty_and_unavailable_names() -> Result<(), String> {
    let database = bundled_font_db();
    let names = "'', 'Unavailable Family', 'Noto Sans'";
    assert_eq!(
        super::super::css_font_family_names(names).collect::<Vec<_>>(),
        vec!["Unavailable Family", "Noto Sans"]
    );
    let expected = database
        .faces()
        .find(|face| {
            face.weight == Weight::NORMAL
                && face.style == Style::Normal
                && face
                    .families
                    .iter()
                    .any(|(family, _)| family == "Noto Sans")
        })
        .ok_or("bundled regular Noto Sans face must exist")?;
    assert_eq!(
        matching_font_face(&database, names, 400, false),
        Some(expected.id)
    );
    Ok(())
}
