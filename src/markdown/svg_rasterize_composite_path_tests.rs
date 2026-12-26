use super::super::super::html_glyph::HtmlGlyphRasterizer;
use super::super::{AuthoredClipInfo, SvgCompositeRenderer};
use resvg::usvg;
use tiny_skia::{Pixmap, Transform};

#[path = "svg_rasterize_composite_path_dash_tests.rs"]
mod dash;
#[path = "svg_rasterize_composite_path_edge_tests.rs"]
mod edge_tests;
#[path = "svg_rasterize_composite_fill_only_tests.rs"]
mod fill_only;
#[path = "svg_rasterize_composite_path_opacity_tests.rs"]
mod opacity;
#[path = "svg_rasterize_composite_path_stroke_tests.rs"]
mod stroke_tests;

const SIZE: u32 = 64;
const TRANSLATE_X: f32 = 20.0;
const TRANSLATE_Y: f32 = 30.0;
const EVEN_ODD_PATH: &str = "M4 4H60V60H4Z M20 20H44V44H20Z";
const SQUARE_PATH: &str = "M12 12H52V52H12Z";
const OUTER_FILL_SAMPLE: (u32, u32) = (10, 10);
const EVEN_ODD_HOLE_SAMPLE: (u32, u32) = (30, 30);

#[test]
fn opaque_fill_rule_is_preserved_with_and_without_stroke() -> Result<(), String> {
    for attributes in [
        "fill=\"#ff0000\" fill-rule=\"evenodd\" stroke=\"#0000ff\" stroke-width=\"2\"",
        "fill=\"#ff0000\" fill-rule=\"evenodd\"",
    ] {
        assert_fill_rule_pixels(attributes)?;
    }
    Ok(())
}

fn assert_fill_rule_pixels(attributes: &str) -> Result<(), String> {
    let rendered = render_path(EVEN_ODD_PATH, attributes, Transform::identity())?;
    let outer = rendered
        .pixel(OUTER_FILL_SAMPLE.0, OUTER_FILL_SAMPLE.1)
        .ok_or("missing filled path pixel")?;
    let hole = rendered
        .pixel(EVEN_ODD_HOLE_SAMPLE.0, EVEN_ODD_HOLE_SAMPLE.1)
        .ok_or("missing even-odd hole pixel")?;
    assert_eq!(outer.alpha(), 255);
    assert_eq!(outer.red(), 255);
    assert_eq!(outer.blue(), 0);
    assert_eq!(hole.alpha(), 0);
    Ok(())
}

#[test]
fn caller_transform_is_preserved_with_and_without_stroke() -> Result<(), String> {
    for attributes in [
        "fill=\"#00ff00\" stroke=\"#000000\" stroke-width=\"1\"",
        "fill=\"#00ff00\"",
    ] {
        assert_transformed_fill_pixels(attributes)?;
    }
    Ok(())
}

fn assert_transformed_fill_pixels(attributes: &str) -> Result<(), String> {
    let rendered = render_path(
        "M2 2H12V12H2Z",
        attributes,
        Transform::from_translate(TRANSLATE_X, TRANSLATE_Y),
    )?;
    assert!(is_visible(&rendered, 25, 35));
    assert!(!is_visible(&rendered, 5, 5));
    Ok(())
}

#[test]
fn path_style_adapter_preserves_transparent_and_rejects_partial_paints() -> Result<(), String> {
    for attributes in [
        r##"fill="#ff0000" fill-opacity="0" stroke="#0000ff" stroke-opacity="0""##,
        r##"fill="#ff0000" fill-opacity="0.5" stroke="#0000ff" stroke-opacity="0.5""##,
        r##"fill="#ff0000" stroke="#0000ff" stroke-linejoin="miter-clip""##,
    ] {
        let svg = svg_with_path(SQUARE_PATH, attributes);
        let (tree, _) = parse(&svg)?;
        let Some(usvg::Node::Path(path)) = tree.root().children().first() else {
            return Err("path fixture missing".into());
        };
        let rendering = path.rendering_mode();
        if attributes.contains("fill-opacity=\"0\"") {
            assert!(
                super::style::fill(path.fill(), rendering).is_some_and(|paint| paint.is_none())
            );
            assert!(
                super::style::stroke(path.stroke(), rendering).is_some_and(|paint| paint.is_none())
            );
        } else if attributes.contains("fill-opacity=\"0.5\"") {
            assert!(super::style::fill(path.fill(), rendering).is_none());
            assert!(super::style::stroke(path.stroke(), rendering).is_none());
        } else {
            assert!(super::style::stroke(path.stroke(), rendering).is_none());
        }
    }
    Ok(())
}

#[test]
fn paths_without_html_rasterizer_keep_the_existing_resvg_route() -> Result<(), String> {
    let svg = svg_with_path(SQUARE_PATH, "fill=\"#ff0000\" fill-opacity=\"0.5\"");
    let (tree, mut expected) = parse(&svg)?;
    let mut actual = allocate_pixmap()?;
    resvg::render(&tree, Transform::identity(), &mut expected.as_mut());
    SvgCompositeRenderer::render_with_text(
        &tree,
        Transform::identity(),
        &mut actual.as_mut(),
        &AuthoredClipInfo::default(),
        None,
    )?;
    assert_eq!(actual.data(), expected.data());
    Ok(())
}

fn render_path(path: &str, attributes: &str, transform: Transform) -> Result<Pixmap, String> {
    let svg = svg_with_path(path, attributes);
    let (tree, mut pixmap) = parse(&svg)?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    SvgCompositeRenderer::render_with_text(
        &tree,
        transform,
        &mut pixmap.as_mut(),
        &AuthoredClipInfo::default(),
        Some(&rasterizer),
    )?;
    Ok(pixmap)
}

fn assert_matches_existing_resvg(path: &str, attributes: &str) -> Result<(), String> {
    let svg = svg_with_path(path, attributes);
    let (tree, mut expected) = parse(&svg)?;
    let mut actual = allocate_pixmap()?;
    resvg::render(&tree, Transform::identity(), &mut expected.as_mut());
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    SvgCompositeRenderer::render_with_text(
        &tree,
        Transform::identity(),
        &mut actual.as_mut(),
        &AuthoredClipInfo::default(),
        Some(&rasterizer),
    )?;
    assert_eq!(actual.data(), expected.data());
    Ok(())
}

fn is_visible(pixmap: &Pixmap, x: u32, y: u32) -> bool {
    pixmap.pixel(x, y).is_some_and(|pixel| pixel.alpha() > 0)
}

fn svg_with_path(path: &str, attributes: &str) -> String {
    let path_markup = format!("<path d=\"{path}\" {attributes}/>");
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{SIZE}\" height=\"{SIZE}\"><defs><linearGradient id=\"g\"><stop stop-color=\"red\"/><stop offset=\"1\" stop-color=\"blue\"/></linearGradient></defs>{path_markup}</svg>"
    )
}

fn parse(svg: &str) -> Result<(usvg::Tree, Pixmap), String> {
    let tree =
        usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|error| error.to_string())?;
    Ok((tree, allocate_pixmap()?))
}

fn allocate_pixmap() -> Result<Pixmap, String> {
    Pixmap::new(SIZE, SIZE).ok_or_else(|| "failed to allocate path test pixmap".to_owned())
}
