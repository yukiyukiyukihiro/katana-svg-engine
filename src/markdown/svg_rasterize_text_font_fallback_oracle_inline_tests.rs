use super::*;

#[test]
fn html_cjk_fallback_oracle_uses_generic_scan_without_platform_candidate() -> Result<(), String> {
    let fixture = fallback_fixture()?;
    assert_eq!(
        expected_html_cjk_fallback(
            &fixture.database,
            fixture.base,
            '\u{10ffff}',
            REGULAR_WEIGHT,
            false
        ),
        full_scan_shaping_fallback(
            &fixture.database,
            fixture.base,
            '\u{10ffff}',
            REGULAR_WEIGHT,
            false
        )
    );
    Ok(())
}

fn add_fallback_fixture_face(
    database: &mut Database,
    face: &usvg::fontdb::FaceInfo,
    weight: u16,
    style: Style,
    stretch: Stretch,
    corrupt: bool,
) -> ID {
    let mut candidate = face.clone();
    candidate.weight = Weight(weight);
    candidate.style = style;
    candidate.stretch = stretch;
    if corrupt {
        candidate.source = Source::Binary(Arc::new(vec![0, 1, 2, 3]));
    }
    database.push_face_info(candidate)
}

fn fallback_fixture() -> Result<FallbackFixture, String> {
    let face = bundled_latin_face()?;
    let mut database = Database::new();
    let mut add = |weight, style, stretch, corrupt| {
        add_fallback_fixture_face(&mut database, &face, weight, style, stretch, corrupt)
    };
    let base = add(REGULAR_WEIGHT, Style::Normal, Stretch::Normal, false);
    let _unsupported_regular = add(REGULAR_WEIGHT, Style::Normal, Stretch::Normal, true);
    let regular_first = add(REGULAR_WEIGHT, Style::Normal, Stretch::Normal, false);
    let _regular_tie = add(REGULAR_WEIGHT, Style::Normal, Stretch::Normal, false);
    let _condensed_italic = add(BOLD_WEIGHT, Style::Italic, Stretch::Condensed, false);
    let _unsupported_italic = add(BOLD_WEIGHT, Style::Italic, Stretch::Normal, true);
    let italic_first = add(BOLD_WEIGHT, Style::Italic, Stretch::Normal, false);
    let _italic_tie = add(BOLD_WEIGHT, Style::Italic, Stretch::Normal, false);
    let bold = add(BOLD_WEIGHT, Style::Normal, Stretch::Normal, false);
    Ok(FallbackFixture {
        database,
        base,
        regular_first,
        italic_first,
        bold,
    })
}

fn assert_fallback_expected_ids(fixture: &FallbackFixture) {
    for (weight, italic, expected) in [
        (REGULAR_WEIGHT, false, fixture.regular_first),
        (BOLD_WEIGHT, false, fixture.bold),
        (BOLD_WEIGHT, true, fixture.italic_first),
        (REGULAR_WEIGHT, true, fixture.italic_first),
    ] {
        assert_eq!(
            matching_fallback_face(&fixture.database, fixture.base, 'A', weight, italic),
            Some(expected)
        );
    }
}

fn assert_fallback_matches_old_scan(database: &Database, base: ID) {
    for (weight, italic) in [
        (REGULAR_WEIGHT, false),
        (BOLD_WEIGHT, false),
        (REGULAR_WEIGHT, true),
        (BOLD_WEIGHT, true),
    ] {
        for character in ['A', 'é', '日', '😀', '\u{10ffff}'] {
            assert_eq!(
                matching_fallback_face(database, base, character, weight, italic),
                full_scan_shaping_fallback(database, base, character, weight, italic)
            );
        }
    }
}

#[test]
fn score_pruned_fallback_preserves_full_scan_order_and_unsupported_candidates() -> Result<(), String>
{
    let fixture = fallback_fixture()?;
    assert_fallback_expected_ids(&fixture);
    assert_fallback_matches_old_scan(&fixture.database, fixture.base);
    assert_eq!(
        matching_fallback_face(
            &fixture.database,
            fixture.base,
            '\u{10ffff}',
            REGULAR_WEIGHT,
            false
        ),
        None
    );
    assert_eq!(
        matching_fallback_face(&fixture.database, ID::dummy(), 'A', REGULAR_WEIGHT, false),
        None
    );
    Ok(())
}
