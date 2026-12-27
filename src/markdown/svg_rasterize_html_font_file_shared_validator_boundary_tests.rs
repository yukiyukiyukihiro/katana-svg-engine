use super::*;
type ArmValidator = fn(&Arm) -> Result<(), String>;

#[path = "svg_rasterize_html_font_file_shared_validator_file_source_tests.rs"]
mod file_source;
use file_source::{reject_actual_file_update, reject_live_owner_then_accept_drop};

#[path = "svg_rasterize_html_font_file_shared_validator_additional_boundary_tests.rs"]
mod additional_boundaries;

fn cloned_arm(actual: &Arm) -> Arm {
    Arm {
        route: actual.route,
        pixels: actual.pixels.clone(),
        pixel_sha256: actual.pixel_sha256.clone(),
        events: actual.events.clone(),
        observer_dropped: actual.observer_dropped,
        session_ns: actual.session_ns,
        close_ns: actual.close_ns,
        drop_ns: actual.drop_ns,
        capture: actual.capture.clone(),
    }
}

fn reject_arm_field(
    actual: &Arm,
    edit: impl FnOnce(&mut Arm),
    validator: ArmValidator,
    message: &str,
) -> Result<(), String> {
    let mut changed = cloned_arm(actual);
    edit(&mut changed);
    assert_eq!(validator(&changed), Err(message.to_owned()));
    validate_audit(actual)
}

fn reject_capture_field(
    actual: &Arm,
    edit: impl FnOnce(&mut Capture),
    message: &str,
) -> Result<(), String> {
    let mut changed = actual.capture.clone();
    edit(&mut changed);
    assert_eq!(
        validate_capture(Mode::Audit, &changed),
        Err(message.to_owned())
    );
    validate_capture(Mode::Audit, &actual.capture)
}

fn reject_capture_provenance(actual: &Arm) -> Result<(), String> {
    reject_arm_field(
        actual,
        |arm| arm.observer_dropped = 1,
        validate_audit,
        "audit mode clock/drop contract failed",
    )?;
    reject_arm_field(
        actual,
        |arm| arm.capture.faces[0].stamp = None,
        validate_audit,
        "audit omitted stable font stamp or bytes SHA",
    )?;
    reject_arm_field(
        actual,
        |arm| arm.capture.faces[0].bytes_sha256 = None,
        validate_audit,
        "audit omitted stable font stamp or bytes SHA",
    )?;
    reject_capture_field(
        actual,
        |capture| capture.faces.clear(),
        "diagnostic capture incomplete: []",
    )?;
    reject_capture_field(
        actual,
        |capture| capture.dropped = 1,
        "diagnostic capture incomplete: []",
    )
}

fn reject_event_field(
    actual: &Arm,
    stage: &str,
    field: &str,
    value: serde_json::Value,
    message: &str,
) -> Result<(), String> {
    let mut changed = cloned_arm(actual);
    let event = changed
        .events
        .iter_mut()
        .find(|event| event["stage"] == stage)
        .ok_or("accepted actual event missing")?;
    event[field] = value;
    assert_eq!(validate_audit(&changed), Err(message.to_owned()));
    validate_audit(actual)
}

fn reject_runtime_evidence(actual: &Arm) -> Result<(), String> {
    reject_event_field(
        actual,
        "prepare",
        "success",
        false.into(),
        "known-only preparation/return evidence missing",
    )?;
    reject_event_field(
        actual,
        "known_parse_result",
        "valid",
        false.into(),
        "expected one successful valid known parse",
    )?;
    reject_event_field(
        actual,
        "selector",
        "admitted",
        false.into(),
        "known-only selector admission failed",
    )?;
    reject_event_field(
        actual,
        "known_parse_result",
        "route",
        "eager_reparse".into(),
        "eager fallback/reparse observed",
    )
}

fn reject_observer_envelope(actual: &Arm) -> Result<(), String> {
    let message = "existing raster-observer stage coverage/order differs from exact fixture";
    let mut reordered = actual.events.clone();
    reordered
        .first_mut()
        .ok_or("actual prepare event missing")?["stage"] = "missing_prepare".into();
    assert_eq!(validate_observer(&reordered), Err(message.to_owned()));
    let mut oversized = actual.events.clone();
    oversized
        .first_mut()
        .ok_or("actual prepare event missing")?["extra"] =
        "x".repeat(MAX_SERIALIZED_EVENT_BYTES).into();
    assert_eq!(validate_observer(&oversized), Err(message.to_owned()));
    validate_observer(&actual.events)
}

impl super::FileSharedDiagnostics {
    pub fn actual_file_shared_capture_validators_reject_missing_provenance_and_live_owners(
        observe_session: ObserveSession,
    ) -> Result<(), String> {
        let file = session(SourceRoute::File, Mode::Audit, observe_session)?;
        let shared = session(SourceRoute::SharedFile, Mode::Audit, observe_session)?;
        for actual in [&file, &shared] {
            validate_audit(actual)?;
            validate_observer(&actual.events)?;
            validate_capture(Mode::Audit, &actual.capture)?;
            reject_capture_provenance(actual)?;
            reject_runtime_evidence(actual)?;
            reject_observer_envelope(actual)?;
        }
        reject_live_owner_then_accept_drop(&shared)?;
        reject_actual_file_update(&file)?;
        validate_audit(&file)?;
        validate_audit(&shared)?;
        Ok(())
    }
}
