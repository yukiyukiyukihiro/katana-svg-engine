use super::{CSS_SCALE, OBSERVED_BASELINE, OBSERVED_ORIGINS, POSITION_TOLERANCE};
use crate::markdown::svg_rasterize::html_glyph::{
    HtmlGlyphRasterizer, Prepared, PreparedSpan, paint,
};
use resvg::usvg::{Node, Options, Tree};

const SPLIT_CONTENT: &str = "<tspan>Single</tspan><tspan> Page</tspan><tspan> Application</tspan>";
const TEXT_CONTENT: &str = "Single Page Application";
const EXPECTED_SOURCE_SPAN_COUNT: usize = 3;
const EXPLICIT_TEXT_LENGTH: f32 = 180.0;

#[path = "svg_rasterize_html_glyph_chunk_property_tests.rs"]
mod properties;

#[test]
fn eligible_chunk_rejects_inconsistent_shaping_results() -> Result<(), String> {
    use super::super::{eligibility, metrics};

    let source = tree(SPLIT_CONTENT, "", CSS_SCALE)?;
    let Some(Node::Text(text)) = source.node_by_id("run") else {
        return Err("metric fixture text is missing".into());
    };
    let spans = prepared_tree(&source)?;
    let input = eligibility::input(text, &spans).ok_or("metric fixture is ineligible")?;
    let shaped = metrics::character_metrics(source.fontdb(), &input)?;
    assert!(metrics::span_widths(input.chunk, &shaped).is_ok());
    assert_inconsistent_metric_counts(input.chunk, &shaped);

    let mut invalid = shaped;
    invalid[0][0].1 = f32::NAN;
    assert!(
        metrics::span_widths(input.chunk, &invalid)
            .is_err_and(|error| error == "eligible SVG chunk metrics are not finite")
    );
    invalid[0].fill((0.0, 0.0));
    assert!(
        metrics::span_widths(input.chunk, &invalid)
            .is_err_and(|error| error == "eligible SVG chunk span advance is not positive")
    );
    Ok(())
}

fn assert_inconsistent_metric_counts(chunk: &resvg::usvg::TextChunk, shaped: &[Vec<(f32, f32)>]) {
    use super::super::metrics::span_widths;

    let count_error = "eligible SVG chunk character metrics count mismatch".to_owned();
    let mut missing_character = shaped.to_vec();
    missing_character[0].pop();
    assert_eq!(span_widths(chunk, &shaped[1..]), Err(count_error.clone()));
    assert_eq!(span_widths(chunk, &missing_character), Err(count_error));
}

fn assert_excluded(content: &str, attributes: &str) -> Result<(), String> {
    let source = tree(content, attributes, CSS_SCALE)?;
    if let Prepared::Ready(spans) = prepare_tree(&source)? {
        assert!(
            spans.iter().all(|span| span.chunk_alignment.is_none()),
            "{content} {attributes}"
        );
    }
    Ok(())
}

fn prepared(content: &str, attributes: &str, scale: f32) -> Result<Vec<PreparedSpan>, String> {
    let tree = tree(content, attributes, scale)?;
    prepared_tree(&tree)
}

fn prepared_tree(tree: &Tree) -> Result<Vec<PreparedSpan>, String> {
    match prepare_tree(tree)? {
        Prepared::Ready(spans) => Ok(spans),
        Prepared::Unsupported => Err("chunk source is not supported by Skia".to_owned()),
    }
}

fn prepare_tree(tree: &Tree) -> Result<Prepared, String> {
    let Some(Node::Text(text)) = tree.node_by_id("run") else {
        return Err("chunk source text is missing".to_owned());
    };
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    rasterizer.prepare(text)
}

fn tree(content: &str, attributes: &str, scale: f32) -> Result<Tree, String> {
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg'><text id='run' x='0' y='14' \
         font-family='Helvetica' font-weight='700' font-size='14' text-anchor='middle' \
         transform='scale({scale})' {attributes}>{content}</text></svg>"
    );
    let options = Options {
        fontdb: crate::markdown::svg_rasterize::font::html_font_db_for_text(
            "Helvetica, Trebuchet MS",
            content,
        ),
        ..Options::default()
    };
    Tree::from_str(&svg, &options).map_err(|error| error.to_string())
}

#[path = "svg_rasterize_html_glyph_chunk_source_layout_tests.rs"]
mod layout_tests;
