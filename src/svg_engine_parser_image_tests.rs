use super::{resvg, usvg};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use rstest::rstest;
use std::{error::Error, path::Path, sync::Arc};
use tiny_skia::{Pixmap, Transform};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const RESOURCES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/resources"
);
const SVG_IMAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect width="2" height="1" fill="red"/></svg>"#;
const VIEWPORT: u32 = 4;
const OPAQUE_RGB: [u8; 3] = [20, 100, 200];
const OPAQUE_RGB_WIDE: [u8; 6] = [20, 100, 200, 20, 100, 200];
const SINGLE_PIXEL: (u32, u32) = (1, 1);
const WIDE_PIXELS: (u32, u32) = (2, 1);
const BLUE_SAMPLE: (u32, u32) = (3, 1);
const BLUE_RGBA: (u8, u8, u8, u8) = (0, 0, 255, 255);

#[path = "svg_engine_parser_image_resolver_tests.rs"]
mod image_resolver_tests;

#[derive(Clone, Copy, Debug)]
enum Format {
    Png,
    Gif,
    Jpeg,
    Webp,
    Svg,
}
fn matches_format(kind: &usvg::ImageKind, format: Format) -> bool {
    matches!(
        (kind, format),
        (usvg::ImageKind::PNG(_), Format::Png)
            | (usvg::ImageKind::GIF(_), Format::Gif)
            | (usvg::ImageKind::JPEG(_), Format::Jpeg)
            | (usvg::ImageKind::WEBP(_), Format::Webp)
            | (usvg::ImageKind::SVG(_), Format::Svg)
    )
}

fn assert_png_image(tree: &usvg::Tree) -> TestResult {
    const PNG_SIZE: f32 = 2.0;
    let valid = tree.node_by_id("valid").ok_or("valid PNG missing")?;
    assert!(matches!(valid, usvg::Node::Group(group) if
        matches!(group.children(), [usvg::Node::Image(image)] if matches_format(image.kind(), Format::Png))
    ));
    let bounds = valid.abs_bounding_box();
    assert_eq!((bounds.width(), bounds.height()), (PNG_SIZE, PNG_SIZE));
    Ok(())
}
fn assert_render_matches_with_blue_sibling(tree: &usvg::Tree, expected: &usvg::Tree) -> TestResult {
    let actual = render_test_image(tree)?;
    assert_eq!(actual.data(), render_test_image(expected)?.data());
    assert_blue_sibling(&actual)
}

fn assert_blue_sibling(image: &Pixmap) -> TestResult {
    let blue = image
        .pixel(BLUE_SAMPLE.0, BLUE_SAMPLE.1)
        .ok_or("sibling sample missing")?;
    assert_eq!(
        (blue.red(), blue.green(), blue.blue(), blue.alpha()),
        BLUE_RGBA
    );
    Ok(())
}

#[test]
fn unsupported_bmp_is_not_mistaken_for_svg() -> TestResult {
    const BMP: &str =
        "Qk06AAAAAAAAADYAAAAoAAAAAQAAAAEAAAABABgAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAD/AA==";
    let data = STANDARD.decode(BMP)?;
    assert!(matches!(
        imagesize::image_type(&data),
        Ok(imagesize::ImageType::Bmp)
    ));
    let source = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='4' height='4'><image id='unsupported' width='1' height='1' href='data:text/plain;base64,{BMP}'/><rect id='control' width='1' height='1'/></svg>"
    );
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())?;
    assert!(tree.node_by_id("unsupported").is_none());
    assert!(tree.node_by_id("control").is_some());
    Ok(())
}

#[test]
fn image_without_href_preserves_png_and_visible_sibling() -> TestResult {
    const MISSING: &str = "<image id='missing' width='2' height='2'/>";
    let png = STANDARD.encode(std::fs::read(Path::new(RESOURCES).join("image.png"))?);
    let source = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='4' height='4'>{MISSING}<image id='valid' width='2' height='2' href='data:image/png;base64,{png}'/><rect id='sibling' x='2' width='2' height='4' fill='blue'/></svg>"
    );
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())?;
    let expected = usvg::Tree::from_str(&source.replace(MISSING, ""), &usvg::Options::default())?;
    assert!(tree.node_by_id("missing").is_none());
    assert_png_image(&tree)?;
    assert!(tree.node_by_id("sibling").is_some());
    assert_render_matches_with_blue_sibling(&tree, &expected)
}

fn render_test_image(tree: &usvg::Tree) -> TestResult<Pixmap> {
    let mut pixmap = Pixmap::new(VIEWPORT, VIEWPORT).ok_or("pixmap unavailable")?;
    resvg::render(tree, Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap)
}

#[rstest]
#[case::png("image.png", Format::Png)]
#[case::gif("image.gif", Format::Gif)]
#[case::jpeg("image.jpg", Format::Jpeg)]
#[case::webp("image.webp", Format::Webp)]
fn plain_text_data_resolver_sniffs_real_raster_magic(
    #[case] file: &str,
    #[case] expected: Format,
) -> TestResult {
    let bytes = std::fs::read(Path::new(RESOURCES).join(file))?;
    let resolver = usvg::ImageHrefResolver::default_data_resolver();
    let kind = resolver("text/plain", Arc::new(bytes), &usvg::Options::default())
        .ok_or("image magic was not recognised")?;
    assert!(matches_format(&kind, expected));
    Ok(())
}

#[rstest]
#[case::png("image.png", Format::Png)]
#[case::gif("image.gif", Format::Gif)]
#[case::jpeg("image.jpg", Format::Jpeg)]
#[case::webp("image.webp", Format::Webp)]
fn string_resolver_loads_real_images_from_resource_directory(
    #[case] file: &str,
    #[case] expected: Format,
) -> TestResult {
    let options = usvg::Options {
        resources_dir: Some(Path::new(RESOURCES).to_path_buf()),
        ..Default::default()
    };
    let resolver = usvg::ImageHrefResolver::default_string_resolver();
    let kind = resolver(file, &options).ok_or("file was not resolved")?;
    assert!(matches_format(&kind, expected));
    Ok(())
}
