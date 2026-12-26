use super::super::{
    AuthoredClipInfo, FallbackTextRasterizer, SVG_CANVAS_SIZE, SvgCompositeRenderer,
    parse_svg_pixmap_with_bundled_fonts, render_existing_svg_with_bundled_fonts,
};
use super::TEXT_SVG;

const SOURCE_OVER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><clipPath id="window"><rect x="10" y="10" width="20" height="20"/></clipPath></defs><rect width="40" height="40" fill="#202020"/><g clip-path="url(#window)"><rect width="40" height="40" fill="#e0e0e0"/></g></svg>"##;
const ISOLATED_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><clipPath id="window"><rect x="10" y="10" width="20" height="20"/></clipPath></defs><rect width="40" height="40" fill="#202020"/><g clip-path="url(#window)" style="isolation:isolate"><rect width="40" height="40" fill="#e0e0e0" style="mix-blend-mode:multiply"/></g></svg>"##;
const OPACITY_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><clipPath id="window"><rect x="10" y="10" width="20" height="20"/></clipPath></defs><rect width="40" height="40" fill="#202020"/><g opacity="0.5" clip-path="url(#window)"><rect width="40" height="40" fill="#e0e0e0" style="mix-blend-mode:multiply"/></g></svg>"##;
const FILTER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><filter id="blur"><feGaussianBlur stdDeviation="0"/></filter><clipPath id="window"><rect x="10" y="10" width="20" height="20"/></clipPath></defs><rect width="40" height="40" fill="#202020"/><g filter="url(#blur)" clip-path="url(#window)"><rect width="40" height="40" fill="#e0e0e0" style="mix-blend-mode:multiply"/></g></svg>"##;
const MASK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><mask id="window"><rect width="40" height="40" fill="white"/></mask><clipPath id="clip"><rect x="10" y="10" width="20" height="20"/></clipPath></defs><rect width="40" height="40" fill="#202020"/><g mask="url(#window)" clip-path="url(#clip)"><rect width="40" height="40" fill="#e0e0e0" style="mix-blend-mode:multiply"/></g></svg>"##;

#[test]
fn explicit_isolation_and_source_over_stay_on_existing_resvg_path() -> Result<(), String> {
    for svg in [SOURCE_OVER_SVG, ISOLATED_SVG] {
        super::super::assert_matches_existing_resvg(svg)?;
    }
    Ok(())
}

#[test]
fn isolating_group_features_stay_on_existing_resvg_path() -> Result<(), String> {
    for svg in [OPACITY_SVG, FILTER_SVG, MASK_SVG] {
        super::super::assert_matches_existing_resvg(svg)?;
    }
    Ok(())
}

#[test]
fn text_rasterizer_false_preserves_existing_resvg_pixels() -> Result<(), String> {
    let (tree, mut actual) =
        parse_svg_pixmap_with_bundled_fonts(TEXT_SVG, SVG_CANVAS_SIZE, SVG_CANVAS_SIZE)?;
    let expected = render_existing_svg_with_bundled_fonts(
        TEXT_SVG,
        SVG_CANVAS_SIZE,
        SVG_CANVAS_SIZE,
        tiny_skia::Transform::identity(),
    )?;
    SvgCompositeRenderer::render_with_text(
        &tree,
        tiny_skia::Transform::identity(),
        &mut actual.as_mut(),
        &AuthoredClipInfo::default(),
        Some(&FallbackTextRasterizer),
    )?;
    assert!(
        expected
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] != 0)
    );
    assert_eq!(actual.data(), expected.data());
    Ok(())
}
