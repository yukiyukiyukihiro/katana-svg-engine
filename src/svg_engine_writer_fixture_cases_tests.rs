/* Copyright 2023 the Resvg Authors
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use super::{
    FIXTURE_ROOT, FONT_DIRECTORY, VENDORED_PROVENANCE, digest_file, error_string, inventory,
    inventory_files, read_json, required_str,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[test]
fn writer_fixtures_match_recorded_source_inventory_and_licenses() -> Result<(), String> {
    let provenance = read_json(&Path::new(FIXTURE_ROOT).join("PROVENANCE.json"))?;
    let vendor = read_json(Path::new(VENDORED_PROVENANCE))?;
    assert_eq!(
        required_str(&provenance, "sourceCommit")?,
        required_str(&vendor, "sourceCommit")?
    );
    verify_writer_cases(&provenance)?;
    verify_inventory(
        &provenance,
        "writerFixtures",
        &Path::new(FIXTURE_ROOT).join("usvg/tests/files"),
    )?;
    verify_inventory(&provenance, "fontFiles", Path::new(FONT_DIRECTORY))?;
    verify_licenses(&provenance, &vendor)
}

fn verify_writer_cases(provenance: &Value) -> Result<(), String> {
    let records = case_records(provenance)?;
    assert_eq!(records.len(), 31, "writer fixture case count");
    assert_eq!(mode_count(&records, "default"), 21);
    assert_eq!(mode_count(&records, "preserve-text"), 9);
    assert_eq!(mode_count(&records, "id-prefix"), 1);
    let actual = fixture_case_names(&Path::new(FIXTURE_ROOT).join("usvg/tests/files"))?;
    assert_eq!(
        actual,
        records.keys().cloned().collect(),
        "writer cases match provenance"
    );
    Ok(())
}

fn case_records(provenance: &Value) -> Result<BTreeMap<String, String>, String> {
    let cases = provenance["cases"]
        .as_array()
        .ok_or("provenance cases must be an array")?;
    let mut records = BTreeMap::new();
    for case in cases {
        let name = required_str(case, "name")?;
        let mode = required_str(case, "mode")?;
        validate_case_mode(case, name, mode)?;
        if records.insert(name.to_owned(), mode.to_owned()).is_some() {
            return Err(format!("duplicate writer case {name}"));
        }
    }
    Ok(records)
}

fn validate_case_mode(case: &Value, name: &str, mode: &str) -> Result<(), String> {
    if !["default", "preserve-text", "id-prefix"].contains(&mode) {
        return Err(format!("unsupported writer mode {mode} for {name}"));
    }
    if mode == "id-prefix" && case["value"].as_str() != Some("prefix-") {
        return Err("id-prefix case must use the recorded prefix- value".to_owned());
    }
    Ok(())
}

fn mode_count(records: &BTreeMap<String, String>, mode: &str) -> usize {
    records
        .values()
        .filter(|value| value.as_str() == mode)
        .count()
}

fn fixture_case_names(directory: &Path) -> Result<BTreeSet<String>, String> {
    let files = inventory_files(directory)?;
    assert_eq!(files.len(), 62, "writer input and expected file count");
    let mut names = BTreeSet::new();
    for path in files {
        if let Some(name) = input_case_name(&path)? {
            if !path
                .with_file_name(format!("{name}-expected.svg"))
                .is_file()
            {
                return Err(format!("writer expectation missing for {name}"));
            }
            names.insert(name);
        }
    }
    Ok(names)
}

fn input_case_name(path: &Path) -> Result<Option<String>, String> {
    let file = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or("writer filename is not UTF-8")?;
    if !file.ends_with(".svg") || file.ends_with("-expected.svg") {
        return Ok(None);
    }
    path.file_stem()
        .and_then(|value| value.to_str())
        .map(|name| Some(name.to_owned()))
        .ok_or_else(|| format!("writer case name is not UTF-8: {}", path.display()))
}

fn verify_inventory(provenance: &Value, field: &str, directory: &Path) -> Result<(), String> {
    let actual = inventory(directory)?;
    let record = &provenance[field];
    let count = usize::try_from(
        record["fileCount"]
            .as_u64()
            .ok_or("inventory fileCount missing")?,
    )
    .map_err(error_string)?;
    assert_eq!(actual.count, count, "{field} file count");
    assert_eq!(
        actual.bytes,
        record["byteCount"]
            .as_u64()
            .ok_or("inventory byteCount missing")?,
        "{field} byte count"
    );
    assert_eq!(
        actual.sha256,
        required_str(record, "inventorySha256")?,
        "{field} SHA-256"
    );
    Ok(())
}

fn verify_licenses(provenance: &Value, vendor: &Value) -> Result<(), String> {
    let manifest = provenance["licenseFiles"]
        .as_array()
        .ok_or("fixture licenseFiles must be an array")?;
    let vendor_licenses = vendor["licenses"]
        .as_array()
        .ok_or("vendor licenses must be an array")?;
    assert_eq!(manifest.len(), 2, "recorded license file count");
    for entry in manifest {
        verify_license_entry(entry, vendor_licenses)?;
    }
    Ok(())
}

fn verify_license_entry(entry: &Value, vendor_licenses: &[Value]) -> Result<(), String> {
    let relative = required_str(entry, "path")?;
    let actual = digest_file(&Path::new(FIXTURE_ROOT).join(relative))?;
    assert_eq!(
        actual,
        required_str(entry, "sha256")?,
        "fixture license {relative}"
    );
    let vendor = vendor_licenses
        .iter()
        .find(|item| item["destination"] == relative)
        .ok_or_else(|| format!("vendored provenance lacks license {relative}"))?;
    assert_eq!(
        actual,
        required_str(vendor, "transplantedSha256")?,
        "vendored license {relative}"
    );
    assert_eq!(
        actual,
        required_str(vendor, "sourceSha256")?,
        "upstream license {relative}"
    );
    Ok(())
}
