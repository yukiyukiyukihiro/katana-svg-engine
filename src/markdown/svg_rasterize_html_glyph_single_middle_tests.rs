use super::super::{HtmlGlyphRasterizer, Prepared, PreparedSpan, paint};
use resvg::usvg::{Node, Options, Text, Tree};

const CSS_SCALE: f32 = 0.999_990_4;
const MIDDLE_CASE_COUNT: usize = 5;

#[derive(Clone, Copy)]
struct Case {
    text: &'static str,
    anchor_x: f32,
    font_size: f32,
    weight: u16,
    italic: bool,
    expected_x: f64,
}

const CASES: [Case; MIDDLE_CASE_COUNT] = [
    Case {
        text: "API Application",
        anchor_x: 466.0,
        font_size: 16.0,
        weight: 700,
        italic: false,
        expected_x: 407.203_125,
    },
    Case {
        text: "[CONTAINER]",
        anchor_x: 466.0,
        font_size: 14.0,
        weight: 400,
        italic: false,
        expected_x: 421.421_875,
    },
    Case {
        text: "Uses",
        anchor_x: 296.501_16,
        font_size: 12.0,
        weight: 400,
        italic: false,
        expected_x: 282.828_125,
    },
    Case {
        text: "[JSON/HTTPS]",
        anchor_x: 320.501_16,
        font_size: 12.0,
        weight: 400,
        italic: true,
        expected_x: 279.843_75,
    },
    Case {
        text: "Calls",
        anchor_x: 479.5,
        font_size: 12.0,
        weight: 400,
        italic: false,
        expected_x: 466.156_25,
    },
];

fn prepared(source: &Tree) -> Result<Vec<PreparedSpan>, String> {
    match prepare_tree(source)? {
        Prepared::Ready(spans) => Ok(spans),
        Prepared::Unsupported => Err("single middle source is unsupported".to_owned()),
    }
}

fn prepare_tree(source: &Tree) -> Result<Prepared, String> {
    HtmlGlyphRasterizer::new(source.fontdb()).prepare(text(source)?)
}

fn text(source: &Tree) -> Result<&Text, String> {
    match source.node_by_id("run") {
        Some(Node::Text(text)) => Ok(text),
        _ => Err("single middle source text is missing".to_owned()),
    }
}

fn tree(case: &Case, anchor: &str, attributes: &str) -> Result<Tree, String> {
    let style = if case.italic { "italic" } else { "normal" };
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg'><text id='run' x='{}' y='14' \
         font-family='Helvetica' font-size='{}' font-weight='{}' font-style='{style}' \
         text-anchor='{anchor}' transform='scale({CSS_SCALE})' {attributes}>{}</text></svg>",
        case.anchor_x, case.font_size, case.weight, case.text,
    );
    let options = Options {
        fontdb: crate::markdown::svg_rasterize::font::html_font_db_for_text("Helvetica", case.text),
        ..Options::default()
    };
    Tree::from_str(&svg, &options).map_err(|error| error.to_string())
}

#[path = "svg_rasterize_html_glyph_single_middle_origins_tests.rs"]
mod origins_tests;
