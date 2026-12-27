use super::*;

#[test]
fn unicode_fullwidth_bracket_categories_select_roles_with_valid_font_metrics() -> Result<(), String>
{
    let (font, metrics) = font_metrics()?;
    let glyph = font
        .charmap()
        .map('A')
        .ok_or("bundled font has no ASCII A glyph")?;
    let advance = metrics
        .advance_width(glyph)
        .ok_or("ASCII A advance unavailable")?;
    let bounds = metrics.bounds(glyph).ok_or("ASCII A bounds unavailable")?;
    let cases = [('（', HanClass::Open), ('）', HanClass::Close)];

    /* WHY: CJK glyphのないfixtureでもUnicode category政策を有効metricsで検査する。 */
    for (character, expected) in cases {
        let category = CodePointMapData::<GeneralCategory>::new().get(character);
        assert!(super::super::is_candidate(character, category));
        assert_eq!(
            classify_bounds(character, category, advance, bounds, false),
            expected
        );
    }
    Ok(())
}

#[test]
fn bundled_font_classifies_available_narrow_brackets_through_real_glyphs() -> Result<(), String> {
    let (font, metrics) = font_metrics()?;

    assert_eq!(classify('(', &font, &metrics, false), HanClass::OpenNarrow);
    assert_eq!(classify(')', &font, &metrics, false), HanClass::CloseNarrow);
    Ok(())
}

#[test]
fn bundled_non_cjk_font_missing_fullwidth_glyph_falls_back_to_other() -> Result<(), String> {
    let (font, metrics) = font_metrics()?;

    assert!(font.charmap().map('（').is_none());
    assert_eq!(classify('（', &font, &metrics, false), HanClass::Other);
    Ok(())
}

#[test]
fn bundled_font_quote_width_controls_open_and_close_roles() -> Result<(), String> {
    let (font, metrics) = font_metrics()?;
    assert_quote_classes(&font, &metrics, HanClass::OpenNarrow, HanClass::CloseNarrow)
}

#[cfg(target_os = "macos")]
#[test]
fn hiragino_sans_gb_classifies_fullwidth_quotes_by_open_and_close_roles() -> Result<(), String> {
    let bytes = std::fs::read("/System/Library/Fonts/Hiragino Sans GB.ttc")
        .map_err(|error| error.to_string())?;
    let font = FontRef::from_index(&bytes, 0).map_err(|error| error.to_string())?;
    let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
    assert_quote_classes(&font, &metrics, HanClass::Open, HanClass::Close)
}

#[cfg(target_os = "linux")]
#[test]
fn noto_sans_cjk_sc_classifies_fullwidth_quotes_by_open_and_close_roles() -> Result<(), String> {
    use crate::markdown::svg_rasterize::font::html_font_db_for_text;
    use resvg::usvg::fontdb::{Family, Query};

    const FAMILY: &str = "Noto Sans CJK SC";
    let database = html_font_db_for_text(FAMILY, "‘“’”");
    let face = database
        .query(&Query {
            families: &[Family::Name(FAMILY)],
            ..Query::default()
        })
        .ok_or("Noto Sans CJK SC from fonts-noto-cjk is missing")?;
    database
        .with_face_data(face, |bytes, index| {
            let font = FontRef::from_index(bytes, index).map_err(|error| error.to_string())?;
            let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
            assert_quote_classes(&font, &metrics, HanClass::Open, HanClass::Close)
        })
        .ok_or("Noto Sans CJK SC face data unavailable")?
}

fn assert_quote_classes(
    font: &FontRef<'_>,
    metrics: &skrifa::metrics::GlyphMetrics<'_>,
    opening: HanClass,
    closing: HanClass,
) -> Result<(), String> {
    let full = quote_is_fullwidth(font, metrics);
    assert_eq!(full, opening == HanClass::Open);
    let cases = [
        ('‘', opening),
        ('’', closing),
        ('“', opening),
        ('”', closing),
    ];

    for (character, expected) in cases {
        let glyph = font
            .charmap()
            .map(character)
            .ok_or("font quote glyph unavailable")?;
        assert!(metrics.advance_width(glyph).is_some());
        assert_eq!(classify(character, font, metrics, full), expected);
    }
    Ok(())
}
