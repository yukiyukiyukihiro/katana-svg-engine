use super::{
    TEXT_PATH_FIXTURE, assert_attribute, assert_pixels_equal, assert_serialized_attribute,
    first_text, parse_writer_svg, usvg,
};
use rstest::rstest;
use std::path::Path;

#[test]
fn preserved_text_spacing_weight_and_length_attributes_roundtrip() -> Result<(), String> {
    let input = r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="60"><text x="12" y="32" font-family="Noto Sans" font-size="18"><tspan font-weight="600" letter-spacing="1.5" word-spacing="2.5" textLength="70" lengthAdjust="spacingAndGlyphs">Writer text</tspan></text></svg>"#;
    let original = parse_writer_svg(input, "writer-text-spacing")?;
    let options = usvg::WriteOptions {
        preserve_text: true,
        ..usvg::WriteOptions::default()
    };
    let serialized = original.to_string(&options);
    for (attribute, value) in [
        ("font-weight", "600"),
        ("letter-spacing", "1.5"),
        ("word-spacing", "2.5"),
        ("textLength", "70"),
        ("lengthAdjust", "spacingAndGlyphs"),
    ] {
        assert_attribute(&serialized, "tspan", attribute, value)?;
    }
    let parsed = parse_writer_svg(&serialized, "writer-text-spacing")?;
    assert_pixels_equal(&original, &parsed, "writer text spacing")?;
    Ok(())
}

#[test]
fn nonzero_text_path_offset_survives_preserving_writer() -> Result<(), String> {
    let input =
        std::fs::read_to_string(Path::new(TEXT_PATH_FIXTURE)).map_err(|error| error.to_string())?;
    let original = parse_writer_svg(&input, "text-path-start-offset-30")?;
    let options = usvg::WriteOptions {
        preserve_text: true,
        ..usvg::WriteOptions::default()
    };
    let serialized = original.to_string(&options);
    assert_serialized_attribute(&serialized, "startOffset", "30")?;
    let reparsed = parse_writer_svg(&serialized, "text-path-start-offset-30")?;
    assert_pixels_equal(&original, &reparsed, "text path start offset")?;
    Ok(())
}

#[rstest]
#[case::double_attribute_quotes(false, "'Odd/Face', Noto Sans")]
#[case::single_attribute_quotes(true, "\"Odd/Face\", Noto Sans")]
fn quoted_font_family_survives_preserving_writer_roundtrip(
    #[case] use_single_quote: bool,
    #[case] expected_family: &str,
) -> Result<(), String> {
    let input = r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="60"><text x="12" y="32" font-family="'Odd/Face', Noto Sans" font-size="18">Text</text></svg>"#;
    let original = parse_writer_svg(input, "writer-quoted-font-family")?;
    let options = usvg::WriteOptions {
        preserve_text: true,
        use_single_quote,
        ..usvg::WriteOptions::default()
    };
    let serialized = original.to_string(&options);
    assert_tspan_attribute(&serialized, "font-family", expected_family)?;
    let reparsed = parse_writer_svg(&serialized, "writer-quoted-font-family")?;
    assert_pixels_equal(&original, &reparsed, "quoted font family")?;
    Ok(())
}

#[test]
fn dominant_no_change_inherits_parent_before_writer_roundtrip() -> Result<(), String> {
    let input = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><text x="50" y="50" font-family="Noto Sans" font-size="18" dominant-baseline="middle"><tspan dominant-baseline="no-change">Edge Text</tspan></text></svg>"#;
    let original = parse_writer_svg(input, "dominant-no-change-inherits-parent")?;
    assert_dominant_baseline(&original, usvg::DominantBaseline::Middle)?;
    let options = usvg::WriteOptions {
        preserve_text: true,
        ..usvg::WriteOptions::default()
    };
    let serialized = original.to_string(&options);
    assert_tspan_attribute(&serialized, "dominant-baseline", "middle")?;
    let reparsed = parse_writer_svg(&serialized, "dominant-no-change-inherits-parent")?;
    assert_dominant_baseline(&reparsed, usvg::DominantBaseline::Middle)?;
    assert_pixels_equal(&original, &reparsed, "dominant no-change inheritance")?;
    Ok(())
}

fn assert_dominant_baseline(
    tree: &usvg::Tree,
    expected: usvg::DominantBaseline,
) -> Result<(), String> {
    let text = first_text(tree.root()).ok_or("text node missing")?;
    let actual = text
        .chunks()
        .first()
        .and_then(|chunk| chunk.spans().first())
        .map(usvg::TextSpan::dominant_baseline)
        .ok_or("text span missing")?;
    assert_eq!(actual, expected);
    Ok(())
}

fn assert_tspan_attribute(svg: &str, name: &str, expected: &str) -> Result<(), String> {
    let document = usvg::roxmltree::Document::parse(svg).map_err(|error| error.to_string())?;
    assert!(
        document
            .descendants()
            .any(|node| { node.has_tag_name("tspan") && node.attribute(name) == Some(expected) })
    );
    Ok(())
}
