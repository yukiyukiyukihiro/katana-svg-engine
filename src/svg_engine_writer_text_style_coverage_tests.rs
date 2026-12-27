use super::{ALPHA_CHANNEL, RGBA_CHANNELS, first_text, parse_writer_svg, usvg};

use super::writer_coverage_tests::{assert_attribute, assert_pixels_equal};

#[path = "svg_engine_writer_text_path_roundtrip_tests.rs"]
mod text_path_roundtrip_tests;

const TEXT_PATH_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/tests/text/textPath/startOffset=30.svg"
);

#[path = "svg_engine_writer_text_style_cases_tests.rs"]
mod text_style_cases;
#[path = "svg_engine_writer_text_style_extended_cases_tests.rs"]
mod text_style_extended_cases;

fn style_input(property: &str, value: &str) -> String {
    if property == "baseline-shift" {
        return format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><text x="50" y="50" font-family="Noto Sans" font-size="18"><tspan style="{property}:{value}">Edge Text</tspan></text></svg>"#
        );
    }
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><text x="50" y="50" font-family="Noto Sans" font-size="18" style="{property}:{value}">Edge Text</text></svg>"#
    )
}
fn assert_serialized_attribute(svg: &str, name: &str, expected: &str) -> Result<(), String> {
    let document = usvg::roxmltree::Document::parse(svg).map_err(|error| error.to_string())?;
    assert!(
        document
            .descendants()
            .any(|node| node.attribute(name) == Some(expected)),
        "writer omitted {name}={expected}"
    );
    Ok(())
}

fn assert_text_model(original: &usvg::Tree, parsed: &usvg::Tree) -> Result<(), String> {
    let left = first_text(original.root()).ok_or("original text missing")?;
    let right = first_text(parsed.root()).ok_or("reparsed text missing")?;
    assert_eq!(left.writing_mode(), right.writing_mode());
    assert_eq!(left.rendering_mode(), right.rendering_mode());
    assert_eq!(left.chunks().len(), right.chunks().len());
    for (a, b) in left.chunks().iter().zip(right.chunks()) {
        assert_eq!(a.text(), b.text());
        assert_eq!(a.anchor(), b.anchor());
        assert_eq!(a.spans().len(), b.spans().len());
        for (first, second) in a.spans().iter().zip(b.spans()) {
            assert_span_model(first, second);
        }
    }
    Ok(())
}

fn assert_span_model(first: &usvg::TextSpan, second: &usvg::TextSpan) {
    assert_eq!(first.font(), second.font());
    assert_eq!(first.small_caps(), second.small_caps());
    assert_eq!(first.apply_kerning(), second.apply_kerning());
    assert_eq!(first.paint_order(), second.paint_order());
    assert_eq!(first.letter_spacing(), second.letter_spacing());
    assert_eq!(first.word_spacing(), second.word_spacing());
    assert_eq!(first.dominant_baseline(), second.dominant_baseline());
    assert_eq!(first.alignment_baseline(), second.alignment_baseline());
}
