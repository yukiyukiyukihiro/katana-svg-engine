use super::{HtmlFontRequest, font_family_value, is_cjk_character};

#[cfg(target_os = "macos")]
#[test]
fn registered_native_alias_is_removed_from_the_discovery_request() -> Result<(), String> {
    use crate::markdown::svg_rasterize::native_html_faces;
    use resvg::usvg::fontdb::Source;
    use std::path::PathBuf;

    let mut database = resvg::usvg::fontdb::Database::new();
    let face_id = *database
        .load_font_source(Source::File(PathBuf::from(
            "/System/Library/Fonts/Times.ttc",
        )))
        .first()
        .ok_or("Times has no face")?;
    let face = database.face(face_id).ok_or("Times has no face")?;
    let scope = native_html_faces::Scope::enter();
    let alias = native_html_faces::register(face, None).ok_or("native alias unavailable")?;
    let svg =
        format!("<g font-family=\"Times\"><text font-family=\"&quot;{alias}&quot;\">文</text></g>");
    assert_eq!(HtmlFontRequest::from_markup(&svg).families, ["times"]);
    drop(scope);
    assert_eq!(
        HtmlFontRequest::from_markup(&svg).families,
        [alias, "times".into()]
    );
    Ok(())
}

#[test]
fn parses_css_and_bare_attribute_font_family_values() {
    assert_eq!(
        font_family_value("'Noto Sans'; color: red", false),
        "Noto Sans"
    );
    assert_eq!(font_family_value("Arial class=label", true), "Arial");
}

#[test]
fn stops_css_font_family_at_the_end_of_an_inline_style_attribute() {
    assert_eq!(font_family_value("Arial\" class=label", false), "Arial");
    assert_eq!(font_family_value("\"Noto Sans\"'", false), "Noto Sans");
    assert_eq!(
        font_family_value("Arial, \"Noto Sans\">", false),
        "Arial, \"Noto Sans"
    );
    assert_eq!(
        HtmlFontRequest::from_markup(r#"<span style="font-family: Arial">text</span>"#).families,
        vec!["arial"]
    );
}

#[test]
fn recognizes_the_upper_cjk_extension_boundary() {
    assert!(is_cjk_character('\u{20000}'));
}

#[test]
fn text_request_normalizes_lists_and_keeps_text_coverage_separate() {
    let request = HtmlFontRequest::from_text(
        " Sans-Serif, &apos;Été&apos;, SANS-SERIF, '', 日本語 ",
        "Latin",
    );
    assert_eq!(request.families, ["sans-serif", "été", "日本語"]);
    assert!(!request.needs_cjk && !request.needs_emoji);
    let embedded = HtmlFontRequest::from_text("FONT-FAMILY: Arial; color: red", "漢😀");
    assert_eq!(embedded.families, ["arial"]);
    assert!(embedded.needs_cjk && embedded.needs_emoji);
    assert!(
        HtmlFontRequest::from_text(" , '', ", "x")
            .families
            .is_empty()
    );
}
