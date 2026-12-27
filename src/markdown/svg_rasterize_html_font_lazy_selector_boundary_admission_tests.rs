use super::*;

fn assert_requested_font(event: &serde_json::Value, case: &Case) {
    assert_eq!(event["route"], "known_probe");
    assert_eq!(event["firstFamily"], case.first_family);
    assert_eq!(
        event["families"]
            .as_array()
            .and_then(|v| v.first())
            .and_then(serde_json::Value::as_str),
        case.first_family
            .strip_prefix("Some(")
            .and_then(|value| value.strip_suffix(')'))
    );
    assert_eq!(event["style"], case.style);
    assert_eq!(event["stretch"], case.stretch);
    assert_eq!(event["admitted"], case.reason.is_none());
}

fn assert_actual_file(event: &serde_json::Value, fixture: &FileFixture) -> Result<(), String> {
    let face: &FaceInfo = fixture
        .database
        .face(fixture.id)
        .ok_or("expected File face missing")?;
    let actual = &event["actualFace"];
    assert_eq!(event["weight"], face.weight.0);
    assert_eq!(
        actual["databaseFaceIdLocalOnly"],
        format!("{:?}", fixture.id)
    );
    assert_eq!(actual["sourceKind"], "File");
    assert_eq!(actual["sourcePath"], fixture.path.display().to_string());
    assert_eq!(actual["faceIndex"], face.index);
    assert_eq!(actual["postScriptName"], face.post_script_name);
    Ok(())
}

fn assert_rejections(capture: &raster_observer::Snapshot, case: &Case, selectors: usize) {
    let rejected: Vec<_> = capture
        .events
        .iter()
        .filter(|event| event["stage"] == "admission_rejection")
        .collect();
    if let Some(reason) = case.reason {
        assert_eq!(rejected.len(), selectors);
        assert!(rejected.iter().all(|event| event["reason"] == reason));
    } else {
        assert!(rejected.is_empty());
        assert_named_admission_accepted(capture);
    }
}

fn assert_named_admission_accepted(capture: &raster_observer::Snapshot) {
    let reasons: Vec<_> = capture
        .events
        .iter()
        .filter(|event| event["stage"] == "admission_result")
        .map(|event| &event["reason"])
        .collect();
    assert!(!reasons.is_empty());
    assert!(reasons.iter().all(|reason| *reason == "accepted"));
}

fn assert_case(
    capture: &raster_observer::Snapshot,
    fixture: &FileFixture,
    case: &Case,
) -> Result<(), String> {
    let selectors: Vec<_> = capture
        .events
        .iter()
        .filter(|event| event["stage"] == "selector")
        .collect();
    assert!(!selectors.is_empty());
    for event in &selectors {
        assert_requested_font(event, case);
        assert_actual_file(event, fixture)?;
    }
    assert_rejections(capture, case, selectors.len());
    assert!(
        !capture
            .events
            .iter()
            .any(|event| event["stage"] == "fallback")
    );
    assert!(fixture.proof.current(&fixture.database));
    Ok(())
}

#[test]
fn official_usvg_condensed_oblique_and_generic_selection_rejects_known_admission()
-> Result<(), String> {
    /* WHY: Fontを手作りせず公式parser/default selectorの実要求と実File選択を検証する。 */
    let fixture = FileFixture::new()?;
    let owner = Arc::downgrade(&fixture.database);
    SvgRasterizeOps::with_html_font_render_scope(|| -> Result<(), String> {
        for case in selection_cases(&fixture) {
            let capture = parse_case(&fixture, &case)?;
            assert_case(&capture, &fixture, &case)?;
        }
        Ok(())
    })?;
    assert_eq!(Arc::strong_count(&fixture.database), 1);
    drop(fixture);
    assert!(owner.upgrade().is_none());
    Ok(())
}
