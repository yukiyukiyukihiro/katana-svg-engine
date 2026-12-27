use super::{
    BTreeSet, CORRECTION_ROOT, Case, Comparison, EXPECTED_BROWSER_NAME, EXPECTED_BROWSER_SHA256,
    EXPECTED_BROWSER_VERSION, EXPECTED_DEVICE_SCALE_FACTOR, EXPECTED_RENDER_HEIGHT,
    EXPECTED_RENDER_WIDTH, MORPHOLOGY_CASES, Manifest, ONE_AXIS_CASE, Path,
};

pub(super) fn validate_manifest(manifest: &Manifest) -> Result<(), String> {
    validate_manifest_at(
        manifest,
        Path::new(super::super::inventory::FIXTURE_ROOT)
            .join("tests")
            .as_path(),
        Path::new(CORRECTION_ROOT),
    )
}

pub(super) fn validate_manifest_at(
    manifest: &Manifest,
    upstream_root: &Path,
    correction_root: &Path,
) -> Result<(), String> {
    validate_metadata(manifest)?;
    if manifest.cases.len() != MORPHOLOGY_CASES.len() {
        return Err("browser correction case count mismatch".to_owned());
    }
    let mut inputs = BTreeSet::new();
    for case in &manifest.cases {
        validate_case_at(case, &mut inputs, upstream_root, correction_root)?;
    }
    if inputs.len() != MORPHOLOGY_CASES.len()
        || MORPHOLOGY_CASES
            .iter()
            .any(|input| !inputs.contains(*input))
    {
        return Err("browser correction case inventory mismatch".to_owned());
    }
    Ok(())
}

pub(super) fn validate_metadata(manifest: &Manifest) -> Result<(), String> {
    let browser = &manifest.browser;
    let render = &manifest.render;
    if manifest.schema != "krr-svg-browser-corrections-v1"
        || browser.name != EXPECTED_BROWSER_NAME
        || browser.version != EXPECTED_BROWSER_VERSION
        || browser.sha256 != EXPECTED_BROWSER_SHA256
        || render.width != EXPECTED_RENDER_WIDTH
        || render.height != EXPECTED_RENDER_HEIGHT
        || render.device_scale_factor != EXPECTED_DEVICE_SCALE_FACTOR
        || !render.transparent
    {
        return Err("browser correction metadata mismatch".to_owned());
    }
    Ok(())
}

pub(super) fn validate_case_at(
    case: &Case,
    inputs: &mut BTreeSet<String>,
    upstream_root: &Path,
    correction_root: &Path,
) -> Result<(), String> {
    if !MORPHOLOGY_CASES.contains(&case.input.as_str()) || !inputs.insert(case.input.clone()) {
        return Err("invalid or duplicate browser correction input".to_owned());
    }
    if case.comparison != expected_comparison(&case.input)? {
        return Err("browser correction comparison role mismatch".to_owned());
    }
    let input = Path::new(&case.input);
    let expected_reference = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| format!("{stem}.png"))
        .ok_or_else(|| "invalid browser correction input name".to_owned())?;
    if case.reference != expected_reference {
        return Err("browser correction reference path mismatch".to_owned());
    }
    verify_case_files(case, input, upstream_root, correction_root)
}

fn expected_comparison(input: &str) -> Result<Comparison, String> {
    if input == ONE_AXIS_CASE {
        Ok(Comparison::OneAxisContract)
    } else if MORPHOLOGY_CASES.contains(&input) {
        Ok(Comparison::BrowserPixels)
    } else {
        Err("invalid browser correction input".to_owned())
    }
}

pub(super) fn verify_case_files(
    case: &Case,
    input: &Path,
    upstream_root: &Path,
    correction_root: &Path,
) -> Result<(), String> {
    verify_file_sha256(&upstream_root.join(input), &case.input_sha256)?;
    verify_file_sha256(
        &upstream_root.join(input.with_extension("png")),
        &case.upstream_png_sha256,
    )?;
    let reference = correction_root.join(&case.reference);
    verify_file_sha256(&reference, &case.reference_sha256)?;
    verify_reference_dimensions(&reference)
}

fn verify_file_sha256(path: &Path, expected: &str) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    if super::super::inventory::hex_digest(&bytes) != expected {
        return Err(format!(
            "browser correction SHA mismatch: {}",
            path.display()
        ));
    }
    Ok(())
}

fn verify_reference_dimensions(path: &Path) -> Result<(), String> {
    let image = image::load_from_memory(&std::fs::read(path).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?;
    if image.width() != EXPECTED_RENDER_WIDTH || image.height() != EXPECTED_RENDER_HEIGHT {
        return Err(format!(
            "browser correction dimensions mismatch: {}",
            path.display()
        ));
    }
    Ok(())
}
