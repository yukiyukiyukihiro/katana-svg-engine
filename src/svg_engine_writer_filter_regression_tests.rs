use super::usvg;
use super::{
    parse_writer_svg, render_tree,
    writer_coverage_tests::{assert_attribute, assert_pixels_equal},
    writer_options,
};

#[path = "svg_engine_writer_filter_nested_mask_image_tests.rs"]
mod nested_mask_image_tests;

#[path = "svg_engine_writer_lighting_input_tests.rs"]
mod lighting_input_tests;

const FILTER_FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/tests/filters"
);
const INTERIOR_START: u32 = 30;
const INTERIOR_END: u32 = 170;
const LINKED_IMAGE_CENTER: u32 = 20;
const OPAQUE_CHANNEL: u8 = 255;

#[path = "svg_engine_writer_filter_cases_tests.rs"]
mod filter_cases;
#[path = "svg_engine_writer_filter_image_cases_tests.rs"]
mod filter_image_cases;

fn assert_filter_subregion(svg: &str) -> Result<(), String> {
    for (attribute, value) in [
        ("in", "SourceAlpha"),
        ("x", "11"),
        ("y", "12"),
        ("width", "13"),
        ("height", "14"),
    ] {
        assert_attribute(svg, "feOffset", attribute, value)?;
    }
    Ok(())
}
fn assert_image_reference(tree: &super::usvg::Tree, serialized: &str) -> Result<(), String> {
    for primitive in tree.filters().iter().flat_map(|filter| filter.primitives()) {
        if let super::usvg::filter::Kind::Image(image) = primitive.kind() {
            let child = image
                .root()
                .children()
                .first()
                .ok_or("empty feImage root")?;
            let id = child.id();
            assert!(!id.is_empty(), "feImage target lacks an ID");
            assert!(serialized.contains(&format!("xlink:href=\"#{id}\"")));
            assert!(serialized.contains(&format!("id=\"{id}\"")));
            return Ok(());
        }
    }
    Err("feImage primitive missing".into())
}

fn assert_filter_structure(
    original: &super::usvg::Tree,
    parsed: &super::usvg::Tree,
    fixture: &str,
) {
    assert_eq!(original.size(), parsed.size(), "{fixture}: viewport");
    assert_eq!(
        original.filters().len(),
        parsed.filters().len(),
        "{fixture}: filters"
    );
    for (before, after) in original.filters().iter().zip(parsed.filters()) {
        assert_eq!(
            before.primitives().len(),
            after.primitives().len(),
            "{fixture}: primitives"
        );
    }
}

fn assert_rendered_pixels(
    parsed: &super::usvg::Tree,
    reparsed: &super::usvg::Tree,
    fixture: &str,
) -> Result<(), String> {
    let first = render_tree(parsed)?;
    let second = render_tree(reparsed)?;
    assert_eq!(first.data(), second.data(), "{fixture}: roundtrip pixels");
    assert!(
        (INTERIOR_START..INTERIOR_END).any(|y| (INTERIOR_START..INTERIOR_END)
            .any(|x| first.pixel(x, y).is_some_and(|pixel| pixel.alpha() != 0))),
        "{fixture}: empty interior"
    );
    Ok(())
}
