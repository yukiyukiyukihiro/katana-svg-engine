use super::{
    ALPHA_CHANNEL, FILTER_FIXTURES, RGBA_CHANNELS, STYLE_SVG, assert_attribute,
    assert_pixels_equal, parse_writer_svg, usvg,
};
use rstest::rstest;
use std::path::Path;

#[test]
fn styled_paths_and_gradient_spread_survive_writer_roundtrip() -> Result<(), String> {
    let original = parse_writer_svg(STYLE_SVG, "writer-style-coverage")?;
    let options = usvg::WriteOptions::default();
    let serialized = original.to_string(&options);
    assert_style_attributes(&serialized)?;
    let parsed = parse_writer_svg(&serialized, "writer-style-coverage")?;
    assert_style_attributes(&parsed.to_string(&options))?;
    let first = assert_pixels_equal(&original, &parsed, "writer-style-coverage")?;
    assert!(
        first
            .data()
            .as_chunks::<RGBA_CHANNELS>()
            .0
            .iter()
            .any(|pixel| pixel[ALPHA_CHANNEL] != 0)
    );
    Ok(())
}

#[test]
fn clip_fill_mask_and_stroke_boundaries_survive_writer_roundtrip() -> Result<(), String> {
    let input = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40">
      <defs>
        <clipPath id="inner"><path d="M2 2 H30 V30 H2 Z" clip-rule="evenodd"/></clipPath>
        <mask id="alpha" mask-type="alpha" maskUnits="userSpaceOnUse" x="0" y="0" width="40" height="40">
          <rect width="40" height="40" fill="white"/>
        </mask>
        <mask id="outer" mask="url(#alpha)" maskUnits="userSpaceOnUse" x="0" y="0" width="40" height="40">
          <rect width="40" height="40" fill="white"/>
        </mask>
      </defs>
      <path d="M2 2 H30 V30 H2 Z M8 8 V24 H24 V8 Z" fill-rule="evenodd"
        clip-path="url(#inner)" mask="url(#outer)" stroke="black"
        stroke-miterlimit="7" stroke-linejoin="miter-clip"/>
    </svg>"##;
    let original = parse_writer_svg(input, "writer-clip-mask-stroke-boundaries")?;
    let options = usvg::WriteOptions::default();
    let serialized = original.to_string(&options);
    assert_boundary_attributes(&serialized)?;
    let parsed = parse_writer_svg(&serialized, "writer-clip-mask-stroke-boundaries")?;
    assert_boundary_attributes(&parsed.to_string(&options))?;
    assert_pixels_equal(&original, &parsed, "clip-mask-stroke boundaries")?;
    Ok(())
}

fn assert_boundary_attributes(svg: &str) -> Result<(), String> {
    for (element, name, value) in [
        ("path", "fill-rule", "evenodd"),
        ("path", "clip-rule", "evenodd"),
        ("mask", "mask-type", "alpha"),
        ("mask", "mask", "url(#alpha)"),
        ("path", "stroke-miterlimit", "7"),
        ("path", "stroke-linejoin", "miter-clip"),
    ] {
        assert_attribute(svg, element, name, value)?;
    }
    Ok(())
}

fn assert_style_attributes(svg: &str) -> Result<(), String> {
    for (element, name, value) in [
        ("linearGradient", "spreadMethod", "reflect"),
        ("linearGradient", "spreadMethod", "repeat"),
        ("path", "fill-opacity", "0.5"),
        ("path", "stroke-opacity", "0.5"),
        ("path", "stroke-linecap", "round"),
        ("path", "stroke-linecap", "square"),
        ("path", "stroke-linejoin", "bevel"),
        ("path", "stroke-linejoin", "round"),
        ("path", "stroke-dashoffset", "1"),
        ("path", "paint-order", "stroke"),
    ] {
        assert_attribute(svg, element, name, value)?;
    }
    Ok(())
}

