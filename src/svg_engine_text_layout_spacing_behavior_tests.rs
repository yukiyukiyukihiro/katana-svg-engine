use super::{near, pair, parse, positioned_glyphs, text, usvg};

#[test]
fn negative_spacing_removes_only_the_first_glyph() -> Result<(), String> {
    let natural = parse("style='font-kerning:none'", "Hi")?;
    let (first, second) = pair(&natural)?;
    assert_eq!((first.text.as_str(), second.text.as_str()), ("H", "i"));
    assert_ne!(first.id, second.id);
    let advance = second.transform().tx - first.transform().tx;
    assert!(advance > 0.0 && advance < 100.0);
    let spaced = parse("style='font-kerning:none' letter-spacing='-100'", "Hi")?;
    let glyphs = &text(&spaced)?
        .layouted()
        .first()
        .ok_or("span missing")?
        .positioned_glyphs;
    let [remaining] = glyphs.as_slice() else {
        return Err("expected one surviving glyph".to_owned());
    };
    assert_eq!(remaining.text, "i");
    assert_eq!(remaining.id, second.id);
    near(remaining.transform().tx, first.transform().tx);
    Ok(())
}

#[rstest::rstest]
#[case::regular_space("H H", 6, &[("H", 0.0), (" ", 0.0), ("H", 6.0)])]
#[case::negative_space("H H", -4, &[("H", 0.0), (" ", 0.0), ("H", -4.0)])]
#[case::multiple_spaces(
    "H H H",
    3,
    &[("H", 0.0), (" ", 0.0), ("H", 3.0), (" ", 3.0), ("H", 6.0)],
)]
#[case::no_space("HH", 9, &[("H", 0.0), ("H", 0.0)])]
#[case::nonbreaking_space(
    "H\u{00a0}H",
    4,
    &[("H", 0.0), ("\u{00a0}", 0.0), ("H", 4.0)],
)]
fn word_spacing_changes_only_advance_after_separators(
    #[case] content: &str,
    #[case] spacing: i32,
    #[case] expected: &[(&str, f32)],
) -> Result<(), String> {
    let common = "style='font-kerning:none' xml:space='preserve'";
    let natural = parse(common, content)?;
    let spaced = parse(&format!("word-spacing='{spacing}' {common}"), content)?;
    let natural_glyphs = positioned_glyphs(&natural)?;
    let spaced_glyphs = positioned_glyphs(&spaced)?;
    assert_eq!(natural_glyphs.len(), expected.len());
    assert_eq!(spaced_glyphs.len(), expected.len());
    for (index, &(glyph, displacement)) in expected.iter().enumerate() {
        let before = &natural_glyphs[index];
        let after = &spaced_glyphs[index];
        assert_eq!(before.text, glyph);
        assert_eq!(after.text, glyph);
        assert_eq!(before.id, after.id);
        near(before.transform().sx, after.transform().sx);
        near(after.transform().tx - before.transform().tx, displacement);
    }
    Ok(())
}

#[rstest::rstest]
#[case::shorter(1)]
#[case::longer(80)]
fn single_glyph_spacing_length_does_not_move_or_scale_glyph(
    #[case] length: u32,
) -> Result<(), String> {
    let natural = parse("style='font-kerning:none'", "H")?;
    let adjusted = parse(
        &format!("style='font-kerning:none' textLength='{length}' lengthAdjust='spacing'"),
        "H",
    )?;
    let span = text(&adjusted)?
        .chunks()
        .first()
        .and_then(|chunk| chunk.spans().first())
        .ok_or("adjusted text span missing")?;
    assert_eq!(span.text_length(), Some(length as f32));
    assert_eq!(span.length_adjust(), usvg::LengthAdjust::Spacing);
    let [before] = positioned_glyphs(&natural)? else {
        return Err("expected one natural glyph".to_owned());
    };
    let [after] = positioned_glyphs(&adjusted)? else {
        return Err("expected one adjusted glyph".to_owned());
    };
    assert_eq!(before.id, after.id);
    near(before.transform().sx, after.transform().sx);
    near(before.transform().sy, after.transform().sy);
    near(before.transform().tx, after.transform().tx);
    near(before.transform().ty, after.transform().ty);
    Ok(())
}

#[test]
fn letter_spacing_is_ignored_for_devanagari_clusters() -> Result<(), String> {
    let natural = parse("style='font-kerning:none'", "\u{0915}\u{0915}")?;
    let tracked = parse(
        "letter-spacing='8' style='font-kerning:none'",
        "\u{0915}\u{0915}",
    )?;
    let natural_glyphs = positioned_glyphs(&natural)?;
    let tracked_glyphs = positioned_glyphs(&tracked)?;
    assert_eq!(natural_glyphs.len(), 2);
    assert_eq!(tracked_glyphs.len(), 2);
    for (before, after) in natural_glyphs.iter().zip(tracked_glyphs) {
        assert_eq!(before.id, after.id);
        near(before.transform().tx, after.transform().tx);
        near(before.transform().sx, after.transform().sx);
    }
    Ok(())
}
