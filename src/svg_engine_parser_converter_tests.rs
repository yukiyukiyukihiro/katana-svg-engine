use super::{resvg, usvg};
use rstest::rstest;
use tiny_skia::{Pixmap, Transform};

#[path = "svg_engine_parser_linked_clip_tests.rs"]
mod linked_clip_tests;

#[path = "svg_engine_parser_marker_clip_tests.rs"]
mod marker_clip_tests;

fn assert_same_visible_pixels(input: &str, expected: &str) -> Result<(), String> {
    let rendered = render_svg(input)?;
    let oracle = render_svg(expected)?;
    assert!(
        rendered.pixels().iter().any(|pixel| pixel.alpha() != 0),
        "the input rendered no visible pixels"
    );
    assert_eq!(rendered.data(), oracle.data());
    Ok(())
}

fn render_svg(source: &str) -> Result<Pixmap, String> {
    let tree = usvg::Tree::from_str(source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    let mut pixmap = Pixmap::new(CLIP_VIEWPORT_WIDTH, CLIP_VIEWPORT_HEIGHT)
        .ok_or("clip comparison pixmap unavailable")?;
    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap)
}

const CLIP_VIEWPORT_WIDTH: u32 = 100;
const CLIP_VIEWPORT_HEIGHT: u32 = 80;
const OBJECT_BBOX_HALF_CLIP_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80">
  <defs><clipPath id="half" clipPathUnits="objectBoundingBox"><rect width="0.5" height="1"/></clipPath></defs>
  <rect x="10" y="10" width="40" height="20" fill="red" clip-path="url(#half)"/>
  <rect x="60" y="30" width="20" height="40" fill="blue" clip-path="url(#half)"/>
</svg>"#;
const OBJECT_BBOX_HALF_CLIP_ORACLE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80">
  <rect x="10" y="10" width="20" height="20" fill="red"/>
  <rect x="60" y="30" width="10" height="40" fill="blue"/>
</svg>"#;
const WRONG_CLIP_TARGET_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80">
  <defs><rect id="not-a-clip-path" width="4" height="4"/></defs>
  <rect x="10" y="10" width="30" height="20" fill="red" clip-path="url(#not-a-clip-path)"/>
</svg>"#;
const WRONG_CLIP_TARGET_ORACLE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80">
  <rect x="10" y="10" width="30" height="20" fill="red"/>
</svg>"#;

#[rstest]
#[case::markers_first("markers fill stroke", "red", "blue", &["marker", "both"][..])]
#[case::markers_last("fill stroke markers", "red", "blue", &["both", "marker"][..])]
#[case::fill_first("fill markers stroke", "red", "blue", &["fill", "marker", "stroke"][..])]
#[case::stroke_first("stroke markers fill", "red", "blue", &["stroke", "marker", "fill"][..])]
#[case::no_fill("fill markers stroke", "none", "blue", &["marker", "stroke"][..])]
#[case::no_stroke("stroke markers fill", "red", "none", &["marker", "fill"][..])]
#[case::repeated_marker("markers markers stroke", "red", "blue", &["both", "marker"][..])]
fn marker_paint_order_preserves_the_authored_sequence(
    #[case] order: &str,
    #[case] fill: &str,
    #[case] stroke: &str,
    #[case] expected: &[&str],
) -> Result<(), String> {
    let source = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40">
        <defs><marker id="m" markerWidth="4" markerHeight="4" orient="auto">
        <path d="M0 0 L4 2 L0 4 Z" fill="green"/></marker></defs>
        <path d="M5 5 L30 5 L30 30 Z" fill="{fill}" stroke="{stroke}"
        marker-start="url(#m)" paint-order="{order}"/></svg>"##
    );
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    let sequence = marker_sibling_sequence(tree.root()).ok_or("marker siblings missing")?;
    assert_eq!(sequence, expected);
    Ok(())
}
fn marker_sibling_sequence(group: &usvg::Group) -> Option<Vec<&'static str>> {
    let children = group.children();
    if children
        .iter()
        .any(|node| matches!(node, usvg::Node::Path(_)))
        && children
            .iter()
            .any(|node| matches!(node, usvg::Node::Group(_)))
    {
        return children.iter().map(classify_sibling).collect();
    }
    children.iter().find_map(|node| match node {
        usvg::Node::Group(child) => marker_sibling_sequence(child),
        _ => None,
    })
}

