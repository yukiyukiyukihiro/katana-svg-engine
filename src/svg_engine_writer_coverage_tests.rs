use rstest::rstest;

use super::{ALPHA_CHANNEL, RGBA_CHANNELS, parse_writer_svg, render_tree, usvg};

#[path = "svg_engine_writer_linked_gradient_marker_tests.rs"]
mod linked_gradient_marker_tests;

const FILTER_FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/tests/filters"
);
const STYLE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40">
<defs>
  <linearGradient id="reflect" spreadMethod="reflect"><stop stop-color="red"/><stop offset="1" stop-color="blue"/></linearGradient>
  <linearGradient id="repeat" spreadMethod="repeat"><stop stop-color="green"/><stop offset="1" stop-color="white"/></linearGradient>
</defs>
<path d="M4 4 H35 V35 H4 Z" fill="url(#reflect)" fill-opacity="0.5" stroke="black" stroke-opacity="0.5" stroke-width="3" stroke-linecap="round" stroke-linejoin="bevel" stroke-dasharray="4 2" stroke-dashoffset="1" paint-order="stroke fill"/>
<path d="M45 4 H75 V35 H45 Z" fill="url(#repeat)" stroke="black" stroke-width="2" stroke-linecap="square" stroke-linejoin="round"/>
</svg>"##;

#[path = "svg_engine_writer_coverage_cases_tests.rs"]
mod coverage_cases;

pub(super) fn assert_pixels_equal(
    first: &usvg::Tree,
    second: &usvg::Tree,
    case: &str,
) -> Result<tiny_skia::Pixmap, String> {
    let (before, after) = render_pair(first, second)?;
    assert_pixmaps_equal(&before, &after, case);
    Ok(before)
}
pub(super) fn render_pair(
    first: &usvg::Tree,
    second: &usvg::Tree,
) -> Result<(tiny_skia::Pixmap, tiny_skia::Pixmap), String> {
    Ok((render_tree(first)?, render_tree(second)?))
}

pub(super) fn assert_pixmaps_equal(
    before: &tiny_skia::Pixmap,
    after: &tiny_skia::Pixmap,
    case: &str,
) {
    let first_difference = before
        .data()
        .as_chunks::<RGBA_CHANNELS>()
        .0
        .iter()
        .zip(after.data().as_chunks::<RGBA_CHANNELS>().0)
        .position(|(left, right)| left != right);
    assert!(
        before.width() == after.width()
            && before.height() == after.height()
            && before.data() == after.data(),
        "{case}: roundtrip {}x{} vs {}x{}; first differing pixel index {first_difference:?}",
        before.width(),
        before.height(),
        after.width(),
        after.height()
    );
}

pub(super) fn assert_attribute(
    svg: &str,
    element: &str,
    attribute: &str,
    value: &str,
) -> Result<(), String> {
    let document = usvg::roxmltree::Document::parse(svg).map_err(|error| error.to_string())?;
    assert!(
        document
            .descendants()
            .any(|node| node.has_tag_name(element) && node.attribute(attribute) == Some(value)),
        "{element} must retain {attribute}={value}"
    );
    Ok(())
}

#[test]
fn nested_clip_reference_survives_writer_roundtrip() -> Result<(), String> {
    let input = r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20">
      <defs>
        <clipPath id="inner"><rect x="2" y="2" width="12" height="12"/></clipPath>
        <clipPath id="outer" clip-path="url(#inner)"><rect width="18" height="18"/></clipPath>
      </defs>
      <rect width="20" height="20" fill="red" clip-path="url(#outer)"/>
    </svg>"##;
    let original = parse_writer_svg(input, "writer-nested-clip")?;
    let serialized = original.to_string(&usvg::WriteOptions::default());
    assert_attribute(&serialized, "clipPath", "clip-path", "url(#inner)")?;
    let reparsed = parse_writer_svg(&serialized, "writer-nested-clip-roundtrip")?;
    assert_pixels_equal(&original, &reparsed, "nested clip")?;
    Ok(())
}

#[rstest]
#[case::blend(
    "mix-blend-mode:multiply",
    false,
    "mix-blend-mode:multiply;isolation:auto"
)]
#[case::isolation("isolation:isolate", true, "mix-blend-mode:normal;isolation:isolate")]
fn group_blending_survives_writer_roundtrip(
    #[case] style: &str,
    #[case] isolate: bool,
    #[case] expected: &str,
) -> Result<(), String> {
    let input = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="white"/><g id="holder" style="{style}"><rect width="8" height="8" fill="red"/></g></svg>"#
    );
    let original = parse_writer_svg(&input, "writer-group-blending")?;
    let serialized = original.to_string(&usvg::WriteOptions::default());
    assert_attribute(&serialized, "g", "style", expected)?;
    let reparsed = parse_writer_svg(&serialized, "writer-group-blending-roundtrip")?;
    let Some(usvg::Node::Group(group)) = reparsed.node_by_id("holder") else {
        return Err("blending group missing".to_owned());
    };
    assert_eq!(group.isolate(), isolate);
    assert_pixels_equal(&original, &reparsed, "group blending")?;
    Ok(())
}
