use super::*;

#[test]
fn bbox_observation_records_real_text_and_fresh_json() -> ProbeResult<()> {
    let record = super::super::super::observe("Noto Sans", NORMAL_FONT_WEIGHT)?;
    assert_bbox_record(&record)?;
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let output = directory.file("bbox.json");
    super::super::super::write_fresh(&output, &serde_json::to_vec(&record)?)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(output)?)?,
        record
    );
    Ok(())
}

#[test]
fn recursive_observer_uses_checked_in_font_in_isolated_database() -> ProbeResult<()> {
    let (record, calls, base_faces, final_base_faces, shared) = observe_bundled_noto()?;
    assert!(calls > 0);
    assert_eq!(base_faces, final_base_faces);
    assert!(!shared);
    assert_bbox_record(&record)?;
    let directory = super::super::super::super::probe_test_support::TempProbeDirectory::create()?;
    let output = directory.file("recursive.json");
    super::super::super::write_fresh(&output, &serde_json::to_vec(&record)?)?;
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(output)?)?,
        record
    );
    Ok(())
}

#[test]
fn recursive_observer_rejects_missing_and_non_text_svg_nodes() -> ProbeResult<()> {
    for (svg, expected) in [
        (
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect id="other" width="20" height="20"/></svg>"#,
            "text node missing",
        ),
        (
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect id="krr-text-measure" width="20" height="20"/></svg>"#,
            "expected text node",
        ),
    ] {
        let (options, face) = noto_options(svg)?;
        let tree = usvg::Tree::from_str(svg, &options)?;
        let bbox = super::super::super::text_node(&tree).map(|_| ());
        let recursive =
            super::super::observe_tree(&tree, "Noto", NORMAL_FONT_WEIGHT, face).map(|_| ());
        for result in [bbox, recursive] {
            let error = result.err().ok_or("invalid probe node was accepted")?;
            assert_eq!(error.to_string(), expected);
        }
    }
    Ok(())
}

#[test]
fn recursive_observer_propagates_svg_parse_failure_with_the_real_font() -> ProbeResult<()> {
    let font =
        include_bytes!("../../assets/test-fixtures/font-probes/recursive-latin-crsv-normal.ttf");
    let result = super::super::observe_svg("<svg", "Animal", NORMAL_FONT_WEIGHT, font);
    let error = result.err().ok_or("malformed probe SVG was accepted")?;
    assert!(error.downcast_ref::<usvg::Error>().is_some(), "{error}");
    Ok(())
}

pub(super) const NON_ALIAS_NOTO_FAMILY: &str = "Noto Sans";
pub(super) const NON_ALIAS_NOTO_TEXT: &str = "Noto";
#[test]
fn non_alias_svg_uses_the_original_html_font_selector() -> ProbeResult<()> {
    let svg = non_alias_svg();
    let (official_options, selected) = noto_options(&svg)?;
    let expected = parsed_probe_spans(&svg, &official_options)?;
    assert_selected_noto_face(&expected, selected)?;

    let mut wrapped_options = html_rasterizer_options(&svg);
    wrapped_options.fontdb = Arc::clone(&official_options.fontdb);
    let (original_calls, alias_calls) =
        count_original_and_alias_selectors(&mut wrapped_options, selected);
    let actual = parsed_probe_spans(&svg, &wrapped_options)?;

    assert!(original_calls.load(Ordering::Relaxed) > 0);
    assert_eq!(alias_calls.load(Ordering::Relaxed), 0);
    assert_eq!(actual, expected);
    assert_selected_noto_face(&actual, selected)?;
    Ok(())
}
