use super::*;

#[test]
fn repeated_mixed_script_selection_matches_per_character_oracle() -> Result<(), String> {
    let text = "A日本A日本";
    let family = "Noto Sans, serif";
    let weight = 400;
    let italic = false;
    let database = html_font_db_for_text(family, text);
    let base = matching_font_face(&database, family, weight, italic)
        .ok_or_else(|| "public Noto Sans face must be available".to_string())?;
    if !matches!(
        database.face(base).map(|face| &face.source),
        Some(Source::Binary(_))
    ) {
        return Err("the bundled Noto Sans test face must use binary source".to_string());
    }
    if family_candidates(&database, family, weight, italic).len() < 2 {
        return Err("public author family candidates must include two faces".to_string());
    }

    let actual = resolved_font_runs(&database, base, family, text, weight, italic);
    let expected = per_character_oracle(&database, base, family, text, weight, italic);

    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn selected_font_memo_cap_preserves_large_mixed_script_concatenation() -> Result<(), String> {
    let (family, text, weight, italic) = large_mixed_script_fixture();
    if text.chars().count() <= MAX_SELECTED_FONT_MEMO_ENTRIES {
        return Err("test input must exceed the selected-font memo cap".to_string());
    }
    let database = html_font_db_for_text(family, &text);
    let base = matching_font_face(&database, family, weight, italic)
        .ok_or_else(|| "public Noto Sans face must be available".to_string())?;
    let (first, second, expected) = with_render_scoped_stamp_batch(|| {
        let first = resolved_font_runs(&database, base, family, &text, weight, italic);
        let second = resolved_font_runs(&database, base, family, &text, weight, italic);
        let expected = per_character_oracle(&database, base, family, &text, weight, italic);
        (first, second, expected)
    });
    assert_eq!(reconstruct_runs(&first), text);
    assert_eq!(first, second);
    assert_eq!(second, expected);
    Ok(())
}

#[test]
fn cached_selection_reconstructs_known_and_new_unicode_chars() -> Result<(), String> {
    let family = "Noto Sans, serif";
    let database = html_font_db_for_text(family, KNOWN_AND_NEW_TEXT);
    let base = matching_font_face(&database, family, TEST_NORMAL_WEIGHT, false)
        .ok_or_else(|| "public Noto Sans face must be available".to_string())?;
    let (primed, actual, expected) = prime_then_resolve_new_text(&database, base, family);
    assert_known_new_result(&database, base, family, primed, actual, expected);
    Ok(())
}
