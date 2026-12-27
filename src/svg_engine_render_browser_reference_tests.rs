use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const MANIFEST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/browser-corrections/morphology/manifest.json"
);
const CORRECTION_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/browser-corrections/morphology"
);
const MORPHOLOGY_CASES: [&str; 6] = [
    "filters/feMorphology/empty-radius.svg",
    "filters/feMorphology/negative-radius.svg",
    "filters/feMorphology/no-radius.svg",
    "filters/feMorphology/radius-with-too-many-values.svg",
    "filters/feMorphology/radius=10-0.svg",
    "filters/feMorphology/zero-radius.svg",
];
const ONE_AXIS_CASE: &str = "filters/feMorphology/radius=10-0.svg";
const EXPECTED_BROWSER_SHA256: &str =
    "031c93c5e822ffd8d22121bb41ed139fb6fcc4e96f6aa1f43ea31ec36fb9242c";
const EXPECTED_BROWSER_NAME: &str = "Chromium font observer";
const EXPECTED_BROWSER_VERSION: &str = "155.0.8059.85";
const EXPECTED_RENDER_WIDTH: u32 = 300;
const EXPECTED_RENDER_HEIGHT: u32 = 300;
const EXPECTED_DEVICE_SCALE_FACTOR: u32 = 1;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: String,
    browser: Browser,
    render: Render,
    cases: Vec<Case>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Browser {
    name: String,
    version: String,
    sha256: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Render {
    width: u32,
    height: u32,
    device_scale_factor: u32,
    transparent: bool,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Comparison {
    BrowserPixels,
    OneAxisContract,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Case {
    input: String,
    input_sha256: String,
    upstream_png_sha256: String,
    reference: String,
    reference_sha256: String,
    comparison: Comparison,
}

pub(super) fn verify_manifest() -> Result<(), String> {
    load_verified_manifest().map(|_| ())
}

pub(super) fn reference_png_path(input: &Path) -> Result<PathBuf, String> {
    let relative = canonical_fixture_relative_path(input)?;
    let Some(relative) = relative else {
        return Ok(input.with_extension("png"));
    };
    let relative = relative
        .to_str()
        .ok_or_else(|| "fixture path is not UTF-8".to_owned())?
        .replace('\\', "/");
    if !MORPHOLOGY_CASES.contains(&relative.as_str()) {
        return Ok(input.with_extension("png"));
    }
    let manifest = load_verified_manifest()?;
    let record = manifest
        .cases
        .iter()
        .find(|case| case.input == relative)
        .ok_or_else(|| format!("browser correction missing for {relative}"))?;
    Ok(Path::new(CORRECTION_ROOT).join(&record.reference))
}

pub(super) fn is_one_axis_contract(input: &Path) -> Result<bool, String> {
    let relative = canonical_fixture_relative_path(input)?;
    let Some(relative) = relative else {
        return Ok(false);
    };
    let relative = relative
        .to_str()
        .ok_or_else(|| "fixture path is not UTF-8".to_owned())?
        .replace('\\', "/");
    if !MORPHOLOGY_CASES.contains(&relative.as_str()) {
        return Ok(false);
    }
    let manifest = load_verified_manifest()?;
    let record = manifest
        .cases
        .iter()
        .find(|case| case.input == relative)
        .ok_or_else(|| format!("browser correction missing for {relative}"))?;
    Ok(record.comparison == Comparison::OneAxisContract)
}

fn canonical_fixture_relative_path(input: &Path) -> Result<Option<PathBuf>, String> {
    let root = Path::new(super::inventory::FIXTURE_ROOT)
        .join("tests")
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let input = input.canonicalize().map_err(|error| error.to_string())?;
    Ok(input.strip_prefix(root).ok().map(Path::to_path_buf))
}

fn load_verified_manifest() -> Result<Manifest, String> {
    let bytes = std::fs::read(MANIFEST).map_err(|error| error.to_string())?;
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    validate_manifest(&manifest)?;
    Ok(manifest)
}

#[path = "svg_engine_render_browser_reference_unit_tests.rs"]
mod unit_tests;

#[path = "svg_engine_render_browser_reference_metadata_tests.rs"]
mod metadata;
use metadata::{
    validate_case_at, validate_manifest, validate_manifest_at, validate_metadata, verify_case_files,
};
