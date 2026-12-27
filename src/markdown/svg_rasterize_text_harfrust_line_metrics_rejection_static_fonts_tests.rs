use super::*;

#[test]
fn absent_face_returns_no_metrics_for_both_readers() -> TestResult {
    let database = Database::new();
    let missing = ID::default();
    SvgRasterizeOps::with_html_font_render_scope(|| {
        assert_eq!(
            cached_face_line_metrics(&database, missing, METRIC_TEST_SIZE),
            Ok(None)
        );
        assert_eq!(
            diagnosed_cached_face_line_metrics(&database, missing, METRIC_TEST_SIZE),
            Ok(None)
        );
        Ok(())
    })
}

#[test]
fn read_fonts_normalizes_zero_units_per_em_from_a_font_header() -> TestResult {
    let mut bytes = FONT_BYTES.to_vec();
    set_word(&mut bytes, b"head", HEAD_UNITS_PER_EM_OFFSET, 0)?;
    let parsed = font(&bytes)?;
    let head = parsed.tables().head().map_err(|error| error.to_string())?;
    assert_eq!(head.units_per_em(), 0);
    assert_eq!(parsed.metrics().units_per_em, NORMALIZED_UNITS_PER_EM);
    Ok(())
}

#[test]
fn negative_os2_x_height_is_rejected_for_a_parseable_font() -> TestResult {
    let mut bytes = FONT_BYTES.to_vec();
    set_word(
        &mut bytes,
        b"OS/2",
        OS2_X_HEIGHT_OFFSET,
        u16::from_be_bytes(INVALID_X_HEIGHT.to_be_bytes()),
    )?;
    let invalid = font(&bytes)?;
    let os2 = invalid.tables().os2().map_err(|error| error.to_string())?;
    assert_eq!(os2.sx_height(), Some(INVALID_X_HEIGHT));
    let shape = FontShape::new(METRIC_TEST_SIZE, METRIC_TEST_WEIGHT, false);
    for (bytes, usable) in [(FONT_BYTES.to_vec(), true), (bytes, false)] {
        let (database, id) = loaded_font(bytes)?;
        let actual = svg_run_x_height_with_face(&database, id, shape);
        if usable {
            assert!(actual.flatten().is_some_and(|height| height > 0.0));
        } else {
            assert_eq!(actual, None);
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn missing_os2_x_height_uses_the_lowercase_x_outline_metric() -> TestResult {
    let (database, id) = loaded_font(font_with_empty_table(FONT_BYTES, Tag::from_bytes(b"OS/2"))?)?;
    let height = svg_run_x_height_with_face(
        &database,
        id,
        FontShape::new(METRIC_TEST_SIZE, METRIC_TEST_WEIGHT, false),
    )
    .flatten()
    .ok_or("lowercase x outline metric unavailable")?;

    assert!(height.is_finite() && height > 0.0);
    Ok(())
}

#[test]
fn equal_line_endpoints_are_rejected_for_a_parseable_font() -> TestResult {
    let shape = FontShape::new(METRIC_TEST_SIZE, METRIC_TEST_WEIGHT, false);
    let (control, control_id) = loaded_font(FONT_BYTES.to_vec())?;
    assert!(svg_run_endpoints_with_face(&control, control_id, shape).is_some());
    assert!(shape_fragment_run(&control, control_id, "AV", shape)?.is_some());
    let (database, id) = loaded_font(font_with_zero_line_endpoints()?)?;
    assert_eq!(svg_run_endpoints_with_face(&database, id, shape), None);
    assert_eq!(
        shape_fragment_run(&database, id, "AV", shape)
            .err()
            .as_deref(),
        Some("invalid SVG run metrics")
    );
    Ok(())
}

fn font_with_zero_line_endpoints() -> Result<Vec<u8>, String> {
    let mut bytes = FONT_BYTES.to_vec();
    set_word(
        &mut bytes,
        b"OS/2",
        OS2_FS_SELECTION_OFFSET,
        OS2_USE_TYPO_METRICS,
    )?;
    for field in [OS2_TYPO_ASCENDER_OFFSET, OS2_TYPO_DESCENDER_OFFSET] {
        set_word(&mut bytes, b"OS/2", field, 0)?;
    }
    let invalid = font(&bytes)?;
    let line = invalid
        .metrics()
        .h_line()
        .ok_or("fixture metrics missing")?;
    assert_eq!(line.ascender.to_f32(), 0.0);
    assert_eq!(line.descender, line.ascender);
    Ok(bytes)
}

pub(super) fn loaded_font(bytes: Vec<u8>) -> Result<(Database, ID), String> {
    let mut database = Database::new();
    database.load_font_data(bytes);
    let id = database.faces().next().ok_or("font fixture missing")?.id;
    Ok((database, id))
}
