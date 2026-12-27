use super::{
    additional_middle_layout_supported, layout_supported, layout_supported_with_zero_first_dy,
};

const FONT_SIZE: f32 = 14.0;
const FIRST_BASELINE: f32 = 20.0;
const LINE_ADVANCE: f32 = 16.8;
const MULTILINE_CHUNK_COUNT: usize = 2;
const THREE_LINE_CHUNK_COUNT: usize = 3;
const FONT_FAMILY: &str = "Noto Sans";
const FLAT: &str = "AB";
const MULTILINE: &str = "<tspan x='0' dy='0'>AB</tspan><tspan x='0' dy='16.8'>CD</tspan>";
const THREE_LINES: &str = "<tspan x='0' dy='0'>AB</tspan><tspan x='0' dy='16.8'>CD</tspan><tspan x='0' dy='16.8'>EF</tspan>";
#[cfg(target_os = "macos")]
const FILE_FONT_FAMILY: &str = "Trebuchet MS";

#[path = "svg_rasterize_html_glyph_baseline_middle_proof_tests.rs"]
mod proof;
#[path = "svg_rasterize_html_glyph_baseline_middle_text_path_tests.rs"]
mod text_path_tests;

#[path = "svg_rasterize_html_glyph_baseline_middle_lane_support.rs"]
mod support;
use support::{
    assert_additional_rejected, assert_prepared_line_origins, assert_proven_admission,
    authored_context, file_fixture, fixture, primary_shift, rasterizer, source, text,
};

#[test]
fn flat_middle_keeps_the_original_zero_baseline_correction() -> Result<(), String> {
    for attributes in ["", "dy='0'"] {
        let tree = file_fixture(FLAT, attributes)?;
        let text = text(&tree)?;
        assert!(!layout_supported_with_zero_first_dy(text, false));
        assert!(!additional_middle_layout_supported(text));
        assert!(!layout_supported(text));
        let context = authored_context(FLAT, attributes, FILE_FONT_FAMILY)?;
        assert!(!context.matches(text));
        assert!(!context.matches_additional(text));
        let rasterizer = rasterizer(&tree, Some(&context));
        assert!(super::super::resolved_policy(&rasterizer, text)?.is_none());
        assert_prepared_line_origins(&tree, &context, 0.0, 1)?;
    }
    Ok(())
}

#[test]
fn explicit_chunk_line_breaks_admit_uniform_middle_text() -> Result<(), String> {
    let tree = fixture(MULTILINE, "")?;
    let text = text(&tree)?;
    assert_eq!(text.chunks().len(), MULTILINE_CHUNK_COUNT);
    assert!(text.dy().contains(&LINE_ADVANCE));
    assert!(!layout_supported_with_zero_first_dy(text, false));
    assert!(additional_middle_layout_supported(text));
    assert!(!layout_supported(text));
    assert_proven_admission(&tree, MULTILINE, "")?;
    Ok(())
}
#[test]
fn additional_lane_rejects_mixed_sizes_spacing_and_rotation() -> Result<(), String> {
    for attributes in [
        "letter-spacing='1'",
        "word-spacing='1'",
        "rotate='3'",
        "dx='1'",
        "alignment-baseline='middle'",
        "transform='rotate(10)'",
        "transform='scale(2 1)'",
        "text-decoration='underline'",
    ] {
        assert_additional_rejected(MULTILINE, attributes)?;
    }
    for body in [
        "<tspan x='0' dy='0' font-size='12'>AB</tspan><tspan x='0' dy='16.8'>CD</tspan>",
        "<tspan x='0' dy='0' font-family='serif'>AB</tspan><tspan x='0' dy='16.8'>CD</tspan>",
        "<tspan x='0' dy='0' dominant-baseline='central'>AB</tspan><tspan x='0' dy='16.8'>CD</tspan>",
        "<tspan x='0' dy='0' textLength='80'>AB</tspan><tspan x='0' dy='16.8'>CD</tspan>",
    ] {
        assert_additional_rejected(body, "")?;
    }
    Ok(())
}
#[test]
fn additional_lane_rejects_mid_chunk_dy_and_unreset_line_breaks() -> Result<(), String> {
    assert_additional_rejected(&MULTILINE.replace("dy='0'", "dy='0 1'"), "")?;
    assert_additional_rejected("<tspan>AB</tspan><tspan y='40'>CD</tspan>", "")?;
    Ok(())
}

#[test]
fn existing_nonzero_first_dy_lane_keeps_its_previous_admission() -> Result<(), String> {
    let tree = fixture(FLAT, "dy='1'")?;
    let text = text(&tree)?;
    assert!(layout_supported_with_zero_first_dy(text, false));
    assert!(layout_supported(text));
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn additional_lane_rejects_resolved_fallback_faces() -> Result<(), String> {
    for body in [
        "<tspan x='0' dy='0'>AB動物</tspan><tspan x='0' dy='16.8'>CD</tspan>",
        "<tspan x='0' dy='0'>AB</tspan><tspan x='0' dy='16.8'>CD動物</tspan>",
        "<tspan x='0' dy='0'>動物AB</tspan><tspan x='0' dy='16.8'>CD</tspan>",
    ] {
        let tree = file_fixture(body, "")?;
        let text = text(&tree)?;
        assert_eq!(text.chunks().len(), MULTILINE_CHUNK_COUNT);
        let faces = text
            .layouted()
            .iter()
            .flat_map(|span| &span.positioned_glyphs)
            .map(|glyph| glyph.font)
            .collect::<std::collections::HashSet<_>>();
        assert!(faces.len() > 1, "fixture must use a fallback face: {body}");
        assert!(!additional_middle_layout_supported(text), "{body}");
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn explicit_multiline_reuses_the_existing_primary_baseline_shift() -> Result<(), String> {
    let old = file_fixture(FLAT, "dy='1'")?;
    let expected = primary_shift(&old, None)?;
    for (body, count) in [
        (MULTILINE, MULTILINE_CHUNK_COUNT),
        (THREE_LINES, THREE_LINE_CHUNK_COUNT),
    ] {
        let tree = file_fixture(body, "")?;
        let context = authored_context(body, "", FILE_FONT_FAMILY)?;
        assert!(context.matches_additional(text(&tree)?));
        assert_eq!(primary_shift(&tree, Some(&context))?, expected);
        assert_prepared_line_origins(&tree, &context, expected, count)?;
    }
    Ok(())
}
