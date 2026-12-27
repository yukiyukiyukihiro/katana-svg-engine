use super::*;

#[test]
fn actual_binary_face_audit_keeps_fallback_evidence_and_ignores_missing_ids() -> Result<(), String>
{
    let (database, id, _) = real_database()?;
    let (_, capture) = super::super::with_actual_route(|| {
        super::super::record_actual_selected_face(&database, None);
        super::super::record_actual_selected_face(&database, Some(ID::dummy()));
        super::super::record_actual_selected_face(&database, Some(id));
    });
    assert_eq!(capture.faces.len(), 1);
    assert_eq!(capture.faces[0].kind, "Binary");
    assert_eq!(
        capture.errors,
        ["selected font source bytes or stable physical stamp could not be audited"]
    );
    assert_eq!(capture.dropped, 0);
    Ok(())
}

#[test]
fn inner_actual_route_panic_restores_outer_diagnostic_scope() {
    let ((), capture) = FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, || {
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            super::super::with_actual_route(|| {
                std::panic::resume_unwind(Box::new("inner audit panic"))
            })
        }));
        assert!(panic.is_err());
        assert_file_audit_restored();
        crate::markdown::svg_rasterize::SvgRasterizeOps::record_actual_html_font_markup(
            "scope restored",
            REGULAR_FONT_WEIGHT,
            None,
            REGULAR_FONT_WEIGHT_STYLE,
        );
    });
    assert!(!active());
    assert_eq!(capture.html_font_markups.len(), 1);
    assert_eq!(
        capture.html_font_markups[0]["computedFamily"],
        "scope restored"
    );
}

#[test]
fn missing_active_capture_reports_route_error_and_restores_scope() {
    let cases: [MissingCaptureRouteCase; 2] = [
        (
            missing_regular_route_capture,
            "diagnostic scope missing after operation",
        ),
        (
            missing_actual_route_capture,
            "actual font audit scope missing after operation",
        ),
    ];
    for (run, expected_error) in cases {
        let capture = run();
        assert_eq!(capture.errors, [expected_error]);
        assert_scope_is_restored();
    }
}

fn missing_regular_route_capture() -> Capture {
    let (_, capture) =
        FontSourceCapture::with_route(SourceRoute::File, Mode::Audit, remove_active_capture);
    capture
}

fn missing_actual_route_capture() -> Capture {
    let (_, capture) = super::super::with_actual_route(remove_active_capture);
    capture
}

fn remove_active_capture() {
    let _discarded = super::super::ACTIVE.with(|active| active.take());
}

fn assert_scope_is_restored() {
    assert!(!active());
    assert!(super::super::ROUTE.with(std::cell::Cell::get).is_none());
    assert!(matches!(
        super::super::MODE.with(std::cell::Cell::get),
        Mode::Measure
    ));
    assert!(!super::super::PASSIVE_AUDIT.with(std::cell::Cell::get));
    assert!(super::super::ACTIVE.with(|active| active.borrow().is_none()));
}

fn assert_file_audit_restored() {
    assert!(active());
    assert!(matches!(
        super::super::ROUTE.with(std::cell::Cell::get),
        Some(SourceRoute::File)
    ));
    assert!(matches!(
        super::super::MODE.with(std::cell::Cell::get),
        Mode::Audit
    ));
    assert!(!super::super::PASSIVE_AUDIT.with(std::cell::Cell::get));
}
