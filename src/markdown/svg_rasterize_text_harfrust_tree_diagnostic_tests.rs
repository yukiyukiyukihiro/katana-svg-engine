use super::{FontShape, HARFRUST_SCALE, face_cache, shape_font, shape_svg_run_metrics_with_face};
use resvg::usvg;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type DiagnosticRows = (String, Vec<Value>, String, String);
type GlyphMetricRecords = (Vec<Value>, Vec<Value>, Value);
const DIAGNOSTIC_FONT_SIZE: f32 = 16.0;
const GLYPH_POSITION_TOLERANCE: f32 = 0.001;

#[path = "svg_rasterize_text_harfrust_tree_svg_layout_tests.rs"]
mod svg_layout;

#[derive(Debug, Deserialize)]
struct Request {
    input: PathBuf,
    output: PathBuf,
    expected_source_sha256: String,
}

const CASES: [(&str, u16); 8] = [
    ("/", 700),
    ("Root", 400),
    ("Runtime", 400),
    ("V8", 400),
    ("DOM shim", 400),
    ("Output", 400),
    ("SVG", 400),
    ("Rasterize", 400),
];

#[test]
#[ignore = "diagnostic only; requires macOS system Trebuchet and a fresh request JSON"]
fn records_tree_trebuchet_harfrust_and_usvg_metrics() -> Result<()> {
    let request = read_request()?;
    let (source_sha, rows, source_svg, outline_svg) = read_rows(&request)?;
    write_report(&request, source_sha, rows, source_svg, outline_svg)
}

fn read_request() -> Result<Request> {
    let request_path = std::env::var_os("KRR_HTML_FONT_AUDIT_REQUEST")
        .ok_or("KRR_HTML_FONT_AUDIT_REQUEST is required")?;
    let request_path = PathBuf::from(request_path);
    if !request_path.is_absolute() {
        return Err("KRR_HTML_FONT_AUDIT_REQUEST must be absolute".into());
    }
    Ok(serde_json::from_slice(&std::fs::read(&request_path)?)?)
}

fn read_rows(request: &Request) -> Result<DiagnosticRows> {
    let input = std::fs::read(&request.input)?;
    let source_sha =
        svg_layout::verify_input_sha(&request.input, &input, &request.expected_source_sha256)?;
    let svg = extract_svg(std::str::from_utf8(&input)?)?;
    let rows = CASES
        .into_iter()
        .map(|(text, weight)| observe_case(svg, text, weight))
        .collect::<Result<Vec<_>>>()?;
    let outline_svg = outline_svg(svg)?;
    Ok((source_sha, rows, svg.to_owned(), outline_svg))
}

fn write_report(
    request: &Request,
    source_sha: String,
    rows: Vec<Value>,
    source_svg: String,
    outline_svg: String,
) -> Result<()> {
    svg_layout::require_fresh_output(&request.output)?;
    let source_layout =
        svg_layout::observe_source_layout(&request.input, &source_sha, &source_svg)?;
    std::fs::create_dir(&request.output)?;
    write_fresh(&request.output.join("text.svg"), source_svg.as_bytes())?;
    write_fresh(&request.output.join("outline.svg"), outline_svg.as_bytes())?;
    svg_layout::write_report_json(request, source_sha, rows, source_layout)
}

fn write_fresh(path: &Path, bytes: &[u8]) -> Result<()> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    std::io::Write::write_all(&mut std::io::BufWriter::new(file), bytes)?;
    Ok(())
}

fn outline_svg(source_svg: &str) -> Result<String> {
    let options = crate::markdown::svg_rasterize::font::html_rasterizer_options(source_svg);
    crate::markdown::svg_rasterize::text_shaping::with_validated_tree_parse(|| {
        let tree = usvg::Tree::from_str(source_svg, &options)?;
        let outline = tree.to_string(&usvg::WriteOptions {
            preserve_text: false,
            ..usvg::WriteOptions::default()
        });
        Ok(outline)
    })
}

fn extract_svg(html: &str) -> Result<&str> {
    let start = html.find("<svg ").ok_or("SVG start missing")?;
    let end = html[start..]
        .find("</svg>")
        .map(|offset| start + offset + "</svg>".len())
        .ok_or("SVG end missing")?;
    Ok(&html[start..end])
}

fn first_text_span(tree: &usvg::Tree) -> Result<&usvg::layout::Span> {
    let node = tree.node_by_id("run").ok_or("diagnostic text missing")?;
    let usvg::Node::Text(text_node) = node else {
        return Err("diagnostic node is not text".into());
    };
    text_node
        .layouted()
        .first()
        .ok_or_else(|| "diagnostic span missing".into())
}

fn digest_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn observe_case(source_svg: &str, text: &str, weight: u16) -> Result<Value> {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="64"><text id="run" x="0" y="48" font-family="trebuchet ms,verdana,arial,sans-serif" font-size="16" font-weight="{weight}">{text}</text></svg>"#
    );
    let options = crate::markdown::svg_rasterize::font::html_rasterizer_options(source_svg);
    crate::markdown::svg_rasterize::text_shaping::with_validated_tree_parse(|| {
        let tree = usvg::Tree::from_str(&svg, &options)?;
        observe_tree_case(&tree, text, weight)
    })
}

#[path = "svg_rasterize_text_coretext_diagnostic_tests.rs"]
mod coretext_diagnostic;

#[path = "svg_rasterize_text_harfrust_tree_diagnostic_face_records_tests.rs"]
mod face_records_tests;
use face_records_tests::harfrust_records;
use face_records_tests::observe_tree_case;