#[rstest]
#[case("dominant-baseline", "middle")]
#[case("dominant-baseline", "central")]
#[case("dominant-baseline", "hanging")]
#[case("dominant-baseline", "mathematical")]
#[case("alignment-baseline", "baseline")]
#[case("alignment-baseline", "before-edge")]
#[case("alignment-baseline", "after-edge")]
#[case("alignment-baseline", "ideographic")]
#[case("alignment-baseline", "alphabetic")]
fn preserved_text_baselines_survive_writer_roundtrip(
    #[case] attribute: &str,
    #[case] value: &str,
) -> Result<(), String> {
    let input = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="60"><text x="12" y="32" font-family="Noto Sans" font-size="18" {attribute}="{value}">Baseline</text></svg>"#
    );
    let original = parse_writer_svg(&input, "writer-text-baseline")?;
    let options = usvg::WriteOptions {
        preserve_text: true,
        ..usvg::WriteOptions::default()
    };
    let serialized = original.to_string(&options);
    assert_attribute(&serialized, "tspan", attribute, value)?;
    let parsed = parse_writer_svg(&serialized, "writer-text-baseline")?;
    assert_pixels_equal(&original, &parsed, "text first write")?;
    let again = parsed.to_string(&options);
    assert_attribute(&again, "tspan", attribute, value)?;
    let reparsed = parse_writer_svg(&again, "writer-text-baseline")?;
    assert_pixels_equal(&parsed, &reparsed, "text second write")?;
    Ok(())
}

#[rstest]
#[case("feComposite/operator=over", "feComposite", "operator", "over")]
#[case("feComposite/operator=in", "feComposite", "operator", "in")]
#[case("feComposite/operator=out", "feComposite", "operator", "out")]
#[case("feComposite/operator=atop", "feComposite", "operator", "atop")]
#[case("feComposite/operator=xor", "feComposite", "operator", "xor")]
#[case("feComposite/operator=lighter", "feComposite", "operator", "lighter")]
#[case("feColorMatrix/type=matrix", "feColorMatrix", "type", "matrix")]
#[case("feColorMatrix/type=saturate", "feColorMatrix", "type", "saturate")]
#[case("feColorMatrix/type=hueRotate", "feColorMatrix", "type", "hueRotate")]
#[case(
    "feConvolveMatrix/edgeMode=none",
    "feConvolveMatrix",
    "edgeMode",
    "none"
)]
#[case(
    "feConvolveMatrix/edgeMode=wrap",
    "feConvolveMatrix",
    "edgeMode",
    "wrap"
)]
#[case(
    "feConvolveMatrix/preserveAlpha=true",
    "feConvolveMatrix",
    "preserveAlpha",
    "true"
)]
#[case(
    "feTurbulence/type=fractalNoise",
    "feTurbulence",
    "type",
    "fractalNoise"
)]
#[case(
    "feTurbulence/stitchTiles=stitch",
    "feTurbulence",
    "stitchTiles",
    "stitch"
)]
fn upstream_filter_variants_preserve_attributes_and_pixels(
    #[case] fixture: &str,
    #[case] element: &str,
    #[case] attribute: &str,
    #[case] value: &str,
) -> Result<(), String> {
    let source = std::fs::read_to_string(Path::new(FILTER_FIXTURES).join(format!("{fixture}.svg")))
        .map_err(|error| error.to_string())?;
    let tree = parse_writer_svg(&source, fixture)?;
    assert!(!tree.filters().is_empty(), "{fixture}: missing filter");
    let options = usvg::WriteOptions::default();
    let serialized = tree.to_string(&options);
    assert_attribute(&serialized, element, attribute, value)?;
    let parsed = parse_writer_svg(&serialized, fixture)?;
    assert_pixels_equal(&tree, &parsed, fixture)?;
    let serialized_again = parsed.to_string(&options);
    assert_attribute(&serialized_again, element, attribute, value)?;
    let reparsed = parse_writer_svg(&serialized_again, fixture)?;
    assert_eq!(
        parsed.filters().len(),
        reparsed.filters().len(),
        "{fixture}"
    );
    assert_pixels_equal(&parsed, &reparsed, fixture)?;
    Ok(())
}
