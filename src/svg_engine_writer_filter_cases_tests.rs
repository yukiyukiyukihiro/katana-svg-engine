use super::{
    FILTER_FIXTURES, assert_filter_structure, assert_image_reference, assert_rendered_pixels,
    parse_writer_svg, usvg, writer_options,
};
use rstest::rstest;
use std::path::Path;

#[rstest]
#[case(
    "feComponentTransfer/mixed-types",
    "feComponentTransfer",
    "type=\"gamma\""
)]
#[case(
    "feColorMatrix/type=luminanceToAlpha",
    "feColorMatrix",
    "type=\"luminanceToAlpha\""
)]
#[case(
    "feComposite/operator=arithmetic-on-sRGB",
    "feComposite",
    "operator=\"arithmetic\""
)]
#[case("feDropShadow/with-offset", "feDropShadow", "stdDeviation=")]
#[case("feGaussianBlur/simple-case", "feGaussianBlur", "stdDeviation=")]
#[case("feOffset/simple-case", "feOffset", "dx=\"20\"")]
#[case("feBlend/mode=multiply", "feBlend", "mode=\"multiply\"")]
#[case("feFlood/seagreen", "feFlood", "flood-color=")]
#[case("feMerge/color-interpolation-filters=sRGB", "feMerge", "feMergeNode")]
#[case(
    "feDiffuseLighting/multiple-light-sources",
    "feDiffuseLighting",
    "feDistantLight"
)]
#[case("feConvolveMatrix/bias=-0.5", "feConvolveMatrix", "bias=\"-0.5\"")]
#[case("feMorphology/operator=dilate", "feMorphology", "operator=\"dilate\"")]
#[case("feMorphology/fractional-radius", "feMorphology", "operator=\"erode\"")]
#[case(
    "feComponentTransfer/type=identity-on-all",
    "feComponentTransfer",
    "type=\"identity\""
)]
#[case(
    "feMerge/color-interpolation-filters=linearRGB",
    "feMerge",
    "color-interpolation-filters=\"linearRGB\""
)]
#[case(
    "feSpecularLighting/with-feSpotLight",
    "feSpecularLighting",
    "in=\"SourceAlpha\""
)]
#[case(
    "feSpotLight/limitingConeAngle=30",
    "feSpotLight",
    "limitingConeAngle=\"30\""
)]
#[case(
    "feTurbulence/baseFrequency=0.01",
    "feTurbulence",
    "baseFrequency=\"0.01 0.01\""
)]
#[case("feTile/simple-case", "feTile", "feOffset")]
#[case("feImage/embedded-png", "feImage", "data:image/png;base64")]
#[case(
    "feImage/link-on-an-element-with-transform",
    "feImage",
    "xlink:href=\"#"
)]
#[case(
    "feSpecularLighting/with-fePointLight",
    "feSpecularLighting",
    "fePointLight"
)]
#[case(
    "feSpecularLighting/with-feSpotLight-and-specular-and-exponent",
    "feSpecularLighting",
    "feSpotLight"
)]
fn filter_writer_preserves_renderable_semantics(
    #[case] fixture: &str,
    #[case] primitive: &str,
    #[case] attribute: &str,
) -> Result<(), String> {
    let input = std::fs::read_to_string(Path::new(FILTER_FIXTURES).join(format!("{fixture}.svg")))
        .map_err(|error| error.to_string())?;
    let original = parse_writer_svg(&input, fixture)?;
    assert_fixture_filter_input(&original, fixture)?;
    let options = writer_options(fixture);
    let serialized = original.to_string(&options);
    assert_serialized_filter(&serialized, primitive, attribute, fixture);
    let parsed = parse_writer_svg(&serialized, fixture)?;
    assert_filter_structure(&original, &parsed, fixture);
    let serialized_again = parsed.to_string(&options);
    assert_serialized_filter(&serialized_again, primitive, attribute, fixture);
    let reparsed = parse_writer_svg(&serialized_again, fixture)?;
    assert_filter_structure(&parsed, &reparsed, fixture);
    let serialized_third = reparsed.to_string(&options);
    assert_serialized_filter(&serialized_third, primitive, attribute, fixture);
    if primitive == "feImage" {
        assert_image_reference(&original, &serialized)?;
        assert_image_reference(&parsed, &serialized_again)?;
        assert_image_reference(&reparsed, &serialized_third)?;
    }
    if fixture == "feImage/embedded-png" {
        assert_rendered_pixels(&original, &reparsed, fixture)?;
    }
    assert_rendered_pixels(&parsed, &reparsed, fixture)
}

fn assert_fixture_filter_input(tree: &usvg::Tree, fixture: &str) -> Result<(), String> {
    assert!(!tree.filters().is_empty(), "{fixture}: no input filter");
    if fixture == "feSpecularLighting/with-feSpotLight" {
        assert_filter_has_input(tree, &usvg::filter::Input::SourceAlpha, fixture)?;
    }
    Ok(())
}

fn assert_filter_has_input(
    tree: &usvg::Tree,
    input: &usvg::filter::Input,
    fixture: &str,
) -> Result<(), String> {
    if tree
        .filters()
        .iter()
        .flat_map(|filter| filter.primitives())
        .any(|primitive| primitive.kind().has_input(input))
    {
        return Ok(());
    }
    Err(format!("{fixture}: parsed filter input missing"))
}

fn assert_serialized_filter(svg: &str, primitive: &str, attribute: &str, fixture: &str) {
    assert!(svg.contains(&format!("<{primitive}")), "{fixture}");
    assert!(svg.contains(attribute), "{fixture}");
    assert!(svg.contains("url(#"), "{fixture}: missing reference");
}
