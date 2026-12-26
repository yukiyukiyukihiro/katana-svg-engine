use super::*;

#[test]
fn public_measurement_api_accepts_real_bundled_font_inputs() -> Result<(), String> {
    assert_fragment_layout()?;
    assert_prepared_width()?;
    let cached = super::super::super::SvgRasterizeOps::measure_html_text_with_cache_status(
        "A",
        "Noto Sans",
        MEASUREMENT_SIZE,
        REGULAR_WEIGHT,
        false,
        0.0,
        None,
    )
    .map_err(|error| error.to_string())?;
    assert!(cached.0 > 0.0);
    let _ = super::super::super::SvgRasterizeOps::html_text_measurement_token("A", "Noto Sans");
    super::super::super::SvgRasterizeOps::with_html_font_face_cache_scope(|| {
        super::super::super::SvgRasterizeOps::with_html_font_render_scope(|| ())
    });
    Ok(())
}

fn assert_fragment_layout() -> Result<(), String> {
    let fragments = vec!["A".to_string(), "V".to_string()];
    let layout = super::super::super::SvgRasterizeOps::measure_svg_fragment_layout(
        &fragments,
        "Noto Sans",
        MEASUREMENT_SIZE,
        REGULAR_WEIGHT,
        false,
    )
    .map_err(|error| error.to_string())?
    .ok_or("the bundled font should measure both Latin fragments")?;
    assert_eq!(layout.advances.len(), fragments.len());
    assert!(layout.metrics.advance > 0.0);
    Ok(())
}

fn assert_prepared_width() -> Result<(), String> {
    let prepared = super::super::super::SvgRasterizeOps::prepare_html_text_measurement_with_trim(
        "AV",
        "Noto Sans",
        MEASUREMENT_SIZE,
        (REGULAR_WEIGHT, false),
        0.0,
        None,
        TextSpacingTrim::Normal,
    );
    let measured = super::super::super::SvgRasterizeOps::measure_html_text(
        "AV",
        "Noto Sans",
        MEASUREMENT_SIZE,
        REGULAR_WEIGHT,
        false,
        0.0,
        None,
    )
    .map_err(|error| error.to_string())?;
    assert!(measured > 0.0);
    assert_eq!(
        prepared
            .measure_with_cache_status()
            .map_err(|error| error.to_string())?
            .0,
        measured
    );
    Ok(())
}

#[test]
fn fallback_measurement_supports_bold_italic_text() {
    let measured = fallback_text_width("Bold", "sans-serif", MEASUREMENT_SIZE, 700, true, 0.0);

    assert!(matches!(measured, Ok(width) if width > 0.0));
}