fn classify_sibling(node: &usvg::Node) -> Option<&'static str> {
    match node {
        usvg::Node::Group(_) => Some("marker"),
        usvg::Node::Path(path) => match (path.fill().is_some(), path.stroke().is_some()) {
            (true, true) => Some("both"),
            (true, false) => Some("fill"),
            (false, true) => Some("stroke"),
            (false, false) => None,
        },
        _ => None,
    }
}

#[test]
fn marker_first_stroke_then_fill_preserves_the_path_paint_order() -> Result<(), String> {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40">
      <defs><marker id="m" markerWidth="4" markerHeight="4"><path d="M0 0 L4 2 L0 4 Z"/></marker></defs>
      <path id="sample" d="M5 5 L30 5 L30 30 Z" fill="red" stroke="blue"
      marker-start="url(#m)" paint-order="markers stroke fill"/></svg>"##;
    let tree = usvg::Tree::from_str(source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    let Some(usvg::Node::Path(path)) = tree.node_by_id("sample") else {
        return Err("sample path missing".to_owned());
    };
    assert_eq!(path.paint_order(), usvg::PaintOrder::StrokeAndFill);
    assert_eq!(
        marker_sibling_sequence(tree.root()).ok_or("marker siblings missing")?,
        ["marker", "both"]
    );
    Ok(())
}
#[rstest]
#[case::height_only(r#"height="25" viewBox="0 0 200 100""#, (50.0, 25.0))]
#[case::width_only(r#"width="50" viewBox="0 0 200 100""#, (50.0, 25.0))]
#[case::percentages(r#"width="50%" height="25%" viewBox="10 20 200 100""#, (100.0, 25.0))]
fn root_dimensions_resolve_against_viewbox(
    #[case] attributes: &str,
    #[case] expected: (f32, f32),
) -> Result<(), String> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" {attributes}><rect width="200" height="100"/></svg>"#
    );
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    assert_eq!((tree.size().width(), tree.size().height()), expected);
    Ok(())
}

#[rstest]
#[case::zero_width("width=\"0\" height=\"10\"")]
#[case::zero_height("width=\"10\" height=\"0\"")]
fn root_rejects_nonpositive_explicit_dimensions(#[case] dimensions: &str) {
    let source = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" {dimensions}><rect width=\"10\" height=\"10\"/></svg>"
    );
    assert!(matches!(
        usvg::Tree::from_str(&source, &usvg::Options::default()),
        Err(usvg::Error::InvalidSize)
    ));
}

#[rstest]
#[case::solid_color("red", true)]
#[case::non_color_paint("url(#missing)", false)]
fn root_background_color_adds_only_a_solid_background_path(
    #[case] background: &str,
    #[case] expected: bool,
) -> Result<(), String> {
    let source = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\" background-color=\"{background}\"><rect width=\"10\" height=\"10\"/></svg>"
    );
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    if expected {
        let [usvg::Node::Group(group)] = tree.root().children() else {
            return Err("solid root background did not create a wrapper group".to_owned());
        };
        let Some(usvg::Node::Path(path)) = group.children().first() else {
            return Err("solid root background path missing".to_owned());
        };
        assert!(matches!(
            path.fill().map(|fill| fill.paint()),
            Some(usvg::Paint::Color(color)) if (color.red, color.green, color.blue) == (255, 0, 0)
        ));
    } else {
        assert!(matches!(tree.root().children(), [usvg::Node::Path(_)]));
    }
    Ok(())
}

#[rstest]
#[case::both_axes(r#"width="50%" height="25%""#, (50.0, 25.0))]
#[case::percentage_width(r#"width="50%" height="32""#, (50.0, 32.0))]
#[case::percentage_height(r#"width="64" height="25%""#, (64.0, 25.0))]
fn percentage_root_without_viewbox_uses_the_default_viewport(
    #[case] attributes: &str,
    #[case] expected: (f32, f32),
) -> Result<(), String> {
    let source = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {attributes}></svg>"#);
    let tree = usvg::Tree::from_str(&source, &usvg::Options::default())
        .map_err(|error| error.to_string())?;
    assert_eq!((tree.size().width(), tree.size().height()), expected);
    assert!(tree.root().children().is_empty());
    Ok(())
}
