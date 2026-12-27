use super::{
    ALPHA_CHANNEL, RGBA_CHANNELS, assert_rgba_pixel, parse_writer_svg, render_tree, usvg,
    writer_options,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::ImageEncoder;
#[path = "svg_engine_writer_image_roundtrip_test_support.rs"]
mod image_roundtrip_test_support;

const IMAGE_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/tests/structure/image/embedded-svg.svg"
);
const RGBA_PNG: [u8; 2 * 2 * RGBA_CHANNELS] = [
    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
];
type PngPixelSample = ((u32, u32), (u8, u8, u8, u8));

const PNG_SAMPLES: [PngPixelSample; 4] = [
    ((1, 1), (255, 0, 0, 255)),
    ((2, 1), (0, 255, 0, 255)),
    ((1, 2), (0, 0, 255, 255)),
    ((2, 2), (255, 255, 0, 255)),
];
const INTERNAL_IMAGE_ID: &str = "writer-image-node";

#[path = "svg_engine_writer_image_cases_tests.rs"]
mod image_cases;

fn inline_png_svg() -> Result<String, String> {
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&RGBA_PNG, 2, 2, image::ExtendedColorType::Rgba8)
        .map_err(|error| error.to_string())?;
    let data = STANDARD.encode(bytes);
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4">
          <image id="rgba" x="1" y="1" width="2" height="2"
            href="data:image/png;base64,{data}"/>
        </svg>"#
    ))
}
fn assert_embedded_svg(tree: &usvg::Tree) -> Result<(), String> {
    let image = image_node(tree, "image1")?;
    assert_image_size(image, (100.0, 100.0));
    assert!(matches!(image.kind(), usvg::ImageKind::SVG(_)));
    Ok(())
}

fn assert_png_image(tree: &usvg::Tree) -> Result<(), String> {
    let image = image_node(tree, "rgba")?;
    assert_image_size(image, (2.0, 2.0));
    assert!(matches!(image.kind(), usvg::ImageKind::PNG(_)));
    Ok(())
}

fn assert_idless_png_image(tree: &usvg::Tree) -> Result<(), String> {
    let image = find_image_node(tree.root()).ok_or("image without ID missing")?;
    assert!(image.id().is_empty());
    assert_image_size(image, (2.0, 2.0));
    assert!(matches!(image.kind(), usvg::ImageKind::PNG(_)));
    Ok(())
}

fn image_node<'a>(tree: &'a usvg::Tree, id: &str) -> Result<&'a usvg::Image, String> {
    let node = tree
        .node_by_id(id)
        .ok_or_else(|| format!("image element ID {id} missing"))?;
    assert_eq!(node.id(), id, "image element ID");
    match node {
        usvg::Node::Image(image) => Ok(image.as_ref()),
        usvg::Node::Group(group) => {
            find_image_node(group).ok_or_else(|| format!("image under element {id} missing"))
        }
        _ => Err(format!("element {id} does not contain an image")),
    }
}

fn find_image_node(group: &usvg::Group) -> Option<&usvg::Image> {
    group.children().iter().find_map(|node| match node {
        usvg::Node::Image(image) => Some(image.as_ref()),
        usvg::Node::Group(group) => find_image_node(group),
        _ => None,
    })
}

fn find_image_node_mut(group: &mut usvg::Group) -> Option<&mut usvg::Image> {
    group.children.iter_mut().find_map(|node| match node {
        usvg::Node::Image(image) => Some(image.as_mut()),
        usvg::Node::Group(group) => find_image_node_mut(group),
        _ => None,
    })
}

fn assert_image_size(image: &usvg::Image, size: (f32, f32)) {
    assert_eq!((image.size().width(), image.size().height()), size);
}

fn assert_roundtrip_pixels(
    original: &usvg::Tree,
    reparsed: &usvg::Tree,
    point: (u32, u32),
    expected: (u8, u8, u8, u8),
) -> Result<(), String> {
    let before = render_tree(original)?;
    let after = render_tree(reparsed)?;
    assert_eq!(before.data(), after.data(), "roundtrip pixels");
    assert_rgba_pixel(&before, point, expected)?;
    assert_rgba_pixel(&after, point, expected)
}
