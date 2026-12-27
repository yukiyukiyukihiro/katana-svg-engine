use super::{
    ALPHA_CHANNEL, IMAGE_FIXTURE, INTERNAL_IMAGE_ID, PNG_SAMPLES, RGBA_CHANNELS,
    assert_embedded_svg, assert_idless_png_image, assert_png_image, assert_rgba_pixel,
    assert_roundtrip_pixels, find_image_node_mut, image_node,
    image_roundtrip_test_support::{
        RasterFormat, assert_embedded_raster_roundtrip, raster_mode_outputs,
    },
    inline_png_svg, parse_writer_svg, render_tree, usvg, writer_options,
};
use rstest::rstest;

#[test]
fn embedded_svg_image_preserves_kind_size_and_pixel_through_writer() -> Result<(), String> {
    let input = std::fs::read_to_string(IMAGE_FIXTURE).map_err(|error| error.to_string())?;
    let original = parse_writer_svg(&input, "embedded-svg-image")?;
    assert_embedded_svg(&original)?;
    let output = original.to_string(&writer_options("embedded-svg-image"));
    assert!(output.contains("data:image/svg+xml;base64"));
    let reparsed = parse_writer_svg(&output, "embedded-svg-image-roundtrip")?;
    assert_embedded_svg(&reparsed)?;
    assert_roundtrip_pixels(&original, &reparsed, (60, 11), (255, 153, 0, 255))
}

#[test]
fn inline_rgba_png_decodes_places_and_roundtrips() -> Result<(), String> {
    let input = inline_png_svg()?;
    let original = parse_writer_svg(&input, "inline-rgba-png")?;
    assert_png_image(&original)?;
    let output = original.to_string(&writer_options("inline-rgba-png"));
    assert!(output.contains("data:image/png;base64"));
    let reparsed = parse_writer_svg(&output, "inline-rgba-png-roundtrip")?;
    assert_png_image(&reparsed)?;
    let before = render_tree(&original)?;
    let after = render_tree(&reparsed)?;
    assert_eq!(before.data(), after.data(), "roundtrip pixels");
    for pixmap in [&before, &after] {
        for (point, expected) in PNG_SAMPLES {
            assert_rgba_pixel(pixmap, point, expected)?;
        }
        assert_rgba_pixel(pixmap, (0, 0), (0, 0, 0, 0))?;
    }
    Ok(())
}

#[test]
fn idless_inline_png_roundtrips_without_synthesizing_an_id() -> Result<(), String> {
    let input = inline_png_svg()?.replace(" id=\"rgba\"", "");
    let original = parse_writer_svg(&input, "idless-inline-png")?;
    assert_idless_png_image(&original)?;
    let serialized = original.to_string(&writer_options("idless-inline-png"));
    assert!(serialized.contains("data:image/png;base64"));
    assert!(!serialized.contains("<image id="));
    let reparsed = parse_writer_svg(&serialized, "idless-inline-png-roundtrip")?;
    assert_idless_png_image(&reparsed)?;
    assert_roundtrip_pixels(&original, &reparsed, (1, 1), (255, 0, 0, 255))
}

#[test]
fn internal_image_id_is_written_and_roundtrips_with_png() -> Result<(), String> {
    let mut original = parse_writer_svg(&inline_png_svg()?, "internal-image-id")?;
    assert!(original.node_by_id(INTERNAL_IMAGE_ID).is_none());
    let image = find_image_node_mut(&mut original.root).ok_or("PNG image missing")?;
    assert!(image.id.is_empty());
    let usvg::ImageKind::PNG(bytes) = image.kind() else {
        return Err("fixture image is not PNG".to_owned());
    };
    let png = bytes.as_ref().clone();
    image.id = INTERNAL_IMAGE_ID.to_owned();
    let serialized = original.to_string(&writer_options("internal-image-id"));
    assert_serialized_image_id(&serialized)?;
    let reparsed = parse_writer_svg(&serialized, "internal-image-id-roundtrip")?;
    let image = image_node(&reparsed, INTERNAL_IMAGE_ID)?;
    let usvg::ImageKind::PNG(bytes) = image.kind() else {
        return Err("roundtrip image is not PNG".to_owned());
    };
    assert_eq!(bytes.as_slice(), png);
    assert_roundtrip_pixels(&original, &reparsed, (1, 1), (255, 0, 0, 255))
}

fn assert_serialized_image_id(serialized: &str) -> Result<(), String> {
    let document =
        usvg::roxmltree::Document::parse(serialized).map_err(|error| error.to_string())?;
    let image = document
        .descendants()
        .find(|node| node.has_tag_name("image"))
        .ok_or("serialized image missing")?;
    assert_eq!(image.attribute("id"), Some(INTERNAL_IMAGE_ID));
    let href = image
        .attribute(("http://www.w3.org/1999/xlink", "href"))
        .ok_or("serialized image href missing")?;
    assert!(href.starts_with("data:image/png;base64,"));
    Ok(())
}

#[rstest]
#[case("embedded-jpeg-as-image-jpg.svg", RasterFormat::Jpeg)]
#[case("embedded-gif.svg", RasterFormat::Gif)]
#[case("embedded-webp.svg", RasterFormat::Webp)]
fn embedded_raster_decodes_and_roundtrips_through_writer(
    #[case] fixture_name: &str,
    #[case] format: RasterFormat,
) -> Result<(), String> {
    assert_embedded_raster_roundtrip(fixture_name, format)
}

#[test]
fn embedded_raster_roundtrip_rejects_missing_fixture() {
    const MISSING: &str = "nonexistent-raster-roundtrip-fixture.svg";
    let result = assert_embedded_raster_roundtrip(MISSING, RasterFormat::Jpeg);
    assert!(
        result.is_err_and(|error| error.starts_with("failed reading ") && error.contains(MISSING))
    );
}

#[test]
fn hidden_embedded_image_does_not_paint() -> Result<(), String> {
    let input = inline_png_svg()?.replace(
        "<image id=\"rgba\"",
        "<image id=\"rgba\" visibility=\"hidden\"",
    );
    let tree = parse_writer_svg(&input, "hidden-inline-image")?;
    assert!(!image_node(&tree, "rgba")?.is_visible());
    let serialized = tree.to_string(&writer_options("hidden-inline-image"));
    assert!(serialized.contains("visibility=\"hidden\""));
    let reparsed = parse_writer_svg(&serialized, "hidden-inline-image-roundtrip")?;
    assert!(!image_node(&reparsed, "rgba")?.is_visible());

    let rendered = render_tree(&reparsed)?;
    assert!(
        rendered
            .data()
            .as_chunks::<RGBA_CHANNELS>()
            .0
            .iter()
            .all(|pixel| pixel[ALPHA_CHANNEL] == 0),
        "hidden image must leave the target transparent"
    );
    Ok(())
}

#[test]
fn raster_image_rendering_modes_select_the_expected_filter_groups() -> Result<(), String> {
    let output = raster_mode_outputs()?;
    assert!(
        output[0] == output[3],
        "quality modes use bicubic filtering"
    );
    assert!(
        output[1] == output[4],
        "speed and crisp-edge modes use nearest filtering"
    );
    assert!(
        output[1] == output[5],
        "pixelated mode uses nearest filtering"
    );
    assert!(
        output[1] != output[2],
        "nearest and smooth filtering differ when enlarged"
    );
    Ok(())
}
