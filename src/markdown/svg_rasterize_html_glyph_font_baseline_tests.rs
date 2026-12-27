use super::super::super::super::super::composite::TextRasterizer;
use super::super::super::super::HtmlGlyphRasterizer;
use serde_json::json;
use std::path::{Path, PathBuf};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 80;
const HELVETICA: &str = "Helvetica";
const TREBUCHET: &str = "Trebuchet MS";
const TEXT: &str = "API Application";
const BASELINE_Y: f32 = 40.0;
const REGULAR_WEIGHT: u16 = 400;
const BOLD_WEIGHT: u16 = 700;
const QUARTER_PIXEL: f32 = 0.25;
const HALF_PIXEL: f32 = 0.5;
const THREE_QUARTER_PIXEL: f32 = 0.75;
const TREBUCHET_WEIGHTS: [u16; 2] = [REGULAR_WEIGHT, BOLD_WEIGHT];
const TREBUCHET_PHASES: [(&str, f32); 4] = [
    ("40", BASELINE_Y),
    ("40_25", BASELINE_Y + QUARTER_PIXEL),
    ("40_5", BASELINE_Y + HALF_PIXEL),
    ("40_75", BASELINE_Y + THREE_QUARTER_PIXEL),
];

#[derive(Clone)]
struct BaselineCase {
    name: String,
    family: &'static str,
    dominant: &'static str,
    alignment: &'static str,
    weight: u16,
    y: f32,
}

struct RenderedCase {
    source: String,
    png: Vec<u8>,
    metadata: serde_json::Value,
}

const HELVETICA_CASES: [(&str, &str, &str, u16); 6] = [
    ("alphabetic-400", "auto", "baseline", REGULAR_WEIGHT),
    ("alphabetic-700", "auto", "baseline", BOLD_WEIGHT),
    (
        "middle-mathematical-400",
        "middle",
        "mathematical",
        REGULAR_WEIGHT,
    ),
    (
        "middle-mathematical-700",
        "middle",
        "mathematical",
        BOLD_WEIGHT,
    ),
    ("central-400", "central", "central", REGULAR_WEIGHT),
    ("central-700", "central", "central", BOLD_WEIGHT),
];

fn cases() -> Vec<BaselineCase> {
    let mut cases = HELVETICA_CASES
        .into_iter()
        .map(|(name, dominant, alignment, weight)| BaselineCase {
            name: name.to_owned(),
            family: HELVETICA,
            dominant,
            alignment,
            weight,
            y: BASELINE_Y,
        })
        .collect::<Vec<_>>();
    append_trebuchet_cases(&mut cases);
    cases
}

fn append_trebuchet_cases(cases: &mut Vec<BaselineCase>) {
    for (label, y) in TREBUCHET_PHASES {
        for weight in TREBUCHET_WEIGHTS {
            cases.push(BaselineCase {
                name: format!("trebuchet-y{label}-{weight}"),
                family: TREBUCHET,
                dominant: "auto",
                alignment: "baseline",
                weight,
                y,
            });
        }
    }
}

#[test]
fn baseline_cases_render_with_finite_glyph_metadata() -> Result<(), String> {
    for case in cases() {
        let rendered = render::render_case(&case)?;
        if rendered.png.is_empty() {
            return Err(format!("{} produced an empty PNG", case.name));
        }
    }
    Ok(())
}

#[test]
#[ignore = "diagnostic only; requires a fresh output directory"]
fn baseline_cases_write_png_and_metadata() -> Result<(), String> {
    let output = diagnostic_output()?;
    std::fs::create_dir_all(&output).map_err(|error| format!("create output: {error}"))?;
    let mut rows = Vec::new();
    for case in cases() {
        let rendered = render::render_case(&case)?;
        write_fresh(&output.join(format!("{}.png", case.name)), &rendered.png)?;
        write_fresh(
            &output.join(format!("{}.svg", case.name)),
            rendered.source.as_bytes(),
        )?;
        rows.push(rendered.metadata);
    }
    write_fresh(
        &output.join("metadata.json"),
        serde_json::to_vec_pretty(&json!({ "cases": rows }))
            .map_err(|error| error.to_string())?
            .as_slice(),
    )
}

fn diagnostic_output() -> Result<PathBuf, String> {
    let value = std::env::var_os("KRR_HTML_GLYPH_BASELINE_DIAGNOSTIC_OUTPUT")
        .map(PathBuf::from)
        .ok_or("KRR_HTML_GLYPH_BASELINE_DIAGNOSTIC_OUTPUT is required")?;
    value
        .is_absolute()
        .then_some(value)
        .ok_or_else(|| "KRR_HTML_GLYPH_BASELINE_DIAGNOSTIC_OUTPUT must be absolute".to_owned())
}

#[path = "svg_rasterize_html_glyph_font_baseline_render_tests.rs"]
mod render;

fn write_fresh(path: &Path, bytes: &[u8]) -> Result<(), String> {
    crate::markdown::svg_rasterize::probe_test_support::ProbeIo::write_fresh_file(path, bytes)
        .map_err(|error| error.to_string())
}
