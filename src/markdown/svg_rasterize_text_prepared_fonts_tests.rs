use super::*;

#[cfg(unix)]
#[test]
fn selected_database_memo_rejects_same_key_different_arcs() -> Result<(), Box<dyn std::error::Error>>
{
    let fixture = PreparedGenerationFixture::new()?;
    let replacement = load_selected_binding_database(&fixture.path);
    let matching = std::sync::Arc::clone(&fixture.database);
    assert!(!std::sync::Arc::ptr_eq(&matching, &replacement));
    super::super::super::SvgRasterizeOps::with_html_font_render_scope(|| {
        let selected = |database| {
            super::super::HtmlTextMeasurementToken::for_selected_database(
                "Prepared Generation Fixture",
                &fixture.key,
                database,
            )
        };
        let first = selected(&fixture.database).ok_or("real font token missing")?;
        assert_eq!(
            selected(&matching).map(|token| token.key()),
            Some(first.key())
        );
        assert!(selected(&replacement).is_none());
        assert_selected_binding_width_matches_legacy(&replacement)?;
        Ok(())
    })
}

#[cfg(unix)]
#[test]
fn selected_database_memo_rejects_expired_proof_database() -> Result<(), Box<dyn std::error::Error>>
{
    let fixture = PreparedGenerationFixture::new()?;
    super::super::super::SvgRasterizeOps::with_html_font_render_scope(|| {
        let database = load_selected_binding_database(&fixture.path);
        let selected = |database: &std::sync::Arc<resvg::usvg::fontdb::Database>| {
            super::super::HtmlTextMeasurementToken::for_selected_database(
                "Prepared Generation Fixture",
                &fixture.key,
                database,
            )
        };
        let token = selected(&database).ok_or("real font token missing")?;
        drop(database);
        assert!(!token.is_usable());
        assert!(selected(&fixture.database).is_none());
        Ok(())
    })
}

#[cfg(unix)]
fn load_selected_binding_database(
    path: &std::path::Path,
) -> std::sync::Arc<resvg::usvg::fontdb::Database> {
    let mut database = resvg::usvg::fontdb::Database::new();
    assert!(
        !database
            .load_font_source(resvg::usvg::fontdb::Source::File(path.to_path_buf()))
            .is_empty()
    );
    std::sync::Arc::new(database)
}

#[cfg(unix)]
fn assert_selected_binding_width_matches_legacy(
    database: &std::sync::Arc<resvg::usvg::fontdb::Database>,
) -> Result<(), super::super::SvgRasterizeError> {
    let style = super::super::HtmlTextMeasure {
        font_family: "Noto Sans",
        font_size: MEASUREMENT_SIZE,
        font_weight: REGULAR_WEIGHT,
        italic: false,
        letter_spacing: 0.0,
        font_feature_settings: None,
        trim: TextSpacingTrim::Normal,
    };
    let actual = style.measure_with_status_in_database("A", Some(database))?;
    let expected = super::super::measure_html_text_with_cache_status(
        "A",
        "Noto Sans",
        MEASUREMENT_SIZE,
        REGULAR_WEIGHT,
        false,
        0.0,
        None,
    )?;
    assert!(actual.1);
    assert_eq!(actual, expected);
    Ok(())
}

#[cfg(unix)]
#[test]
fn prepared_requests_restart_after_real_file_generation_changes()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = PreparedGenerationFixture::new()?;
    let mut tokens = Vec::new();
    let mut rewrite = Ok::<(), std::io::Error>(());
    super::super::super::SvgRasterizeOps::with_html_font_render_scope(|| {
        rewrite = record_prepared_generation_attempt(&fixture, &mut tokens);
    });
    rewrite?;
    assert_eq!(tokens.len(), 2);
    assert!(tokens[0].is_some());
    assert!(tokens[1].is_none());
    assert!(
        super::super::super::SvgRasterizeOps::with_html_font_render_scope(|| {
            super::super::super::SvgRasterizeOps::prepare_html_text_measurement(
                "A",
                "Noto Sans",
                16.0,
                400,
                false,
                0.0,
                None,
            )
            .token()
            .is_some()
        })
    );
    Ok(())
}
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn macos_system_aliases_are_canonicalized_for_svg_paint() {
    assert_eq!(
        super::super::canonical_svg_font_family("-apple-system, sans-serif"),
        "System Font, sans-serif"
    );
}

#[test]
fn empty_html_text_has_zero_width() {
    let measured = measure_html_text("", "sans-serif", 16.0, 400, false, 0.0, None);

    assert!(matches!(measured, Ok(0.0)));
}
