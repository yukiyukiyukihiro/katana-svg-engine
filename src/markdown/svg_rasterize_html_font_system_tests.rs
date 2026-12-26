use super::{
    MAX_SYSTEM_FONT_FAMILIES_PER_REQUEST, existing_system_font_paths, fontconfig_families_include,
    load_requested_system_font_families, load_system_font_paths, named_font_paths,
    parse_fontconfig_font_paths, parse_fontconfig_output, requested_system_font_families,
};
use resvg::usvg;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    process::{ExitStatus, Output},
};

#[test]
fn fontconfig_family_match_requires_the_exact_requested_family() {
    assert!(fontconfig_families_include(
        "Courier New,Courier",
        "courier new"
    ));
    assert!(!fontconfig_families_include("Courier", "courier new"));
}

#[test]
fn fontconfig_parser_selects_only_exact_family_paths() {
    let paths = parse_fontconfig_font_paths(
        "Courier New\t/tmp/courier-new.ttf\nCourier\t/tmp/courier.ttf\nArial\t/tmp/arial.ttf\nCourier New,Courier\t/tmp/courier-new-bold.ttf\n",
        &["courier new", "arial"].into_iter().collect(),
    );

    assert_eq!(
        paths,
        [
            PathBuf::from("/tmp/courier-new-bold.ttf"),
            PathBuf::from("/tmp/courier-new.ttf"),
            PathBuf::from("/tmp/arial.ttf"),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn fontconfig_output_rejects_process_failures_and_invalid_utf8() {
    let failed = parse_fontconfig_output(
        Err(std::io::Error::other("fontconfig unavailable")),
        &["courier new"].into_iter().collect(),
    );
    assert!(failed.is_empty());

    let invalid_utf8 = parse_fontconfig_output(
        Ok(Output {
            status: ExitStatus::default(),
            stdout: vec![0xff],
            stderr: Vec::new(),
        }),
        &["courier new"].into_iter().collect(),
    );
    assert!(invalid_utf8.is_empty());
}

#[test]
fn fontconfig_output_selects_an_exact_family_from_a_successful_process() {
    let paths = parse_fontconfig_output(
        Ok(Output {
            status: ExitStatus::default(),
            stdout: b"Courier New\t/tmp/courier-new.ttf\nArial\t/tmp/arial.ttf\n".to_vec(),
            stderr: Vec::new(),
        }),
        &["courier new", "arial"].into_iter().collect(),
    );

    assert_eq!(
        paths,
        [
            PathBuf::from("/tmp/arial.ttf"),
            PathBuf::from("/tmp/courier-new.ttf"),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn system_font_path_loader_recovers_when_a_discovered_file_appears()
-> Result<(), Box<dyn std::error::Error>> {
    let bundled =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/NotoSans-Regular.ttf");
    let directory = tempfile::tempdir()?;
    let font = directory.path().join("NotoSans-Regular.ttf");
    let mut database = usvg::fontdb::Database::new();
    let mut loaded_paths = BTreeSet::new();

    load_system_font_paths(
        &mut database,
        BTreeSet::from([font.clone()]),
        &mut loaded_paths,
    );
    assert_eq!(database.faces().count(), 0);
    assert!(loaded_paths.is_empty());

    std::fs::copy(bundled, &font)?;
    load_system_font_paths(
        &mut database,
        BTreeSet::from([font.clone()]),
        &mut loaded_paths,
    );
    load_system_font_paths(&mut database, BTreeSet::from([font]), &mut loaded_paths);
    assert_eq!(database.faces().count(), 1);
    assert_eq!(loaded_paths.len(), 1);
    Ok(())
}

#[test]
fn named_font_discovery_selects_only_requested_file_backed_faces()
-> Result<(), Box<dyn std::error::Error>> {
    let font = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/NotoSans-Regular.ttf");
    let mut database = usvg::fontdb::Database::new();
    database.load_font_source(usvg::fontdb::Source::File(font.clone()));
    database.load_font_data(std::fs::read(&font)?);

    let paths = named_font_paths(&database, &["noto sans"].into_iter().collect());

    assert_eq!(paths, [font].into_iter().collect());
    assert!(named_font_paths(&database, &["Segoe UI"].into_iter().collect()).is_empty());
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn native_font_discovery_finds_macos_helvetica_without_fontconfig() {
    let paths = super::native_system_font_paths(&["Helvetica"].into_iter().collect());

    assert!(!paths.is_empty());
}

#[cfg(target_os = "windows")]
#[test]
fn native_font_discovery_finds_windows_segoe_ui_without_fontconfig() {
    let paths = super::native_system_font_paths(&["Segoe UI"].into_iter().collect());

    assert!(!paths.is_empty());
}

#[test]
fn existing_system_font_paths_discards_missing_paths() {
    let existing =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/NotoSans-Regular.ttf");
    let paths = existing_system_font_paths([
        existing.clone(),
        PathBuf::from("/krr-font-path-that-does-not-exist.ttf"),
    ]);

    assert_eq!(paths, [existing].into_iter().collect());
}

#[test]
fn system_font_resolution_bounds_one_request() {
    let mut families = (0..=MAX_SYSTEM_FONT_FAMILIES_PER_REQUEST)
        .map(|index| format!("krr-font-{index}"))
        .collect::<Vec<_>>();
    families.push("krr-font-0".to_string());

    let request = std::iter::once("").chain(families.iter().map(String::as_str));
    let requested = requested_system_font_families(request);

    assert_eq!(requested.len(), MAX_SYSTEM_FONT_FAMILIES_PER_REQUEST);
    assert!(!requested.contains(""));
    assert!(requested.contains("krr-font-0"));
    assert!(
        !requested.contains(&format!("krr-font-{MAX_SYSTEM_FONT_FAMILIES_PER_REQUEST}").as_str())
    );
}

#[test]
fn unknown_requested_families_do_not_register_a_font() {
    let mut database = usvg::fontdb::Database::new();

    load_requested_system_font_families(&mut database, ["krr-family-that-cannot-exist-7f0b"]);

    assert!(database.faces().next().is_none());
}

#[test]
fn empty_requested_families_leave_database_unchanged() {
    let mut database = usvg::fontdb::Database::new();
    load_requested_system_font_families(&mut database, ["", ""]);
    assert_eq!(database.faces().count(), 0);
}
