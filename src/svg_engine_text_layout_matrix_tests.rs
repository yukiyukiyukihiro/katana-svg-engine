use crate::svg_engine::usvg::layout::DatabaseExt;
use crate::svg_engine::usvg::{self, Node, Options, Tree};
use std::error::Error;
use std::sync::Arc;

#[path = "svg_engine_text_layout_decoration_boundary_tests.rs"]
mod decoration_boundary_tests;
#[path = "svg_engine_text_default_resolver_tests.rs"]
mod default_resolver_tests;
#[path = "svg_engine_text_layout_fallback_tests.rs"]
mod fallback_tests;
#[path = "svg_engine_text_flatten_backend_boundary_tests.rs"]
mod flatten_backend_boundary_tests;
#[path = "svg_engine_text_layout_font_fixture_tests.rs"]
mod font_fixture_tests;
#[path = "svg_engine_text_layout_ligature_switch_tests.rs"]
mod ligature_switch_tests;
#[path = "svg_engine_text_layout_path_rotation_tests.rs"]
mod path_rotation_tests;
#[path = "svg_engine_text_layout_path_support.rs"]
mod path_support;
#[path = "svg_engine_text_layout_position_tests.rs"]
mod position_tests;
#[path = "svg_engine_text_layout_spacing_tests.rs"]
mod spacing_tests;
#[path = "svg_engine_text_layout_variation_tests.rs"]
mod variation_tests;

const FONT: &[u8] = include_bytes!("../assets/fonts/NotoSans-Regular.ttf");
const TOLERANCE: f32 = 0.001;
const FONT_FACE_COUNT: usize = 1;
const FONT_FACE_INDEX: u32 = 0;
const MISSING: char = '\u{10fffd}';
const INPUT: &str = "A\u{10fffd}B";
type TestResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn parse(attributes: &str, content: &str) -> Result<Tree, String> {
    let mut database = usvg::fontdb::Database::new();
    database.load_font_data(FONT.to_vec());
    let options = Options {
        fontdb: Arc::new(database),
        ..Options::default()
    };
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='200' height='100'><text id='sample' x='20' y='50' font-family='Noto Sans' font-size='20' {attributes}>{content}</text></svg>"
    );
    Tree::from_str(&svg, &options).map_err(|error| error.to_string())
}
fn text(tree: &Tree) -> Result<&usvg::Text, String> {
    match tree.node_by_id("sample") {
        Some(Node::Text(text)) => Ok(text),
        _ => Err("text missing".to_owned()),
    }
}
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{actual} != {expected}"
    );
}
#[path = "svg_engine_text_layout_font_metrics_tests.rs"]
mod font_metrics_tests;

fn requested_font() -> TestResult<usvg::Font> {
    let tree = parse("", "x")?;
    let span = text(&tree)?
        .chunks()
        .first()
        .and_then(|chunk| chunk.spans().first())
        .ok_or(std::io::Error::other("text span missing"))?;
    Ok(span.font().clone())
}

fn database_with_font(
    bytes: Vec<u8>,
) -> TestResult<(Arc<usvg::fontdb::Database>, usvg::fontdb::ID)> {
    let mut database = usvg::fontdb::Database::new();
    let ids = database.load_font_source(usvg::fontdb::Source::Binary(Arc::new(bytes)));
    assert_eq!(
        ids.len(),
        FONT_FACE_COUNT,
        "Noto Sans face was not registered"
    );
    let id = *ids
        .first()
        .ok_or(std::io::Error::other("Noto Sans face ID missing"))?;
    let families = [usvg::fontdb::Family::Name("Noto Sans")];
    let query = usvg::fontdb::Query {
        families: &families,
        ..usvg::fontdb::Query::default()
    };
    assert_eq!(database.query(&query), Some(id));
    Ok((Arc::new(database), id))
}

fn assert_font_metrics_accepted(
    database: &mut Arc<usvg::fontdb::Database>,
    id: usvg::fontdb::ID,
    font: &usvg::Font,
) -> TestResult<()> {
    assert!(database.load_font(id, &[]).is_some());
    let resolver = usvg::FontResolver::default();
    assert_eq!((resolver.select_font)(font, database), Some(id));
    let x_height = usvg::layout::ResolvedFont::css_font_x_height(font, &resolver, database)
        .ok_or(std::io::Error::other("valid font x-height missing"))?;
    assert!(x_height.is_finite() && x_height > 0.0);
    Ok(())
}

fn assert_font_metrics_rejected(
    database: &mut Arc<usvg::fontdb::Database>,
    id: usvg::fontdb::ID,
    font: &usvg::Font,
) {
    assert!(database.load_font(id, &[]).is_none());
    let resolver = usvg::FontResolver::default();
    assert_eq!((resolver.select_font)(font, database), Some(id));
    assert!(usvg::layout::ResolvedFont::css_font_x_height(font, &resolver, database).is_none());
}

#[path = "svg_engine_text_layout_missing_glyph_tests.rs"]
mod missing_glyph_tests;
