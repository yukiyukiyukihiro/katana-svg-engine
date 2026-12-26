use super::*;

#[test]
fn shaped_width_preserves_css_letter_spacing_and_empty_runs() -> Result<(), String> {
    let natural = super::super::shaped_text_width("AV", "Noto Sans", 16.0, 400, false, 0.0, None)
        .ok_or("natural run must shape")?;
    let spaced = super::super::shaped_text_width("AV", "Noto Sans", 16.0, 400, false, 2.0, None)
        .ok_or("spaced run must shape")?;
    assert!((spaced - natural - 2.0).abs() < 0.001);
    assert_eq!(
        super::super::shaped_text_width("", "Noto Sans", 16.0, 400, false, 2.0, None),
        Some(0.0)
    );
    assert!(shaped_html_text_dx("אב", "Noto Sans", 16.0, 400, false, Some("\"kern\" 0")).is_none());
    Ok(())
}

#[test]
fn public_svg_font_x_height_uses_bundled_font_oracle_and_rejects_tiny_size() {
    let face = rustybuzz::ttf_parser::Face::parse(BUNDLED_NOTO_SANS, 0)
        .expect("read the bundled Noto Sans font fixture");
    let size = 16.0_f32;
    let expected = f32::from(face.x_height().expect("bundled x-height missing")) * size
        / f32::from(face.units_per_em());
    let actual = SvgRasterizeOps::measure_svg_font_x_height("Noto Sans", size, 400, false)
        .expect("measure SVG font x-height")
        .expect("public SVG x-height unexpectedly absent");
    assert!(
        (actual - expected).abs() < 0.0001,
        "actual={actual} expected={expected}"
    );

    let error = SvgRasterizeOps::measure_svg_font_x_height("Noto Sans", 1.0e-9, 400, false)
        .expect_err("tiny SVG font size must be rejected");
    assert!(error.to_string().contains("SVG font x-height unavailable"));
}

#[test]
fn generic_families_and_feature_settings_cover_css_shaping_inputs() {
    assert!(matches!(
        fontdb_family("serif"),
        usvg::fontdb::Family::Serif
    ));
    assert!(matches!(
        fontdb_family("cursive"),
        usvg::fontdb::Family::Cursive
    ));
    assert!(matches!(
        fontdb_family("fantasy"),
        usvg::fontdb::Family::Fantasy
    ));
    assert!(harfrust_features(None).is_empty());
    assert_eq!(harfrust_features(Some("'liga', 'kern' 0")).len(), 2);
}

#[test]
fn feature_settings_keep_valid_entries_around_invalid_tags() {
    let features = harfrust_features(Some("'liga' 0, 'longer' 1, \"kern\" 1"));
    assert_eq!(features.len(), 2);
    assert_eq!(features[0].tag, harfrust::Tag::from_be_bytes(*b"liga"));
    assert_eq!(features[0].value, 0);
    assert_eq!(features[1].tag, harfrust::Tag::from_be_bytes(*b"kern"));
    assert_eq!(features[1].value, 1);
}

#[test]
fn feature_settings_ignore_invalid_values_and_default_omitted_values() {
    let features = harfrust_features(Some("'kern' invalid, 'liga', 'palt' 2"));
    assert_eq!(features.len(), 2);
    assert_eq!(features[0].tag, harfrust::Tag::from_be_bytes(*b"liga"));
    assert_eq!(features[0].value, 1);
    assert_eq!(features[1].tag, harfrust::Tag::from_be_bytes(*b"palt"));
    assert_eq!(features[1].value, 2);
}

#[test]
fn han_feature_lookup_rejects_a_removed_font_face() -> Result<(), String> {
    let mut database = (*bundled_font_db()).clone();
    let face = matching_font_face(&database, "Noto Sans", 400, false)
        .ok_or("bundled Noto Sans face must be available")?;
    let lookup = |database: &usvg::fontdb::Database| {
        features_for_face(
            database,
            face,
            "漢・字",
            Some("'kern' 0"),
            super::super::TextSpacingTrim::SpaceAll,
        )
    };
    assert!(lookup(&database).is_some());
    database.remove_face(face);
    assert!(lookup(&database).is_none());
    Ok(())
}

#[test]
fn production_feature_bridge_preserves_explicit_settings_and_skips_latin_tables()
-> Result<(), String> {
    let database = html_font_db_for_text("Noto Sans", "plain ASCII");
    let face = matching_font_face(&database, "Noto Sans", 400, false)
        .ok_or("bundled Noto Sans face must be available")?;
    assert!(
        features_for_face(
            &database,
            face,
            "plain ASCII",
            None,
            super::super::TextSpacingTrim::Normal
        )
        .is_some_and(|features| { features.is_empty() })
    );
    let explicit = features_for_face(
        &database,
        face,
        "plain ASCII",
        Some("'kern' 0"),
        super::super::TextSpacingTrim::Normal,
    )
    .ok_or("explicit feature bridge must preserve valid settings")?;
    assert!(explicit.iter().any(|feature| {
        feature.tag == harfrust::Tag::from_be_bytes(*b"kern") && feature.value == 0
    }));
    Ok(())
}
