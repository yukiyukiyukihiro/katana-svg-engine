use super::{Digest, FIXTURE_DIRECTORY, FIXTURE_MANIFEST, Path, Sha256, Value, fs};

const FIXTURE_FILES: [(&str, &str, &str, u64); 3] = [
    (
        "colr_1.ttf",
        "tests/fonts/colr_1.ttf",
        "0441303144c314d46ee12cf9742f1dd3fcbcb42700e7c51dba7b1b689c1dd1d7",
        21_568,
    ),
    (
        "colr_1_variable.ttf",
        "tests/fonts/colr_1_variable.ttf",
        "1e861480ba54c411af09d600e9b0ecf8deb15b8c2929589ac5a84f2038332c18",
        53_096,
    ),
    (
        "LICENSE",
        "tests/fonts/colr_1_LICENSE",
        "58d1e17ffe5109a7ae296caafcadfdbe6a7d176f0bc4ab01e12a689b0499d8bd",
        11_357,
    ),
];

const MANIFEST_METADATA: [(&str, &str); 7] = [
    ("schema", "krr-svg-colr-test-fonts-v1"),
    ("sourcePackage", "ttf-parser"),
    ("sourceVersion", "0.25.1"),
    ("sourceRepository", "https://github.com/harfbuzz/ttf-parser"),
    ("sourceCommit", "56c33b910b03ca152f78363ec471c5dfd97c3069"),
    (
        "originalProject",
        "https://github.com/googlefonts/color-fonts",
    ),
    ("license", "Apache-2.0"),
];
pub(super) fn read_and_verify_manifest() -> Result<Value, String> {
    let path = fixture_path(FIXTURE_MANIFEST);
    let raw = fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let manifest: Value = serde_json::from_str(&raw).map_err(|error| error.to_string())?;
    for (field, expected) in MANIFEST_METADATA {
        if manifest[field].as_str() != Some(expected) {
            return Err(format!(
                "COLR fixture manifest metadata mismatch for {field}"
            ));
        }
    }
    for (name, _, _, _) in FIXTURE_FILES {
        verify_manifest_file(&manifest, name)?;
    }
    Ok(manifest)
}

pub(super) fn verify_manifest_file(manifest: &Value, name: &str) -> Result<(), String> {
    let files = manifest["files"]
        .as_array()
        .ok_or("COLR fixture manifest files must be an array")?;
    let record = files
        .iter()
        .find(|entry| entry["path"].as_str() == Some(name))
        .ok_or_else(|| format!("COLR fixture manifest lacks {name}"))?;
    let (source_path, expected, expected_bytes) = FIXTURE_FILES
        .iter()
        .find(|(path, _, _, _)| *path == name)
        .map(|(_, source, digest, bytes)| (*source, *digest, *bytes))
        .ok_or_else(|| format!("unrecognized COLR fixture file {name}"))?;
    verify_manifest_file_record(record, name, source_path, expected, expected_bytes)?;
    verify_fixture_bytes(name, expected, expected_bytes)
}

fn verify_manifest_file_record(
    record: &Value,
    name: &str,
    source_path: &str,
    expected: &str,
    expected_bytes: u64,
) -> Result<(), String> {
    if record["sourcePath"].as_str() != Some(source_path) {
        return Err(format!("COLR fixture source path mismatch for {name}"));
    }
    let recorded_sha = record["sha256"]
        .as_str()
        .ok_or_else(|| format!("COLR fixture manifest SHA missing for {name}"))?;
    if recorded_sha != expected || record["bytes"].as_u64() != Some(expected_bytes) {
        return Err(format!("COLR fixture manifest record mismatch for {name}"));
    }
    Ok(())
}

fn verify_fixture_bytes(name: &str, expected: &str, expected_bytes: u64) -> Result<(), String> {
    let path = fixture_path(name);
    if fs::metadata(&path)
        .map_err(|error| error.to_string())?
        .len()
        != expected_bytes
    {
        return Err(format!("COLR fixture byte count mismatch for {name}"));
    }
    let actual = Sha256::digest(fs::read(&path).map_err(|error| error.to_string())?);
    let actual = actual
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if actual != expected {
        return Err(format!("COLR fixture SHA mismatch for {name}"));
    }
    Ok(())
}

pub(super) fn fixture_path(name: &str) -> std::path::PathBuf {
    Path::new(FIXTURE_DIRECTORY).join(name)
}
