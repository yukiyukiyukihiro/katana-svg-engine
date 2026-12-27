use super::normalize_marker_selectors;
use crate::markdown::svg_rasterize::SvgRasterizeOps;

const RGB_CHANNEL_COUNT: usize = 3;
const RGBA_CHANNEL_COUNT: usize = 4;
const ALPHA_CHANNEL_INDEX: usize = 3;

fn marker_svg(selector: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" id="root" width="96" height="64" viewBox="0 0 96 64"><defs><marker id="arrow" markerWidth="12" markerHeight="12" refX="10" refY="0" orient="auto" markerUnits="userSpaceOnUse"><path id="actual-extensionEnd" class="extension" d="M0,-5 L10,0 L0,5 Z"/></marker></defs><style>#root {selector}, #root .extension {{ fill: #ff0000 !important; stroke: #ff0000 !important; stroke-width: 1px; }}</style><path id="root-path" class="connector" d="M12 32 H60" fill="none" stroke="#333333" stroke-width="2" marker-end="url(#arrow)"/></svg>"##
    )
}

fn escaped_id_svg(selector: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16"><style>{selector} {{ fill: #ff0000; }}</style><rect id="actual&amp;end" width="24" height="16" fill="#ffffff"/></svg>"##
    )
}

fn angle_escaped_id_svg(selector: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16"><style>{selector} {{ fill: #ff0000; }}</style><rect id="actual&lt;angle&gt;end" width="24" height="16" fill="#ffffff"/></svg>"##
    )
}

fn assert_public_raster(
    svg: &str,
    expected_width: u32,
    expected_height: u32,
    visible_color: [u8; RGB_CHANNEL_COUNT],
) {
    assert!(
        rendered_pixels(svg).is_some_and(|(width, height, rgba)| {
            width == expected_width && height == expected_height && has_color(&rgba, visible_color)
        }),
        "expected {expected_width}x{expected_height} raster with visible {visible_color:?}: {svg}"
    );
}

fn rect_svg(style: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16"><style>{style}</style><rect id="actual-end" class="extension" width="10" height="16" fill="#ffffff"/><rect id="other-blue" x="12" width="10" height="16" fill="#0000ff"/></svg>"##
    )
}

fn assert_equal_visible_pixels(
    left_svg: &str,
    right_svg: &str,
    visible_color: [u8; RGB_CHANNEL_COUNT],
) {
    let left_normalized = SvgRasterizeOps::preprocess_for_rasterizer(left_svg);
    let right_normalized = SvgRasterizeOps::preprocess_for_rasterizer(right_svg);
    let left_pixels = rendered_pixels(left_svg);
    let right_pixels = rendered_pixels(right_svg);
    let diagnostic = format!(
        "left test SVG:\n{left_svg}\nleft normalized SVG:\n{left_normalized}\nright test SVG:\n{right_svg}\nright normalized SVG:\n{right_normalized}"
    );
    assert_same_dimensions(&left_pixels, &right_pixels, &diagnostic);
    assert_same_rgba(&left_pixels, &right_pixels, &diagnostic);
    assert_visible_color(&left_pixels, visible_color, "left", &diagnostic);
    assert_visible_color(&right_pixels, visible_color, "right", &diagnostic);
}

fn assert_same_dimensions(
    left: &Option<(u32, u32, Vec<u8>)>,
    right: &Option<(u32, u32, Vec<u8>)>,
    diagnostic: &str,
) {
    assert!(
        left.as_ref()
            .zip(right.as_ref())
            .is_some_and(|(left, right)| left.0 == right.0 && left.1 == right.1),
        "raster dimensions differ or rasterization failed; {diagnostic}"
    );
}

fn assert_same_rgba(
    left: &Option<(u32, u32, Vec<u8>)>,
    right: &Option<(u32, u32, Vec<u8>)>,
    diagnostic: &str,
) {
    assert!(
        left.as_ref()
            .zip(right.as_ref())
            .is_some_and(|(left, right)| left.2 == right.2),
        "RGBA buffers differ or rasterization failed; {diagnostic}"
    );
}

fn assert_visible_color(
    pixels: &Option<(u32, u32, Vec<u8>)>,
    color: [u8; RGB_CHANNEL_COUNT],
    side: &str,
    diagnostic: &str,
) {
    assert!(
        pixels
            .as_ref()
            .is_some_and(|(_, _, rgba)| has_color(rgba, color)),
        "expected visible {color:?} color on {side} raster; {diagnostic}"
    );
}

fn rendered_pixels(svg: &str) -> Option<(u32, u32, Vec<u8>)> {
    SvgRasterizeOps::rasterize_svg(svg, 1.0)
        .ok()
        .map(|image| (image.width, image.height, image.rgba))
}

fn has_color(pixels: &[u8], color: [u8; RGB_CHANNEL_COUNT]) -> bool {
    pixels
        .as_chunks::<RGBA_CHANNEL_COUNT>()
        .0
        .iter()
        .any(|pixel| {
            pixel
                .get(..RGB_CHANNEL_COUNT)
                .is_some_and(|channels| channels == color)
                && pixel
                    .get(ALPHA_CHANNEL_INDEX)
                    .is_some_and(|alpha| *alpha > 0)
        })
}

#[path = "svg_rasterize_preprocess_marker_exact_public_tests.rs"]
mod exact_public_tests;

#[path = "svg_rasterize_preprocess_marker_viewport_tests.rs"]
mod viewport_tests;

#[path = "svg_rasterize_preprocess_marker_selector_matching_tests.rs"]
mod selector_matching_tests;
