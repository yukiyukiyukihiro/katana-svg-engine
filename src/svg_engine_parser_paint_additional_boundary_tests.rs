use super::super::{center_pixel, sample_path, usvg};
use super::{
    GRADIENT_FALLBACK_COLOR, VIEWPORT, assert_solid_fill_color, parse_with_languages, pixel,
    rendered_svg,
};

const GREEN_PIXEL: [u8; 4] = [0, 255, 0, 255];
const TRANSPARENT_PIXEL: [u8; 4] = [0, 0, 0, 0];
const FIRST_GAP_X: usize = 2;
const REPEATED_TILE_X: usize = 4;
const CENTER_SAMPLE: usize = VIEWPORT as usize / 2;
const PATTERN_FIXTURE_SIZE: u32 = 64;

#[path = "svg_engine_parser_paint_server_reference_tests.rs"]
mod paint_server_reference_tests;

const MIXED_UNITS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="objectBoundingBox" width="4" height="4"><rect width="0.25" height="1" fill="#00ff00"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##;
const USER_UNITS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="userSpaceOnUse" width="4" height="4"><rect width="2" height="8" fill="#00ff00"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##;
const FRACTIONAL_PATTERN_PHASE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="userSpaceOnUse" width="11.5" height="8"><rect width="8" height="8" fill="#00ff00"/></pattern></defs><rect width="64" height="64" fill="url(#p)"/></svg>"##;
const FRACTIONAL_ROTATED_PATTERN_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="userSpaceOnUse" width="11.5" height="11.5" patternTransform="rotate(45)"><rect width="2" height="11.5" fill="#00ff00"/></pattern></defs><rect width="64" height="64" fill="url(#p)"/></svg>"##;
const FRACTIONAL_ROTATED_PATTERN_EQUIVALENT_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="userSpaceOnUse" width="23" height="23" patternTransform="rotate(45) scale(0.5)"><rect width="4" height="23" fill="#00ff00"/></pattern></defs><rect width="64" height="64" fill="url(#p)"/></svg>"##;
const INTEGER_ROTATED_PATTERN_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="userSpaceOnUse" width="12" height="12" patternTransform="rotate(45)"><rect width="2" height="12" fill="#00ff00"/></pattern></defs><rect width="64" height="64" fill="url(#p)"/></svg>"##;
const INTEGER_ROTATED_PATTERN_EQUIVALENT_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><defs><pattern id="p" patternUnits="userSpaceOnUse" patternContentUnits="userSpaceOnUse" width="24" height="24" patternTransform="rotate(45) scale(0.5)"><rect width="4" height="24" fill="#00ff00"/></pattern></defs><rect width="64" height="64" fill="url(#p)"/></svg>"##;

#[test]
fn mixed_gradient_chain_inherits_shared_attributes_but_stops_coordinate_lookup()
-> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8">
      <defs><linearGradient id="base" x1="2" gradientUnits="userSpaceOnUse" spreadMethod="reflect">
      <stop stop-color="blue"/><stop offset="1" stop-color="red"/></linearGradient>
      <radialGradient id="bridge" href="#base"/>
      <linearGradient id="alias" href="#bridge" x2="8"/></defs>
      <rect id="sample" width="8" height="8" fill="url(#alias)"/></svg>"##;
    let tree = parse_with_languages(source, &[])?;
    let fill = sample_path(&tree)?.fill().ok_or("gradient fill missing")?;
    let usvg::Paint::LinearGradient(gradient) = fill.paint() else {
        return Err("linked fill is not a linear gradient".to_owned());
    };
    assert_eq!(gradient.x1(), 0.0);
    assert_eq!(gradient.x2(), 8.0);
    assert!(gradient.transform().is_identity());
    assert_eq!(gradient.spread_method(), usvg::SpreadMethod::Reflect);
    assert_eq!(gradient.stops().len(), 2);
    Ok(())
}
#[test]
fn singular_gradient_leaves_underlying_paint_visible() -> Result<(), String> {
    for gradient in ["linearGradient", "radialGradient"] {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8">
            <defs><{gradient} id="paint" gradientTransform="matrix(1 1 1 1 0 0)">
            <stop stop-color="red"/><stop offset="1" stop-color="white"/>
            </{gradient}></defs><rect width="8" height="8" fill="#00ff00"/>
            <rect width="8" height="8" fill="url(#paint)"/></svg>"##
        );
        let control = source.replace("matrix(1 1 1 1 0 0)", "matrix(1 0 0 1 0 0)");
        assert_eq!(center_pixel(&source, &[])?, GREEN_PIXEL, "{gradient}");
        assert_ne!(center_pixel(&control, &[])?, GREEN_PIXEL, "{gradient}");
    }
    Ok(())
}

#[test]
fn user_space_tiles_keep_size_when_content_uses_object_bbox() -> Result<(), String> {
    let mixed = rendered_svg(MIXED_UNITS)?;
    let control = rendered_svg(USER_UNITS)?;
    assert_eq!(mixed, control);
    assert_eq!(pixel(&mixed, 0, 0)?, GREEN_PIXEL);
    assert_eq!(pixel(&mixed, FIRST_GAP_X, 0)?, TRANSPARENT_PIXEL);
    assert_eq!(pixel(&mixed, REPEATED_TILE_X, 0)?, GREEN_PIXEL);
    Ok(())
}

#[test]
fn fractional_pattern_period_does_not_accumulate_rounding_phase() -> Result<(), String> {
    let rendered = render_pattern_fixture(FRACTIONAL_PATTERN_PHASE_SVG)?;
    let first = rendered.pixel(47, 1).ok_or("missing period sample")?;
    let gap = rendered.pixel(56, 1).ok_or("missing gap sample")?;
    assert_eq!(first.alpha(), 255);
    assert_eq!(first.green(), 255);
    assert_eq!(gap.alpha(), 0);
    Ok(())
}

#[test]
fn fractional_rotated_pattern_preserves_its_user_space_period() -> Result<(), String> {
    let actual = render_pattern_fixture(FRACTIONAL_ROTATED_PATTERN_SVG)?;
    let expected = render_pattern_fixture(FRACTIONAL_ROTATED_PATTERN_EQUIVALENT_SVG)?;
    assert_eq!(actual.data(), expected.data());
    Ok(())
}

#[test]
fn integer_rotated_pattern_preserves_its_user_space_period() -> Result<(), String> {
    let actual = render_pattern_fixture(INTEGER_ROTATED_PATTERN_SVG)?;
    let expected = render_pattern_fixture(INTEGER_ROTATED_PATTERN_EQUIVALENT_SVG)?;
    assert_eq!(actual.data(), expected.data());
    Ok(())
}

fn render_pattern_fixture(source: &str) -> Result<tiny_skia::Pixmap, String> {
    let tree = parse_with_languages(source, &[])?;
    let mut pixmap = tiny_skia::Pixmap::new(PATTERN_FIXTURE_SIZE, PATTERN_FIXTURE_SIZE)
        .ok_or("pixmap unavailable")?;
    crate::svg_engine::resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap)
}
