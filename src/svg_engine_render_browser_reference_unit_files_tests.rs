use super::{
    CORRECTION_ROOT, Case, CaseSandbox, FileMutation, Path, PathBuf, TEST_WRONG_IMAGE_HEIGHT,
    TEST_WRONG_IMAGE_WIDTH, verify_case_files,
};

pub(super) fn assert_file_mutation_rejected(
    case: Case,
    mutation: FileMutation,
) -> Result<(), String> {
    let sandbox = case_sandbox(&case)?;
    let mut case = case;
    apply_file_mutation(&mut case, &sandbox, mutation)?;
    assert!(
        verify_case_files(
            &case,
            Path::new(&case.input),
            &sandbox.upstream_root,
            &sandbox.correction_root
        )
        .is_err(),
        "{mutation:?}"
    );
    Ok(())
}

pub(super) fn case_sandbox(case: &Case) -> Result<CaseSandbox, String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let upstream_root = directory.path().join("upstream/tests");
    let correction_root = directory.path().join("corrections");
    copy_fixture(
        &original_input_path(&case.input),
        &upstream_root.join(&case.input),
    )?;
    copy_fixture(
        &original_input_path(&case.input).with_extension("png"),
        &upstream_root.join(Path::new(&case.input).with_extension("png")),
    )?;
    copy_fixture(
        &Path::new(CORRECTION_ROOT).join(&case.reference),
        &correction_root.join(&case.reference),
    )?;
    Ok(CaseSandbox {
        _directory: directory,
        upstream_root,
        correction_root,
    })
}

fn original_input_path(input: &str) -> PathBuf {
    Path::new(super::super::super::inventory::FIXTURE_ROOT)
        .join("tests")
        .join(input)
}

fn copy_fixture(source: &Path, destination: &Path) -> Result<(), String> {
    let parent = destination
        .parent()
        .ok_or("fixture destination has no parent")?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    std::fs::copy(source, destination)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn apply_file_mutation(
    case: &mut Case,
    sandbox: &CaseSandbox,
    mutation: FileMutation,
) -> Result<(), String> {
    let input = sandbox.upstream_root.join(&case.input);
    let original_png = sandbox
        .upstream_root
        .join(Path::new(&case.input).with_extension("png"));
    let reference = sandbox.correction_root.join(&case.reference);
    match mutation {
        FileMutation::InputSha => {
            std::fs::write(input, b"changed source").map_err(|error| error.to_string())?
        }
        FileMutation::UpstreamPngSha => std::fs::write(original_png, b"changed original png")
            .map_err(|error| error.to_string())?,
        FileMutation::ReferenceSha => std::fs::write(reference, b"changed corrected png")
            .map_err(|error| error.to_string())?,
        FileMutation::MissingInput => {
            std::fs::remove_file(input).map_err(|error| error.to_string())?
        }
        FileMutation::MissingReference => {
            std::fs::remove_file(reference).map_err(|error| error.to_string())?
        }
        FileMutation::InvalidPng => replace_reference(case, &reference, b"not a PNG")?,
        FileMutation::WrongDimensions => replace_reference(case, &reference, &wrong_size_png()?)?,
    }
    Ok(())
}

fn replace_reference(case: &mut Case, path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|error| error.to_string())?;
    case.reference_sha256 = super::super::super::inventory::hex_digest(bytes);
    Ok(())
}

fn wrong_size_png() -> Result<Vec<u8>, String> {
    let pixmap = tiny_skia::Pixmap::new(TEST_WRONG_IMAGE_WIDTH, TEST_WRONG_IMAGE_HEIGHT)
        .ok_or("failed to allocate test pixmap")?;
    pixmap.encode_png().map_err(|error| error.to_string())
}
