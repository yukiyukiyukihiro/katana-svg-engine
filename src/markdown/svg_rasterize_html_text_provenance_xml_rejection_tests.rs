use super::*;

#[test]
fn changed_markup_or_moved_id_is_not_registered() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let changed = wrap(&markup.replace("fill=\"black\"", "fill=\"red\""));
    let id = "krr-html-text-1";
    let text = markup.replace(&format!(" id=\"{id}\""), "");
    let moved = wrap(&format!("<g id=\"{id}\">{text}</g>"));
    for svg in [changed, moved] {
        assert!(validated(&provenance, &svg)?.is_empty());
        assert!(!routing(&provenance, &svg)?.all_text_verified);
    }
    Ok(())
}

#[test]
fn duplicate_source_id_disables_generated_text_routing() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let svg = wrap(&format!(r#"{markup}<path id="krr-html-text-1" d="M0 0"/>"#));
    assert!(validated(&provenance, &svg)?.is_empty());
    assert!(!routing(&provenance, &svg)?.all_text_verified);
    Ok(())
}

#[test]
fn embedded_svg_text_duplicate_rejects_only_colliding_registration() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let nested = r#"<image id="embedded" width="1" height="1" href="data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20width='1'%20height='1'%3E%3Ctext%20id='krr-html-text-1'%20font-family='Noto%20Sans'%20x='0'%20y='1'%3EX%3C/text%3E%3C/svg%3E"/>"#;
    let svg = wrap(&format!("{nested}{markup}"));
    let tree = parse(&svg)?;
    let ids = tree_ids(&tree);
    assert_eq!(ids.counts["krr-html-text-1"].len(), 2);
    assert!(
        provenance
            .validated_ids(&svg, &tree)
            .map_err(|error| error.to_string())?
            .is_empty()
    );
    Ok(())
}

#[test]
fn embedded_svg_text_without_id_disables_complete_routing() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let svg = wrap(&format!("{}{markup}", embedded_text_image(None)));
    let routing = routing(&provenance, &svg)?;
    assert_eq!(routing.ids, HashSet::from(["krr-html-text-1".to_string()]));
    assert!(!routing.all_text_verified);
    Ok(())
}

#[test]
fn embedded_svg_text_with_foreign_id_disables_complete_routing() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let svg = wrap(&format!("{}{markup}", embedded_text_image(Some("foreign"))));
    let routing = routing(&provenance, &svg)?;
    assert_eq!(routing.ids, HashSet::from(["krr-html-text-1".to_string()]));
    assert!(!routing.all_text_verified);
    Ok(())
}

#[test]
fn empty_provenance_never_claims_complete_text_routing() -> Result<(), String> {
    let provenance = GeneratedHtmlTextProvenance::default();
    let svg = wrap(r#"<text font-family="Noto Sans" x="1" y="12">Label</text>"#);
    let routing = routing(&provenance, &svg)?;
    assert!(routing.ids.is_empty());
    assert!(!routing.all_text_verified);
    Ok(())
}

#[test]
fn unrelated_duplicate_ids_do_not_disable_generated_text_routing() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let duplicate_paths = r#"<path id="shared" d="M1 1H5V5Z"/><path id="shared" d="M2 2H6V6Z"/>"#;
    let svg = wrap(&format!("{markup}{duplicate_paths}"));
    assert_eq!(
        validated(&provenance, &svg)?,
        HashSet::from(["krr-html-text-1".to_string()])
    );
    Ok(())
}

#[test]
fn partial_generated_text_registration_disables_complete_routing() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let first = recorded_markup(&mut provenance);
    let second = recorded_markup(&mut provenance);
    let changed = second.replace("Label", "Changed");
    let svg = wrap(&format!("{first}{changed}"));
    let routing = routing(&provenance, &svg)?;
    assert_eq!(routing.ids, HashSet::from(["krr-html-text-1".to_string()]));
    assert!(!routing.all_text_verified);
    Ok(())
}

#[test]
fn malformed_source_is_rejected_when_provenance_exists() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let _ = recorded_markup(&mut provenance);
    let tree = parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="24"/>"#)?;
    assert!(provenance.validated_ids("<svg>", &tree).is_err());
    Ok(())
}

#[test]
fn shared_document_hash_ranges_follow_original_utf8_source() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    let markup = recorded_markup(&mut provenance);
    let svg = wrap(&format!("<!-- 日本語の前置き -->{markup}"));
    assert!(routing(&provenance, &svg)?.all_text_verified);
    Ok(())
}

#[test]
fn unmarkable_markup_preserves_input_and_next_generated_id() -> Result<(), String> {
    let mut provenance = GeneratedHtmlTextProvenance::default();
    for markup in [
        r#"<path d="M0 0"/>"#,
        r#"<text x="1""#,
        r#"<text id="authored">A</text>"#,
    ] {
        assert_eq!(provenance.record(markup.to_owned()), markup);
        assert!(provenance.entries.is_empty());
    }
    let marked = recorded_markup(&mut provenance);
    assert_eq!(provenance.entries.len(), 1);
    assert_eq!(
        validated(&provenance, &wrap(&marked))?,
        HashSet::from(["krr-html-text-1".to_owned()])
    );
    let second = recorded_markup(&mut provenance);
    assert_eq!(provenance.entries.len(), 2);
    assert_eq!(
        validated(&provenance, &wrap(&format!("{marked}{second}")))?,
        HashSet::from(["krr-html-text-1".to_owned(), "krr-html-text-2".to_owned()])
    );
    Ok(())
}
