use super::*;

#[test]
fn admitted_receipt_selected_replacement_still_rejects_uncached_generation() -> Result<(), String> {
    test_support::selected_replacement_rejects_uncached_generation(&Fixture::new()?)
}

#[test]
fn admitted_receipt_is_bound_to_context_database_proof_and_selected_id() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let other = Fixture::new()?;
    SvgRasterizeOps::with_html_font_render_scope(|| {
        let attempt = fixture.context.begin().ok_or("attempt missing")?;
        let admission = receipt(&fixture, fixture.a)?;
        assert!(!admission.matches(&other.context.proof, &fixture.context.original, fixture.a));
        assert!(!admission.matches(&fixture.context.proof, &fixture.database(), fixture.a));
        assert!(!admission.matches(&fixture.context.proof, &fixture.context.original, fixture.b));
        let state = fixture.context.state.lock().map_err(|_| "state poisoned")?;
        let admitted = AdmittedAttempt {
            context: &fixture.context,
            state,
            admission,
        };
        assert!(
            other
                .context
                .render_face(&mut other.database(), fixture.a, Some(admitted))
                .is_none()
        );
        assert!(fixture.context.finish(&fixture.database()));
        drop(attempt);
        assert_state_empty(&fixture.context)?;
        Ok(())
    })
}

#[test]
fn admitted_local_missing_fixture_restores_thread_state_after_unwind() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let outcome =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
            let _injection = raster_observer::LocalMissingFontScope::enter(
                Arc::clone(&fixture.context.original),
                Arc::clone(&fixture.context.proof),
                fixture.root.join("absent.ttf"),
            )?;
            std::panic::resume_unwind(Box::new("fixture unwind"));
        }));
    assert!(outcome.is_err());
    raster_observer::local_missing_after_selector(&Database::new(), true);
    assert!(!fixture.root.join("absent.ttf").exists());
    assert_state_empty(&fixture.context)?;
    Ok(())
}

#[test]
fn admitted_installed_selector_without_active_attempt_cannot_map() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let valid = Arc::new(AtomicBool::new(true));
    let options = installed_options(&fixture, &valid);
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="30"><text y="20" font-family="Arial">AB</text></svg>"#;
    let tree = usvg::Tree::from_str(svg, &options).map_err(|e| e.to_string())?;
    assert!(!valid.load(Ordering::Relaxed));
    assert!(tree_backings(&tree).is_empty());
    assert_state_empty(&fixture.context)?;
    Ok(())
}
