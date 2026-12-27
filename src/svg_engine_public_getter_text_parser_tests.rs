use super::{text_node, upstream_writer_font_database, usvg};
use rstest::rstest;

const OFFSET_TOLERANCE: f32 = 0.001;
const PATH_POINT_COUNT: usize = 2;
const PLAIN_PATH_POINTS: [(f32, f32); PATH_POINT_COUNT] = [(0.0, 0.0), (20.0, 0.0)];
const TRANSFORMED_PATH_POINTS: [(f32, f32); PATH_POINT_COUNT] = [(10.0, 5.0), (50.0, 5.0)];
const PLAIN_HALF_LENGTH: f32 = 10.0;
const TRANSFORMED_HALF_LENGTH: f32 = 20.0;
const FOLLOWING_TEXT_X: f32 = 40.0;
const FOLLOWING_TEXT_X_WITHOUT_PATH: f32 = 20.0;

fn parse_svg(input: &str) -> Result<usvg::Tree, String> {
    let options = usvg::Options {
        fontdb: upstream_writer_font_database()?,
        ..usvg::Options::default()
    };
    usvg::Tree::from_str(input, &options).map_err(|error| error.to_string())
}

#[path = "svg_engine_public_getter_nested_outline_tests.rs"]
mod nested_outline_tests;
#[path = "svg_engine_public_getter_text_span_tests.rs"]
mod text_span_tests;

#[rstest]
#[case::valid("font-family='Yellowtail'", usvg::FontFamily::Named("Yellowtail".into()))]
#[case::invalid("font-family='Red/Black, sans-serif'", usvg::FontFamily::Named("Yellowtail".into()))]
#[case::inherited("", usvg::FontFamily::Serif)]
fn malformed_family_uses_configured_fallback_instead_of_parent(
    #[case] child_attribute: &str,
    #[case] expected: usvg::FontFamily,
) -> Result<(), String> {
    crate::svg_engine::init_test_logger();
    assert!(svgtypes::parse_font_families("Red/Black, sans-serif").is_err());
    let mut database = upstream_writer_font_database()?;
    std::sync::Arc::make_mut(&mut database).set_serif_family("Yellowtail");
    let options = usvg::Options {
        fontdb: database,
        font_family: "Yellowtail".to_owned(),
        ..usvg::Options::default()
    };
    let input = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='100' height='50'><g font-family='serif'><text id='target' {child_attribute}>A</text></g></svg>"
    );
    let tree = usvg::Tree::from_str(&input, &options).map_err(|error| error.to_string())?;
    let span = text_node(&tree, "target")?
        .chunks()
        .first()
        .and_then(|chunk| chunk.spans().first())
        .ok_or("text span missing")?;
    assert_eq!(span.font().families(), &[expected]);
    Ok(())
}

#[rstest]
#[case::quadratic("M0 0 Q10 0 20 0", 10.0)]
#[case::closed("M0 0 L20 0 Z", 20.0)]
#[case::separate_subpaths("M0 0 L20 0 M50 0 L60 0 Z", 20.0)]
fn text_path_percentage_uses_entire_path_length(
    #[case] path: &str,
    #[case] expected: f32,
) -> Result<(), String> {
    let input = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='100' height='50'><defs><path id='curve' d='{path}'/></defs><text id='target' font-family='Yellowtail'><textPath href='#curve' startOffset='50%'>A</textPath></text></svg>"
    );
    let tree = parse_svg(&input)?;
    let chunk = text_node(&tree, "target")?
        .chunks()
        .first()
        .ok_or("chunk missing")?;
    let usvg::TextFlow::Path(flow) = chunk.text_flow() else {
        return Err("textPath flow missing".to_owned());
    };
    assert!((flow.start_offset() - expected).abs() < OFFSET_TOLERANCE);
    Ok(())
}

#[rstest]
#[case::plain("", PLAIN_PATH_POINTS, PLAIN_HALF_LENGTH)]
#[case::transformed(
    "transform='matrix(2 0 0 2 10 5)'",
    TRANSFORMED_PATH_POINTS,
    TRANSFORMED_HALF_LENGTH
)]
fn text_path_uses_transformed_geometry_for_percentage_offset(
    #[case] transform: &str,
    #[case] expected_points: [(f32, f32); PATH_POINT_COUNT],
    #[case] expected_offset: f32,
) -> Result<(), String> {
    let input = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='100' height='50'><defs><path id='curve' d='M0 0 L20 0' {transform}/></defs><text id='target' font-family='Yellowtail'><textPath href='#curve' startOffset='50%'>A</textPath></text></svg>"
    );
    let tree = parse_svg(&input)?;
    let chunk = text_node(&tree, "target")?
        .chunks()
        .first()
        .ok_or("chunk missing")?;
    let usvg::TextFlow::Path(flow) = chunk.text_flow() else {
        return Err("textPath flow missing".to_owned());
    };
    let points = flow.path().points();
    assert_eq!(points.len(), expected_points.len());
    for (point, (x, y)) in points.iter().zip(expected_points) {
        assert!((point.x - x).abs() < OFFSET_TOLERANCE);
        assert!((point.y - y).abs() < OFFSET_TOLERANCE);
    }
    assert!((flow.start_offset() - expected_offset).abs() < OFFSET_TOLERANCE);
    Ok(())
}

#[rstest]
#[case::missing("<textPath href='#missing'>BC</textPath>", "AD", "", FOLLOWING_TEXT_X)]
#[case::resolved(
    "<textPath href='#curve'>BC</textPath>",
    "ABCD",
    "BC",
    FOLLOWING_TEXT_X
)]
#[case::nested(
    "<tspan><textPath href='#curve'>BC</textPath></tspan>",
    "AD",
    "",
    FOLLOWING_TEXT_X_WITHOUT_PATH
)]
fn text_path_reference_preserves_surrounding_text_and_path_flow(
    #[case] path_text: &str,
    #[case] expected_text: &str,
    #[case] expected_path_text: &str,
    #[case] expected_following_text_x: f32,
) -> Result<(), String> {
    let input = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='100' height='50'><defs><path id='curve' d='M0 20 L100 20'/></defs><text id='target' x='10 20 30 40' font-family='Yellowtail'>A{path_text}D</text></svg>"
    );
    let tree = parse_svg(&input)?;
    let text = text_node(&tree, "target")?;
    let chunks = text.chunks();
    let actual: String = chunks.iter().map(|chunk| chunk.text()).collect();
    assert_eq!(actual, expected_text);
    assert_eq!(text_in_flow(chunks, true), expected_path_text);
    assert_eq!(text_in_flow(chunks, false), "AD");
    assert_eq!(
        chunks.last().and_then(usvg::TextChunk::x),
        Some(expected_following_text_x)
    );
    Ok(())
}

#[path = "svg_engine_public_getter_text_parser_text_references_tests.rs"]
mod text_references;
use text_references::{assert_target_text, text_in_flow};
