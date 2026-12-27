/* Copyright 2023 the Resvg Authors
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use serde_json::Value;
use sha2::{Digest, Sha256};

const FIXTURE_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream"
);
const FONT_DIRECTORY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/svg-engine-fixtures/upstream/resvg/tests/fonts"
);
const VENDORED_PROVENANCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/vendor/svg-engine/PROVENANCE.json"
);

struct Inventory {
    count: usize,
    bytes: u64,
    sha256: String,
}

#[path = "svg_engine_writer_fixture_cases_tests.rs"]
mod fixture_cases;

fn inventory(directory: &Path) -> Result<Inventory, String> {
    let files = inventory_files(directory)?;
    let count = files.len();
    let mut bytes = 0_u64;
    let mut rows = String::new();
    for path in &files {
        let relative = path
            .strip_prefix(directory)
            .map_err(error_string)?
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read(path).map_err(error_string)?;
        bytes = bytes
            .checked_add(u64::try_from(content.len()).map_err(error_string)?)
            .ok_or("fixture inventory byte count overflow")?;
        rows.push_str(&format!(
            "{relative}\t{}\t{}\n",
            content.len(),
            hex_digest(&content)
        ));
    }
    Ok(Inventory {
        count,
        bytes,
        sha256: hex_digest(rows.as_bytes()),
    })
}

fn inventory_files(directory: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let mut files = BTreeSet::new();
    collect_files(directory, &mut files)?;
    Ok(files)
}

fn collect_files(directory: &Path, files: &mut BTreeSet<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(error_string)? {
        let entry = entry.map_err(error_string)?;
        let path = entry.path();
        let kind = entry.file_type().map_err(error_string)?;
        if kind.is_dir() {
            collect_files(&path, files)?;
        } else if kind.is_file() {
            files.insert(path);
        } else {
            return Err(format!(
                "unsupported fixture entry type: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn read_json(path: &Path) -> Result<Value, String> {
    serde_json::from_slice(&fs::read(path).map_err(error_string)?).map_err(error_string)
}

fn digest_file(path: &Path) -> Result<String, String> {
    Ok(hex_digest(&fs::read(path).map_err(error_string)?))
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn required_str<'a>(value: &'a Value, field: &str) -> Result<&'a str, String> {
    value[field]
        .as_str()
        .ok_or_else(|| format!("provenance field {field} must be a string"))
}

fn error_string(error: impl std::fmt::Display) -> String {
    error.to_string()
}
