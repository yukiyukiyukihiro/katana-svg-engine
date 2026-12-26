use super::{AId, Document};

#[path = "svg_engine_svgtree_parse_regression_tests.rs"]
mod regression_tests;

#[path = "svg_engine_svgtree_text_attribute_tests.rs"]
mod text_attribute_tests;

fn parse_document<'a>(source: &'a str, injected: Option<&'a str>) -> Result<Document<'a>, String> {
    let xml = roxmltree::Document::parse(source).map_err(|error| error.to_string())?;
    Document::parse_tree(&xml, injected).map_err(|error| error.to_string())
}

fn raw_attribute<'doc, 'input>(
    document: &'doc Document<'input>,
    id: &str,
    aid: AId,
) -> Result<&'doc str, String> {
    document
        .element_by_id(id)
        .ok_or_else(|| format!("element {id} missing"))?
        .attributes()
        .iter()
        .find(|attribute| attribute.name == aid)
        .map(|attribute| attribute.value.as_str())
        .ok_or_else(|| format!("attribute {aid:?} missing on {id}"))
}

fn assert_one_neutralized_link(
    document: &Document<'_>,
    ids: [&str; 2],
    aid: AId,
) -> Result<(), String> {
    let values = [
        raw_attribute(document, ids[0], aid)?,
        raw_attribute(document, ids[1], aid)?,
    ];
    if values.iter().filter(|value| **value == "none").count() != 1
        || values
            .iter()
            .filter(|value| value.starts_with("url(#"))
            .count()
            != 1
    {
        return Err(format!(
            "recursive links on {ids:?} were not reduced to one edge"
        ));
    }
    Ok(())
}

fn assert_attribute_value(source: &str, id: &str, aid: AId, expected: &str) -> Result<(), String> {
    let document = parse_document(source, None)?;
    if raw_attribute(&document, id, aid)? != expected {
        return Err(format!(
            "{aid:?} on {id} did not match the authored contract"
        ));
    }
    Ok(())
}

fn assert_recursive_pair(source: &str, ids: [&str; 2], aid: AId) -> Result<(), String> {
    let document = parse_document(source, None)?;
    assert_one_neutralized_link(&document, ids, aid)
}

#[test]
fn css_cascade_inline_style_first_child_and_unsupported_pseudo_are_distinguished()
-> Result<(), String> {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg">
      <style>.tone { fill: red; } .tone { fill: blue; }
      rect:first-child { stroke: green; } rect:hover { stroke: red; }</style>
      <style/><g><rect id="first" class="tone" fill="black" style="fill: yellow"/>
      <rect id="second" class="tone"/></g></svg>"#;
    let document = parse_document(source, Some(".tone { fill: lime; }"))?;
    let first = document
        .element_by_id("first")
        .ok_or_else(|| "first rect missing".to_owned())?;
    let second = document
        .element_by_id("second")
        .ok_or_else(|| "second rect missing".to_owned())?;

    if first.attribute::<&str>(AId::Fill) != Some("yellow")
        || second.attribute::<&str>(AId::Fill) != Some("blue")
        || first.attribute::<&str>(AId::Stroke) != Some("green")
        || second.attribute::<&str>(AId::Stroke).is_some()
    {
        return Err("CSS source order, inline style, or pseudo-class contract changed".to_owned());
    }
    Ok(())
}

#[test]
fn quoted_semicolon_in_font_family_does_not_split_inline_declarations() -> Result<(), String> {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="t" style="font-family:'A;B'; fill:red"/></svg>"#;
    let document = parse_document(source, None)?;
    assert_eq!(raw_attribute(&document, "t", AId::FontFamily)?, "'A;B'");
    assert_eq!(raw_attribute(&document, "t", AId::Fill)?, "red");
    Ok(())
}

#[test]
fn explicit_inherit_resolves_ancestor_direct_parent_and_attribute_defaults() -> Result<(), String> {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg">
      <g opacity="0.25" fill="red"><g><rect id="descendant" fill="inherit" opacity="inherit" stroke="inherit"/></g>
      <rect id="direct" opacity="inherit"/></g></svg>"#;
    let document = parse_document(source, None)?;
    for (id, aid, expected) in [
        ("descendant", AId::Fill, "red"),
        ("descendant", AId::Opacity, "1"),
        ("descendant", AId::Stroke, "none"),
        ("direct", AId::Opacity, "0.25"),
    ] {
        assert_eq!(raw_attribute(&document, id, aid)?, expected);
    }
    Ok(())
}

#[test]
fn explicit_inherit_uses_group_defaults_and_skips_undefined_defaults() -> Result<(), String> {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg"><g>
      <text id="target" image-rendering="inherit" shape-rendering="inherit"
        text-rendering="inherit" letter-spacing="inherit" word-spacing="inherit"
        font-optical-sizing="inherit">A</text>
      </g></svg>"#;
    let document = parse_document(source, None)?;
    for (attribute, expected) in [
        (AId::ImageRendering, "auto"),
        (AId::ShapeRendering, "auto"),
        (AId::TextRendering, "auto"),
        (AId::LetterSpacing, "normal"),
        (AId::WordSpacing, "normal"),
    ] {
        assert_eq!(raw_attribute(&document, "target", attribute)?, expected);
    }
    let target = document
        .element_by_id("target")
        .ok_or_else(|| "target text missing".to_owned())?;
    assert!(
        target
            .attributes()
            .iter()
            .all(|attribute| attribute.name != AId::FontOpticalSizing),
        "font-optical-sizing without an inherited default must not be inserted"
    );
    Ok(())
}

#[rstest::rstest]
#[case::expands_declared_properties(
    r#"<svg xmlns="http://www.w3.org/2000/svg">
      <style>.label { font: italic small-caps bold condensed 16px serif; }</style>
      <g id="target" class="label"/></svg>"#,
    &[
        (AId::FontStyle, "italic"),
        (AId::FontVariant, "small-caps"),
        (AId::FontWeight, "bold"),
        (AId::FontStretch, "condensed"),
        (AId::FontSize, "16px"),
        (AId::FontFamily, "serif"),
        (AId::LineHeight, "normal"),
    ],
)]
#[case::resets_longhands_except_important_declarations(
    r#"<svg xmlns="http://www.w3.org/2000/svg">
      <g id="target" style="font-style: oblique; font-weight: 900 !important; font: 12px sans-serif"/>
      </svg>"#,
    &[
        (AId::FontStyle, "normal"),
        (AId::FontWeight, "900"),
        (AId::FontStretch, "normal"),
        (AId::FontSize, "12px"),
        (AId::FontFamily, "sans-serif"),
    ],
)]
fn font_shorthand_applies_longhand_values(
    #[case] source: &str,
    #[case] expected_attributes: &[(AId, &str)],
) -> Result<(), String> {
    let document = parse_document(source, None)?;
    for &(attribute, expected) in expected_attributes {
        assert_eq!(raw_attribute(&document, "target", attribute)?, expected);
    }
    Ok(())
}

#[path = "svg_engine_svgtree_parse_recursive_references_tests.rs"]
mod recursive_references;
