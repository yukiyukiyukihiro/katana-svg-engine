use super::*;

#[test]
fn paint_capture_records_actual_identity_draw_arguments() -> Result<(), String> {
    let (span, snapshot) = capture_fixture_draw(false)?;
    assert_identity_capture(&span, &snapshot)
}

#[test]
fn paint_capture_report_serializes_empty_and_actual_draw_snapshots() -> Result<(), String> {
    let (_, captured) = capture_fixture_draw(false)?;
    for (snapshot, status) in [
        (capture::Snapshot::default(), "empty"),
        (captured, "captured"),
    ] {
        let report = snapshot.report_value();
        assert_eq!(report["status"], status);
        assert_eq!(report["rows"], serde_json::json!(snapshot.events));
        assert_eq!(report["capturedDrawCount"], snapshot.events.len());
        assert_eq!(report["hasRows"], !snapshot.events.is_empty());
        assert_eq!(report["dropped"], 0);
        assert_eq!(report["complete"], true);
    }
    Ok(())
}

fn assert_identity_capture(
    span: &PreparedSpan,
    snapshot: &capture::Snapshot,
) -> Result<(), String> {
    assert_eq!(snapshot.dropped, 0);
    assert_eq!(snapshot.events.len(), 1);
    let event = &snapshot.events[0];
    let glyph_ids = event["glyphIds"]
        .as_array()
        .ok_or("captured glyph IDs missing")?;
    let positions = event["positions"]
        .as_array()
        .ok_or("captured positions missing")?;
    assert_eq!(glyph_ids.len(), span.glyph_ids.len());
    assert_eq!(positions.len(), glyph_ids.len());
    assert_eq!(event["origin"], serde_json::json!([0.0, 0.0]));
    source_tests::assert_identity_source(span, event);
    assert_eq!(
        event["localToDeviceColumnMajor"].as_array().map(Vec::len),
        Some(16)
    );
    assert_recorded_font(event)
}

fn assert_recorded_font(event: &serde_json::Value) -> Result<(), String> {
    assert_eq!(event["font"]["size"].as_f64(), Some(14.0));
    assert!(
        event["typefaceFamily"]
            .as_str()
            .is_some_and(|family| !family.is_empty())
    );
    assert!(event["font"]["scaleX"].is_number());
    assert!(event["font"]["skewX"].is_number());
    assert!(event["font"]["hinting"].is_string());
    assert!(event["font"]["edging"].is_string());
    for flag in [
        "subpixel",
        "linearMetrics",
        "baselineSnap",
        "embeddedBitmaps",
        "embolden",
        "forceAutoHinting",
    ] {
        assert!(event["font"][flag].is_boolean());
    }
    Ok(())
}

#[test]
fn paint_capture_records_transformed_draw_local_to_device_matrix() -> Result<(), String> {
    let (span, snapshot) = capture_fixture_draw(true)?;
    assert_eq!(snapshot.dropped, 0);
    assert_eq!(snapshot.events.len(), span.glyph_ids.len());
    assert!(snapshot.events.len() > 1);
    for (index, event) in snapshot.events.into_iter().enumerate() {
        source_tests::assert_transformed_source(index, &event);
        assert_transformed_capture(&event)?;
    }
    Ok(())
}

pub(super) fn assert_transformed_capture(event: &serde_json::Value) -> Result<(), String> {
    assert_eq!(event["glyphIds"].as_array().map(Vec::len), Some(1));
    assert_eq!(event["positions"].as_array().map(Vec::len), Some(1));
    let matrix = event["localToDeviceColumnMajor"]
        .as_array()
        .ok_or("transformed matrix missing")?;
    assert_eq!(matrix.len(), 16);
    assert!(matrix[1] != serde_json::json!(0.0) || matrix[4] != serde_json::json!(0.0));
    Ok(())
}

#[test]
fn paint_capture_scope_restores_nested_state_and_does_not_leak() -> Result<(), String> {
    let typeface = bundled_typeface()?;
    let font = Font::new(typeface, 14.0);
    let outer = PaintCaptureScope::enter();
    record_test_event(&font, 1.0);
    assert_eq!(outer.snapshot().events.len(), 1);
    assert_nested_scope_restoration(&font, &outer);
    drop(outer);
    assert_scope_restarts_empty(&font);
    Ok(())
}

fn assert_nested_scope_restoration(font: &Font, outer: &PaintCaptureScope) {
    std::thread::scope(|threads| {
        threads.spawn(|| assert_eq!(outer.snapshot().report_value()["status"], "empty"));
    });
    let inner = PaintCaptureScope::enter();
    record_test_event(font, 2.0);
    assert_eq!(inner.snapshot().events.len(), 1);
    drop(inner);
    assert_eq!(outer.snapshot().events.len(), 1);
}

fn assert_scope_restarts_empty(font: &Font) {
    const OUTSIDE_SCOPE: f32 = 3.0;
    const NEXT_SCOPE: f32 = 4.0;
    record_test_event(font, OUTSIDE_SCOPE);
    let next = PaintCaptureScope::enter();
    assert!(next.snapshot().events.is_empty());
    record_test_event(font, NEXT_SCOPE);
    assert_eq!(next.snapshot().events.len(), 1);
    assert_eq!(next.snapshot().dropped, 0);
}

#[test]
fn paint_capture_bounds_event_and_glyph_counts() -> Result<(), String> {
    let typeface = bundled_typeface()?;
    let font = Font::new(typeface, 14.0);
    assert_event_limit(&font);
    assert_glyph_limit(&font);
    Ok(())
}

fn assert_event_limit(font: &Font) {
    let scope = PaintCaptureScope::enter();
    for _ in 0..capture::MAX_EVENTS_FOR_TEST {
        record_test_event(font, 0.0);
    }
    assert_eq!(scope.snapshot().events.len(), capture::MAX_EVENTS_FOR_TEST);
    assert_eq!(scope.snapshot().dropped, 0);
    record_test_event(font, 0.0);
    assert_eq!(scope.snapshot().events.len(), capture::MAX_EVENTS_FOR_TEST);
    assert_eq!(scope.snapshot().dropped, 1);
    let report = scope.snapshot().report_value();
    assert_eq!(report["status"], "overflow");
    assert_eq!(report["dropped"], 1);
    assert_eq!(report["complete"], false);
}

fn assert_glyph_limit(font: &Font) {
    let oversized = vec![1_u16; capture::MAX_GLYPHS_PER_EVENT_FOR_TEST + 1];
    let oversized_positions = vec![Point::new(0.0, 0.0); oversized.len()];
    let oversized_scope = PaintCaptureScope::enter();
    capture::record_draw(
        font,
        &oversized,
        &oversized_positions,
        Point::new(0.0, 0.0),
        M44::default(),
    );
    assert!(oversized_scope.snapshot().events.is_empty());
    assert_eq!(oversized_scope.snapshot().dropped, 1);
}
