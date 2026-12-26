use super::*;

#[test]
fn transient_font_fixture_requires_an_existing_directory() -> Result<(), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let absent = directory.path().join("not-created");
    let expected = std::fs::metadata(&absent)
        .err()
        .ok_or("fixture directory must be absent")?;
    assert_eq!(expected.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(
        source_fixture::transient_database(&absent).err().as_deref(),
        Some(expected.to_string().as_str())
    );
    assert!(!absent.exists());
    Ok(())
}

#[test]
fn local_missing_source_guard_accepts_binary_and_rejects_transient_shared_file()
-> Result<(), String> {
    let temp = tempfile::tempdir().map_err(|error| error.to_string())?;
    let missing = temp.path().join("missing.ttf");
    let binary = source_fixture::binary_database();
    assert!(
        binary
            .faces()
            .any(|face| matches!(face.source, Source::Binary(_)))
    );
    let scope = Scope::enter(binary, Arc::new(CreationProof::default()), missing.clone())?;
    drop(scope);
    let (shared, shared_proof, _font_fixture) = source_fixture::transient_database(temp.path())?;
    assert!(
        shared
            .faces()
            .any(|face| matches!(face.source, Source::SharedFile(_, _)))
    );
    let error = Scope::enter(shared, shared_proof, missing)
        .err()
        .ok_or("shared font source unexpectedly accepted")?;
    assert_eq!(error, "shared font source is not fixture-local");
    Ok(())
}

#[test]
fn replacement_io_failure_preserves_selected_font() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let selected = directory.path().join("selected.ttf");
    let replacement = directory.path().join("replacement.ttf");
    let staging = selected.with_extension("admission-replacement");
    let selected_bytes = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
    let replacement_bytes = include_bytes!(
        "../../tests/svg-engine-fixtures/upstream/resvg/tests/fonts/MPLUS1p-Regular.ttf"
    );
    std::fs::write(&selected, selected_bytes)?;
    assert!(
        fixture_support::replace_selected_font(&selected, &replacement)
            .is_err_and(|error| error.starts_with("open copied public replacement font"))
    );
    assert_eq!(std::fs::read(&selected)?, selected_bytes.as_slice());
    assert!(!staging.try_exists()?);

    std::fs::write(&replacement, replacement_bytes)?;
    std::fs::write(&staging, selected_bytes)?;
    assert!(
        fixture_support::replace_selected_font(&selected, &replacement)
            .is_err_and(|error| error.starts_with("create local replacement staging file"))
    );
    assert_eq!(std::fs::read(&selected)?, selected_bytes.as_slice());
    assert_eq!(std::fs::read(&staging)?, selected_bytes.as_slice());
    Ok(())
}

#[test]
fn replacement_rejects_directories_as_font_files() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let source_directory = directory.path().join("source.ttf");
    let selected = directory.path().join("selected.ttf");
    let bytes = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
    std::fs::create_dir(&source_directory)?;
    std::fs::write(&selected, bytes)?;
    assert!(
        fixture_support::replace_selected_font(&selected, &source_directory)
            .is_err_and(|error| error.starts_with("copy local replacement bytes"))
    );
    assert_eq!(std::fs::read(&selected)?, bytes.as_slice());

    let destination_directory = directory.path().join("destination.ttf");
    std::fs::create_dir(&destination_directory)?;
    let sentinel = destination_directory.join("keep.ttf");
    std::fs::write(&sentinel, bytes)?;
    assert!(
        fixture_support::replace_selected_font(&destination_directory, &selected)
            .is_err_and(|error| error.starts_with("replace local selected font"))
    );
    assert_eq!(std::fs::read(&sentinel)?, bytes.as_slice());
    Ok(())
}
