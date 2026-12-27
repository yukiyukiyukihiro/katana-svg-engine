use super::{
    EMPTY_RADIAL_FALLBACK_COLOR, GRADIENT_FALLBACK_COLOR, LINEAR_END_SAMPLE_X,
    LINEAR_RADIAL_PATTERN_SVG, LINEAR_START_SAMPLE_X, PAINT_SAMPLE_Y, PATTERN_FIRST_SAMPLE_X,
    PATTERN_NEXT_SAMPLE_X, PATTERN_SAMPLE_Y, PATTERN_WITHOUT_LINK_SVG, PATTERN_WRONG_TYPE_LINK_SVG,
    RADIAL_CENTER_SAMPLE_X, RADIAL_EDGE_SAMPLE_X, assert_solid_fill_color, parse_with_languages,
    pixel, rendered_svg, usvg,
};

#[test]
fn pattern_with_wrong_type_href_keeps_its_own_children() -> Result<(), String> {
    let linked = rendered_svg(PATTERN_WRONG_TYPE_LINK_SVG)?;
    let control = rendered_svg(PATTERN_WITHOUT_LINK_SVG)?;
    assert!(control.iter().any(|channel| *channel != 0));
    assert_eq!(linked, control);
    Ok(())
}

#[test]
fn gradient_child_fallback_and_zero_bbox_paints_are_explicit() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8">
      <defs>
        <linearGradient id="one"><title>metadata</title><stop stop-color="#123456"/><stop offset="1" stop-color="#654321"/></linearGradient>
        <linearGradient id="empty-linear"/><radialGradient id="empty-radial"/>
        <pattern id="pattern" width="0.5" height="0.5"><rect width="1" height="1" fill="red"/></pattern>
      </defs>
      <rect id="linear-fallback" width="2" height="8" fill="url(#empty-linear) #123456"/>
      <rect id="radial-fallback" x="2" width="2" height="8" fill="url(#empty-radial) #abcdef"/>
      <path id="gradient-line" d="M5 1L5 7" fill="url(#one)"/>
      <path id="pattern-line" d="M7 1L7 7" fill="url(#pattern)"/>
    </svg>"##;
    let tree = parse_with_languages(source, &[])?;
    assert_solid_fill_color(&tree, "linear-fallback", GRADIENT_FALLBACK_COLOR)?;
    assert_solid_fill_color(&tree, "radial-fallback", EMPTY_RADIAL_FALLBACK_COLOR)?;
    for id in ["gradient-line", "pattern-line"] {
        let Some(usvg::Node::Path(path)) = tree.node_by_id(id) else {
            return Err(format!("zero-width shape {id} missing"));
        };
        assert!(path.fill().is_none(), "paint on zero-width shape {id}");
    }
    Ok(())
}

#[test]
fn linear_radial_and_pattern_fills_keep_their_paint_kinds() -> Result<(), String> {
    let tree = parse_with_languages(LINEAR_RADIAL_PATTERN_SVG, &[])?;
    for (id, kind) in [
        ("linear-shape", "linear"),
        ("radial-shape", "radial"),
        ("pattern-shape", "pattern"),
    ] {
        assert_paint_kind(&tree, id, kind)?;
    }
    Ok(())
}

fn assert_paint_kind(tree: &usvg::Tree, id: &str, kind: &str) -> Result<(), String> {
    let Some(usvg::Node::Path(path)) = tree.node_by_id(id) else {
        return Err(format!("paint source shape {id} missing"));
    };
    let paint = path
        .fill()
        .ok_or_else(|| format!("fill missing for {id}"))?
        .paint();
    let matches = match kind {
        "linear" => matches!(paint, usvg::Paint::LinearGradient(_)),
        "radial" => matches!(paint, usvg::Paint::RadialGradient(_)),
        "pattern" => matches!(paint, usvg::Paint::Pattern(_)),
        _ => false,
    };
    assert!(matches, "unexpected paint kind for {id}");
    Ok(())
}

#[test]
fn linear_radial_and_pattern_fills_produce_expected_pixels() -> Result<(), String> {
    let pixels = rendered_svg(LINEAR_RADIAL_PATTERN_SVG)?;
    assert!(
        pixel(&pixels, LINEAR_START_SAMPLE_X, PAINT_SAMPLE_Y)?[0]
            > pixel(&pixels, LINEAR_START_SAMPLE_X, PAINT_SAMPLE_Y)?[2]
    );
    assert!(
        pixel(&pixels, LINEAR_END_SAMPLE_X, PAINT_SAMPLE_Y)?[2]
            > pixel(&pixels, LINEAR_END_SAMPLE_X, PAINT_SAMPLE_Y)?[0]
    );
    assert!(
        pixel(&pixels, RADIAL_CENTER_SAMPLE_X, PAINT_SAMPLE_Y)?[0]
            > pixel(&pixels, RADIAL_CENTER_SAMPLE_X, PAINT_SAMPLE_Y)?[2]
    );
    assert!(
        pixel(&pixels, RADIAL_EDGE_SAMPLE_X, PAINT_SAMPLE_Y)?[2]
            > pixel(&pixels, RADIAL_EDGE_SAMPLE_X, PAINT_SAMPLE_Y)?[0]
    );
    assert_pattern_pixels(&pixels)
}

fn assert_pattern_pixels(pixels: &[u8]) -> Result<(), String> {
    let first = pixel(pixels, PATTERN_FIRST_SAMPLE_X, PATTERN_SAMPLE_Y)?;
    let next = pixel(pixels, PATTERN_NEXT_SAMPLE_X, PATTERN_SAMPLE_Y)?;
    assert_ne!(first, next);
    assert!((first[1] > 0 && first[3] > 0) || (next[1] > 0 && next[3] > 0));
    Ok(())
}
