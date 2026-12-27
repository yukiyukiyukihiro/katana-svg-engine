use super::super::{HtmlGlyphRasterizer, MiddlePolicy, shift};
use crate::markdown::svg_rasterize::font_file_fixture;
use resvg::usvg::Node;

#[path = "svg_rasterize_html_glyph_baseline_middle_scale_support.rs"]
mod support;
use support::{
    assert_middle_font_without_x, cjk_middle_tree, middle_policy, middle_shift_for_svg_scale,
    noto_file_fixture, variable_middle_tree,
};

#[cfg(target_os = "macos")]
const CJK_WITHOUT_X: &[u8] =
    include_bytes!("../../tests/fixtures/fonts/han-kerning/NotoSansCJKjp-han14.otf");
const VALID_CSS_SCALE: f32 = 1.0;
const INVALID_CSS_SCALES: &[Option<f32>] =
    &[None, Some(f32::NAN), Some(0.0), Some(-VALID_CSS_SCALE)];

#[test]
fn middle_shift_rejects_invalid_scales_with_a_valid_file_face() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let fixture = noto_file_fixture(&directory)?;
    let rasterizer = HtmlGlyphRasterizer::new(&fixture.database);
    let metadata = rasterizer.face_metadata(fixture.face_id)?;
    let calculate = |scale| {
        shift(
            &rasterizer,
            fixture.face_id,
            &metadata,
            MiddlePolicy::from_policy(middle_policy(scale)).ok_or("middle policy rejected")?,
            None,
        )
    };
    for &scale in INVALID_CSS_SCALES {
        assert_eq!(calculate(scale)?, None);
    }
    assert!(calculate(Some(VALID_CSS_SCALE))?.is_some_and(f32::is_finite));
    Ok(())
}
#[test]
fn tiny_svg_scale_rejects_middle_shift_when_css_font_size_rounds_to_zero() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let fixture = noto_file_fixture(&directory)?;
    for (scale, expected) in [(0.0005_f32, false), (0.001_f32, true)] {
        let actual = middle_shift_for_svg_scale(&fixture, scale)?;
        assert_eq!(
            actual.is_some_and(f32::is_finite),
            expected,
            "scale {scale}"
        );
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn middle_policy_uses_the_applied_variable_face_metrics() -> Result<(), String> {
    let (tree, id) = variable_middle_tree()?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("variable middle text missing".into());
    };
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    assert!(rasterizer.face_metadata(id)?.unsupported);
    let face = rasterizer
        .primary_variable_face(text, id)?
        .ok_or("variable face missing")?;
    let policy = super::super::super::uniform_policy(text).ok_or("middle policy missing")?;
    let policy = MiddlePolicy::from_policy(policy).ok_or("middle policy rejected")?;
    let expected = shift(&rasterizer, id, &face.metadata(), policy, Some(&face))?
        .filter(|value| value.is_finite())
        .ok_or("variable middle shift missing")?;
    let resolved = super::super::super::resolved_policy(&rasterizer, text)?
        .and_then(|value| value.primary_shift)
        .ok_or("resolved shift missing")?;
    assert_eq!(resolved, expected);
    let super::super::super::super::Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("variable middle text not prepared".into());
    };
    assert!(!spans.is_empty());
    assert!(
        spans
            .iter()
            .all(|span| span.font == id && span.baseline_shift == expected)
    );
    Ok(())
}

#[test]
fn middle_without_x_glyph_preserves_original_glyph_origin() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let fixture = font_file_fixture::create(directory.path().join("han14.otf"), CJK_WITHOUT_X)
        .map_err(|error| error.to_string())?;
    let tree = cjk_middle_tree(&fixture)?;
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("CJK middle text missing".into());
    };
    assert!(super::super::super::uniform_policy(text).is_some());
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    assert_middle_font_without_x(&rasterizer, fixture.face_id)?;
    assert!(super::super::super::resolved_policy(&rasterizer, text)?.is_none());
    let super::super::super::super::Prepared::Ready(spans) = rasterizer.prepare(text)? else {
        return Err("CJK middle text not prepared".into());
    };
    let span = spans.first().ok_or("CJK glyph span missing")?;
    let glyph = span.glyphs.first().ok_or("CJK glyph missing")?;
    assert_eq!(glyph.font, fixture.face_id);
    assert_eq!(span.baseline_shift, 0.0);
    assert_eq!(
        super::super::super::super::paint::normalized_transform(span, glyph, 1.0).ty,
        glyph.transform().ty
    );
    Ok(())
}
