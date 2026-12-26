use super::*;

#[test]
fn missing_font_face_is_a_rasterization_error() {
    let database = Arc::new(Database::new());
    let font = FontShape::new(TEST_FONT_SIZE, TEST_FONT_WEIGHT, false);
    let fragments = vec!["A".to_owned()];
    let result = layout_in_database(&database, "A", &fragments, FRAGMENT_FAMILY, font);
    assert!(matches!(
        result,
        Err(SvgRasterizeError::RasterizeFailed(message))
            if message == "SVG font face unavailable"
    ));
}

#[test]
fn invalid_fragments_rtl_and_ligatures_are_rejected() -> Result<(), String> {
    for fragments in [
        vec![],
        vec!["".to_owned()],
        vec!["A\0".to_owned()],
        vec!["A\u{0001}".to_owned()],
        vec!["A".to_owned(), "אב".to_owned()],
        vec!["A\u{200b}".to_owned()],
        vec!["A\u{2066}B\u{2069}".to_owned()],
        vec!["A\u{200d}".to_owned()],
    ] {
        assert!(
            shaped_svg_fragment_layout(
                &fragments,
                "Noto Sans",
                TEST_FONT_SIZE,
                TEST_FONT_WEIGHT,
                false
            )
            .map_err(|e| format!("{e:?}"))?
            .is_none()
        );
    }
    assert!(layout(&["A", "אב"])?.is_none());
    assert!(layout(&["f", "fi"])?.is_none());
    assert!(layout(&["e", "\u{301}"])?.is_none());
    assert!(fragment_advances(&["é".to_owned()], &[]).is_none());
    Ok(())
}

#[test]
fn fragment_advances_reject_incomplete_or_invalid_scalar_widths() {
    let fragments = ["é".to_owned(), "A".to_owned()];
    let invalid: &[&[f32]] = &[&[1.0], &[1.0, 1.0, 1.0], &[-1.0, 1.0], &[1.0, f32::NAN]];
    for widths in invalid {
        assert!(
            fragment_advances(&fragments, widths).is_none(),
            "{widths:?}"
        );
    }
    assert_eq!(
        fragment_advances(&fragments, &[1.0, 1.0]),
        Some(vec![1.0, 1.0])
    );
}

#[test]
fn invalid_font_sizes_are_rejected() -> Result<(), String> {
    for size in [
        0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MIN_POSITIVE,
        f32::MAX,
    ] {
        assert!(
            shaped_svg_fragment_layout(
                &["A".to_owned()],
                "Noto Sans",
                size,
                TEST_FONT_WEIGHT,
                false
            )
            .map_err(|e| format!("{e:?}"))?
            .is_none()
        );
    }
    Ok(())
}

#[test]
fn real_fallback_faces_are_not_grouped() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(FONT.to_vec());
    database.load_font_data(JAPANESE_FONT.to_vec());
    let database = Arc::new(database);
    let font = FontShape::new(TEST_FONT_SIZE, TEST_FONT_WEIGHT, false);
    let base = matching_font_face(&database, "Noto Sans", TEST_FONT_WEIGHT, false)
        .ok_or("Noto face missing")?;
    for parts in [&["A", "日"][..], &["日", "A"][..], &["A", "日", "B"][..]] {
        let fragments: Vec<String> = parts.iter().map(|part| (*part).to_owned()).collect();
        let text = fragments.concat();
        let runs = resolved_font_runs(&database, base, "Noto Sans", &text, TEST_FONT_WEIGHT, false);
        assert_eq!(runs.len(), parts.len(), "fallback runs for {text}");
        assert_eq!(
            runs.iter().map(|(_, run)| run.as_str()).collect::<String>(),
            text
        );
        for pair in runs.windows(2) {
            assert_ne!(pair[0].0, pair[1].0, "adjacent runs share a face: {text}");
        }
        assert!(
            layout_in_database(&database, &text, &fragments, "Noto Sans", font)
                .map_err(|e| format!("{e:?}"))?
                .is_none()
        );
    }
    Ok(())
}

#[test]
fn rounded_fragment_width_cannot_underrun_full_advance() {
    const FULL_ADVANCE_BITS: u32 = 0x4480_03e8;
    const SMALL_FRAGMENT_BITS: u32 = 0x3d9c_4000;
    let full = f32::from_bits(FULL_ADVANCE_BITS);
    let fragments = [1024.0_f32, f32::from_bits(SMALL_FRAGMENT_BITS)];
    assert!(!rounded_advances_cover_full(&fragments, full));
    assert!(rounded_advances_cover_full(&[1.001, 2.001], 3.002));
}

#[test]
fn visible_overhang_and_missing_glyph_are_ineligible() -> Result<(), String> {
    assert!(layout(&["j"])?.is_none());
    assert!(layout(&["\u{10ffff}"])?.is_none());
    Ok(())
}
