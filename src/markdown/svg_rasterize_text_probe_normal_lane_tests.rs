use serde_json::Value;
#[cfg(target_os = "macos")]
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
type TestResult<T> = Result<T, Box<dyn std::error::Error>>;
const ROOT_FQN: &str = "markdown::svg_rasterize::text";
const FIXTURES: &str = "assets/test-fixtures/font-probes";
const BOLD_FONT_WEIGHT: u16 = 700;
const NORMAL_FONT_WEIGHT: u16 = 400;
use katana_render_support::test_support::probe_process::{
    HTML_PNG_PROBE, ProbeProcess, RECURSIVE_PROBE,
};

#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_probe_normal_lane_tests.rs"]
mod html_probe_normal_lane_tests;

#[cfg(target_os = "macos")]
#[path = "svg_rasterize_tree_probe_normal_lane_tests.rs"]
mod tree_probe_normal_lane_tests;

#[path = "svg_rasterize_text_probe_input_tests.rs"]
mod input_tests;

#[cfg(target_os = "macos")]
fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn assert_probe_rejected(
    suffix: &str,
    environment: &[(&str, &PathBuf)],
    expected: &str,
) -> TestResult<()> {
    let fqn = format!("{ROOT_FQN}::{suffix}");
    let result = ProbeProcess::execute_probe(&fqn, environment)?;
    let stdout = std::str::from_utf8(&result.stdout)?;
    let stderr = std::str::from_utf8(&result.stderr)?;
    assert!(!result.status.success(), "{fqn}");
    assert!(
        stdout.contains("0 passed; 1 failed; 0 ignored"),
        "{fqn}: {stdout}"
    );
    assert!(stderr.contains(expected), "{fqn}: {stderr}");
    Ok(())
}

fn fixture(name: &str) -> TestResult<PathBuf> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(FIXTURES)
        .join(name)
        .canonicalize()?)
}

fn read_record(path: &Path, schema: &str) -> TestResult<Value> {
    let record: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    assert_eq!(record["schema"], schema);
    assert_eq!(record["score_accepted"], false);
    Ok(record)
}

fn validate_rows(record: &Value, recursive: bool) -> TestResult<()> {
    let rows = record["rows"].as_array().ok_or("rows missing")?;
    let expected = [
        ("動物", BOLD_FONT_WEIGHT),
        ("+int 年齢", NORMAL_FONT_WEIGHT),
        ("Animal", BOLD_FONT_WEIGHT),
        ("+int age", NORMAL_FONT_WEIGHT),
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, (text, weight)) in rows.iter().zip(expected) {
        assert_eq!(row["text"], text);
        assert_eq!(row["requested_weight"], weight);
        assert_eq!(
            row["requested_family"],
            "Recursive Variable, arial, sans-serif"
        );
        validate_row(row, recursive)?;
    }
    Ok(())
}

fn validate_row(row: &Value, recursive: bool) -> TestResult<()> {
    for key in ["width", "height"] {
        let value = row["bbox"][key].as_f64().ok_or("bbox missing")?;
        assert!(value.is_finite() && value > 0.0);
    }
    let spans = row["spans"].as_array().ok_or("spans missing")?;
    assert!(!spans.is_empty());
    let glyph_count = spans
        .iter()
        .filter_map(|span| span["glyphs"].as_array())
        .map(Vec::len)
        .sum::<usize>();
    assert!(glyph_count > 0);
    if recursive {
        assert_eq!(row["missing_glyph_id_zero_count"], 0);
        assert_eq!(row["base_database_isolated"], true);
        assert!(
            row["alias_selector_calls"]
                .as_u64()
                .ok_or("calls missing")?
                > 0
        );
    }
    Ok(())
}

fn run_probe(suffix: &str, environment: &[(&str, &std::path::PathBuf)]) -> TestResult<()> {
    let fqn = format!("{ROOT_FQN}::{suffix}");
    ProbeProcess::run_exact_probe(&fqn, environment).map(|_| ())
}

#[path = "svg_rasterize_text_probe_normal_lane_public_api_tests.rs"]
mod public_api_tests;
