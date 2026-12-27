use super::matching_font_face;
use crate::markdown::svg_rasterize::font::html_font_db_for_text;
use crate::markdown::svg_rasterize::font::platform::INTERFACE_BOLD_WEIGHT;
use resvg::usvg::fontdb::{Database, ID, Source};

#[path = "svg_rasterize_text_font_interface_bold_test_support.rs"]
mod test_support;

fn requested_interface_preflight(
    database: &Database,
    base: ID,
    character: char,
    weight: u16,
) -> Result<bool, (Option<ID>, bool)> {
    let attributes = super::fallback_attributes(weight, false);
    let mut probe = |id, glyph| super::probe_font_has_char(database, id, glyph);
    super::requested_preflight(database, base, character, attributes, &mut probe)
}

fn assert_real_non_interface_fallback(database: &Database, base: ID, character: char) {
    let (selected, _) = select_font_fallback(database, base, character, INTERFACE_BOLD_WEIGHT);
    if let Some(id) = selected {
        assert!(
            !database
                .face(id)
                .is_some_and(super::super::super::font::is_interface_face)
        );
        assert_eq!(
            super::probe_font_has_char(database, id, character),
            Some(true)
        );
    }
}

fn select_font_fallback(
    database: &Database,
    base: ID,
    character: char,
    weight: u16,
) -> (Option<ID>, bool) {
    super::matching_fallback_with_probe(database, base, character, weight, false, |id, glyph| {
        super::probe_font_has_char(database, id, glyph)
    })
}

#[test]
fn normal_weight_interface_fallback_uses_regular_selection() -> Result<(), String> {
    const NORMAL_WEIGHT: u16 = 400;
    let (mut database, base, alias) = test_support::shared_file_alias_fixture()?;
    retain_primary_and_alias(&mut database, base, alias);
    let character = alias_character(&database, alias, true)?;
    assert_eq!(
        requested_interface_preflight(&database, base, character, NORMAL_WEIGHT),
        Ok(false)
    );
    let expected = super::matching_fallback_regular(
        &database,
        base,
        character,
        super::fallback_attributes(NORMAL_WEIGHT, false),
        false,
        |id, glyph| super::probe_font_has_char(&database, id, glyph),
    );
    assert_eq!(
        select_font_fallback(&database, base, character, NORMAL_WEIGHT),
        expected
    );
    Ok(())
}

#[test]
fn interface_fallback_is_excluded_only_when_required() -> Result<(), String> {
    let (mut database, base, alias) = test_support::shared_file_alias_fixture()?;
    assert!(
        database
            .face(alias)
            .is_some_and(super::super::super::font::is_interface_face)
    );
    let character = alias_character(&database, alias, true)?;
    retain_primary_and_alias(&mut database, base, alias);
    let attributes = super::fallback_attributes(INTERFACE_BOLD_WEIGHT, false);
    let selected = |required| {
        super::matching_fallback_regular(
            &database,
            base,
            character,
            attributes,
            required,
            |id, glyph| super::probe_font_has_char(&database, id, glyph),
        )
    };
    assert_eq!(selected(false), (Some(alias), true));
    assert_eq!(selected(true), (None, true));
    Ok(())
}

#[test]
fn duplicate_native_bold_alias_disables_ambiguous_fallback_and_cache() -> Result<(), String> {
    let (mut database, base, alias) = test_support::shared_file_alias_fixture()?;
    retain_primary_and_alias(&mut database, base, alias);
    let character = alias_character(&database, alias, true)?;
    let select = |database: &Database| {
        select_font_fallback(database, base, character, INTERFACE_BOLD_WEIGHT)
    };
    assert_eq!(select(&database), (Some(alias), true));
    let duplicate = database
        .face(alias)
        .ok_or("interface alias missing")?
        .clone();
    assert_ne!(database.push_face_info(duplicate), alias);
    assert!(super::super::super::font::has_native_interface_candidate(
        &database
    ));
    assert_eq!(select(&database), (None, false));
    Ok(())
}

fn retain_primary_and_alias(
    database: &mut resvg::usvg::fontdb::Database,
    base: resvg::usvg::fontdb::ID,
    alias: resvg::usvg::fontdb::ID,
) {
    let others: Vec<_> = database
        .faces()
        .map(|face| face.id)
        .filter(|id| *id != base && *id != alias)
        .collect();
    for id in others {
        database.remove_face(id);
    }
}

fn alias_character(
    database: &resvg::usvg::fontdb::Database,
    alias: resvg::usvg::fontdb::ID,
    supported: bool,
) -> Result<char, String> {
    ['A', 'B', '日', '本', '\u{10ffff}', '\u{10fffe}']
        .into_iter()
        .find(|character| {
            super::probe_font_has_char(database, alias, *character) == Some(supported)
        })
        .ok_or_else(|| format!("real interface face has no character with support={supported}"))
}

fn assert_selected_alias(
    database: &resvg::usvg::fontdb::Database,
    base: resvg::usvg::fontdb::ID,
    alias: resvg::usvg::fontdb::ID,
    selected: Option<resvg::usvg::fontdb::ID>,
) {
    assert_eq!(
        selected,
        Some(alias),
        "base={}; expected_alias={}; selected={}",
        face_diagnostic(database.face(base)),
        face_diagnostic(database.face(alias)),
        face_diagnostic(selected.and_then(|id| database.face(id)))
    );
}

fn face_diagnostic(face: Option<&resvg::usvg::fontdb::FaceInfo>) -> String {
    let Some(face) = face else {
        return "missing".into();
    };
    let path = match &face.source {
        resvg::usvg::fontdb::Source::File(path)
        | resvg::usvg::fontdb::Source::SharedFile(path, _) => path.display().to_string(),
        _ => "other-source".into(),
    };
    format!(
        "PS={} families={:?} index={} weight={} path={}",
        face.post_script_name, face.families, face.index, face.weight.0, path
    )
}

#[path = "svg_rasterize_text_font_interface_bold_alias_tests.rs"]
mod alias_tests;
