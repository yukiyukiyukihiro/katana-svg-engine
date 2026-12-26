use super::{CORRECTION_ROOT, Case, Manifest, validate_metadata, verify_case_files};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const MUTATED_BROWSER_NAME: &str = "other browser";
const MUTATED_BROWSER_VERSION: &str = "0.0.0";
const MUTATED_BROWSER_SHA256: &str = "0";
const TEST_WRONG_IMAGE_WIDTH: u32 = 1;
const TEST_WRONG_IMAGE_HEIGHT: u32 = 1;
const METADATA_INVALID_INCREMENT: u32 = 1;

#[path = "svg_engine_render_browser_reference_role_tests.rs"]
mod role_tests;

#[derive(Clone, Copy, Debug)]
enum MetadataMutation {
    Schema,
    BrowserName,
    BrowserVersion,
    BrowserSha,
    Width,
    Height,
    DeviceScaleFactor,
    Transparent,
}

#[derive(Clone, Copy, Debug)]
enum FileMutation {
    InputSha,
    UpstreamPngSha,
    ReferenceSha,
    MissingInput,
    MissingReference,
    InvalidPng,
    WrongDimensions,
}

struct CaseSandbox {
    _directory: TempDir,
    upstream_root: PathBuf,
    correction_root: PathBuf,
}

#[test]
fn browser_metadata_mutations_are_rejected() -> Result<(), String> {
    assert!(validate_metadata(&valid_manifest()?).is_ok());
    for mutation in [
        MetadataMutation::Schema,
        MetadataMutation::BrowserName,
        MetadataMutation::BrowserVersion,
        MetadataMutation::BrowserSha,
        MetadataMutation::Width,
        MetadataMutation::Height,
        MetadataMutation::DeviceScaleFactor,
        MetadataMutation::Transparent,
    ] {
        let mut manifest = valid_manifest()?;
        mutate_metadata(&mut manifest, mutation);
        assert!(validate_metadata(&manifest).is_err(), "{mutation:?}");
    }
    Ok(())
}

#[test]
fn case_files_reject_mutated_hash_missing_and_invalid_png_inputs() -> Result<(), String> {
    let manifest = valid_manifest()?;
    let case = manifest
        .cases
        .first()
        .ok_or("correction case missing")?
        .clone();
    let sandbox = case_sandbox(&case)?;
    verify_case_files(
        &case,
        Path::new(&case.input),
        &sandbox.upstream_root,
        &sandbox.correction_root,
    )?;
    for mutation in [
        FileMutation::InputSha,
        FileMutation::UpstreamPngSha,
        FileMutation::ReferenceSha,
        FileMutation::MissingInput,
        FileMutation::MissingReference,
        FileMutation::InvalidPng,
        FileMutation::WrongDimensions,
    ] {
        assert_file_mutation_rejected(case.clone(), mutation)?;
    }
    Ok(())
}

fn valid_manifest() -> Result<Manifest, String> {
    let bytes = std::fs::read(super::MANIFEST).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

fn mutate_metadata(manifest: &mut Manifest, mutation: MetadataMutation) {
    match mutation {
        MetadataMutation::Schema => manifest.schema.push_str("-changed"),
        MetadataMutation::BrowserName => manifest.browser.name = MUTATED_BROWSER_NAME.to_owned(),
        MetadataMutation::BrowserVersion => {
            manifest.browser.version = MUTATED_BROWSER_VERSION.to_owned();
        }
        MetadataMutation::BrowserSha => manifest.browser.sha256 = MUTATED_BROWSER_SHA256.to_owned(),
        MetadataMutation::Width => manifest.render.width += METADATA_INVALID_INCREMENT,
        MetadataMutation::Height => manifest.render.height += METADATA_INVALID_INCREMENT,
        MetadataMutation::DeviceScaleFactor => {
            manifest.render.device_scale_factor += METADATA_INVALID_INCREMENT;
        }
        MetadataMutation::Transparent => manifest.render.transparent = false,
    }
}

#[path = "svg_engine_render_browser_reference_unit_files_tests.rs"]
mod files;
use files::{assert_file_mutation_rejected, case_sandbox};
