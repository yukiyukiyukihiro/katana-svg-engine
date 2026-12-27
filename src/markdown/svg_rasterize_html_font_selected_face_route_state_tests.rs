use super::*;

#[test]
fn selected_face_real_ab_a_reuses_alias_after_weak_disassociation() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let backings = std::cell::RefCell::new(Vec::new());
    SvgRasterizeOps::with_html_font_render_scope(|| check_ab_alias_scope(&fixture, &backings))?;
    assert_state_empty(&fixture.context)?;
    assert_backings_released(&backings);
    Ok(())
}

#[test]
fn selected_face_real_ttc_nonzero_index_keeps_all_prefix_and_generic_contracts()
-> Result<(), String> {
    let fixture = Fixture::new()?;
    let backings = std::cell::RefCell::new(Vec::new());
    SvgRasterizeOps::with_html_font_render_scope(|| -> Result<(), String> {
        let observer = raster_observer::Scope::enter();
        let attempt = fixture.context.begin().ok_or("attempt missing")?;
        let mut database = fixture.database();
        let alias = fixture.select(&mut database, fixture.ttc)?;
        fixture.assert_face(&database, fixture.ttc, alias)?;
        assert!(database.face(alias).ok_or("TTC alias missing")?.index > 0);
        assert_eq!(fixture.select(&mut database, fixture.ttc)?, alias);
        assert!(fixture.context.finish(&database));
        assert_eq!(alias_count(&observer.snapshot(), "appended"), 1);
        assert_eq!(alias_count(&observer.snapshot(), "reused"), 1);
        *backings.borrow_mut() = mapped_backings(&fixture.context)?;
        drop(attempt);
        Ok(())
    })?;
    assert_state_empty(&fixture.context)?;
    assert_backings_released(&backings);
    Ok(())
}

#[test]
fn selected_face_real_distinct_databases_and_cow_never_confuse_same_local_id() -> Result<(), String>
{
    let fixture = Fixture::new()?;
    let backings = std::cell::RefCell::new(Vec::new());
    SvgRasterizeOps::with_html_font_render_scope(|| check_cow_scope(&fixture, &backings))?;
    assert_state_empty(&fixture.context)?;
    assert_backings_released(&backings);
    Ok(())
}

#[test]
fn selected_face_real_replace_and_absent_appearance_reject_previous_alias() -> Result<(), String> {
    for replace in [true, false] {
        let fixture = Fixture::new()?;
        let state = MutationAttempt::new();
        SvgRasterizeOps::with_html_font_render_scope(|| {
            check_selected_mutation_attempt(&fixture, &state, replace)
        })?;

        state.assert_finished(&fixture, if replace { 2 } else { 1 })?;
    }
    Ok(())
}

#[test]
fn selected_face_unselected_file_replace_rejects_at_transaction_exit_and_releases()
-> Result<(), String> {
    let fixture = Fixture::new()?;
    let state = MutationAttempt::new();
    SvgRasterizeOps::with_html_font_render_scope(|| {
        check_unselected_mutation_attempt(&fixture, &state)
    })?;

    state.assert_finished(&fixture, 2)?;
    Ok(())
}

#[test]
fn selected_face_prefix_and_generic_mutation_fail_closed() -> Result<(), String> {
    for generic in [true, false] {
        let fixture = Fixture::new()?;
        let backings = std::cell::RefCell::new(Vec::new());
        SvgRasterizeOps::with_html_font_render_scope(|| {
            check_prefix_mutation_scope(&fixture, &backings, generic)
        })?;
        assert_state_empty(&fixture.context)?;
        assert_backings_released(&backings);
    }
    Ok(())
}

#[test]
fn selected_face_unwind_clears_attempt_backing_and_restarts_without_poison() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let backings = std::cell::RefCell::new(Vec::new());
    SvgRasterizeOps::with_html_font_render_scope(|| check_unwind_scope(&fixture, &backings))?;
    assert_state_empty(&fixture.context)?;
    assert_backings_released(&backings);
    Ok(())
}

#[test]
fn selected_face_default_standalone_parse_uses_selected_route_and_final_tree_drop()
-> Result<(), Box<dyn std::error::Error>> {
    katana_render_support::test_support::probe_process::ProbeProcess::run_exact_probe(
        "markdown::svg_rasterize::font::html::lazy_parse::selected_face::tests::selected_face_default_standalone_parse_uses_selected_route_and_final_tree_drop_in_fresh_process",
        &[],
    )?;
    Ok(())
}
#[test]
fn selected_face_real_nested_usvg_database_keeps_namespaces_distinct() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let backings = std::cell::RefCell::new(Vec::new());
    SvgRasterizeOps::with_html_font_render_scope(|| check_nested_scope(&fixture, &backings))?;
    assert_state_empty(&fixture.context)?;
    assert_backings_released(&backings);
    Ok(())
}

#[test]
fn selected_face_installed_fallback_invalidates_real_usvg_parse() -> Result<(), String> {
    let fixture = Fixture::new()?;
    let backings = std::cell::RefCell::new(Vec::new());
    SvgRasterizeOps::with_html_font_render_scope(|| check_fallback_scope(&fixture, &backings))?;
    assert_state_empty(&fixture.context)?;
    assert_backings_released(&backings);
    Ok(())
}
