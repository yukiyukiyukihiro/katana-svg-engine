use super::super::{FONT, binary_database, counted_options, first_face, select};
use super::*;
use resvg::usvg::fontdb::{Database, ID, Source};
use std::sync::atomic::{AtomicUsize, Ordering};

const FILE_PATH_COUNT: usize = 257;
const SFNT_TABLE_COUNT_OFFSET: usize = 4;
const SFNT_TABLE_COUNT_LOW_OFFSET: usize = 5;
const TTC_HEADER_SIZE: usize = 20;
const TTC_FACE_COUNT: u32 = 2;
const SFNT_TABLE_DIRECTORY_OFFSET: usize = 12;
const SFNT_TABLE_RECORD_SIZE: usize = 16;
const SFNT_TABLE_OFFSET_FIELD: usize = 8;
const SFNT_OFFSET_BYTE_WIDTH: usize = 4;

struct FontDirectory {
    root: std::path::PathBuf,
    _owner: tempfile::TempDir,
}

impl FontDirectory {
    fn create() -> TestResult<Self> {
        let owner = tempfile::Builder::new()
            .prefix("krr-selector-boundary-")
            .tempdir()?;
        Ok(Self {
            root: owner.path().to_path_buf(),
            _owner: owner,
        })
    }

    fn font_path(&self, index: usize) -> std::path::PathBuf {
        self.root.join(format!("font-{index}.ttf"))
    }
}

fn database_with_257_file_paths(
    directory: &FontDirectory,
) -> TestResult<(std::path::PathBuf, Arc<Database>)> {
    let first_path = directory.font_path(0);
    std::fs::write(&first_path, FONT)?;
    let mut database = Database::new();
    database.load_font_source(Source::File(first_path.clone()));
    for index in 1..FILE_PATH_COUNT {
        let path = directory.font_path(index);
        std::fs::hard_link(&first_path, &path)?;
        database.load_font_source(Source::File(path));
    }
    Ok((first_path, Arc::new(database)))
}

fn duplicate_sfnt_as_two_face_ttc(sfnt: &[u8]) -> TestResult<Vec<u8>> {
    let table_count = u16::from_be_bytes([
        sfnt[SFNT_TABLE_COUNT_OFFSET],
        sfnt[SFNT_TABLE_COUNT_LOW_OFFSET],
    ]) as usize;
    let second_offset = TTC_HEADER_SIZE + sfnt.len();
    let mut ttc = Vec::with_capacity(second_offset + sfnt.len());
    ttc.extend_from_slice(b"ttcf");
    ttc.extend_from_slice(&[0, 1, 0, 0]);
    ttc.extend_from_slice(&TTC_FACE_COUNT.to_be_bytes());
    ttc.extend_from_slice(&(TTC_HEADER_SIZE as u32).to_be_bytes());
    ttc.extend_from_slice(&(second_offset as u32).to_be_bytes());
    append_sfnt_face(&mut ttc, sfnt, table_count, TTC_HEADER_SIZE)?;
    append_sfnt_face(&mut ttc, sfnt, table_count, second_offset)?;
    Ok(ttc)
}

fn append_sfnt_face(
    ttc: &mut Vec<u8>,
    sfnt: &[u8],
    table_count: usize,
    file_offset: usize,
) -> TestResult<()> {
    let start = ttc.len();
    ttc.extend_from_slice(sfnt);
    for table in 0..table_count {
        let offset_field = start
            + SFNT_TABLE_DIRECTORY_OFFSET
            + table * SFNT_TABLE_RECORD_SIZE
            + SFNT_TABLE_OFFSET_FIELD;
        let old_offset = u32::from_be_bytes(
            ttc.get(offset_field..offset_field + SFNT_OFFSET_BYTE_WIDTH)
                .ok_or("malformed SFNT table directory")?
                .try_into()?,
        );
        ttc[offset_field..offset_field + SFNT_OFFSET_BYTE_WIDTH]
            .copy_from_slice(&(old_offset + file_offset as u32).to_be_bytes());
    }
    Ok(())
}

fn two_face_file_database() -> TestResult<(FontDirectory, std::path::PathBuf, Arc<Database>)> {
    let directory = FontDirectory::create()?;
    let path = directory.root.join("two-faces.ttc");
    std::fs::write(&path, duplicate_sfnt_as_two_face_ttc(FONT)?)?;
    let mut font_database = Database::new();
    font_database.load_font_source(Source::File(path.clone()));
    Ok((directory, path, Arc::new(font_database)))
}

fn assert_two_faces_from_path(database: &Database, path: &std::path::Path) -> ID {
    let faces: Vec<_> = database.faces().collect();
    assert_eq!(faces.len(), 2);
    assert!(
        faces
            .iter()
            .all(|face| { matches!(&face.source, Source::File(face_path) if face_path == path) })
    );
    faces[0].id
}

type TwoFaceSelection = (Option<ID>, Option<ID>);
type TwoFaceSelectionOutcome = (TwoFaceSelection, usize, usize);

fn run_two_face_mutating_selection(
    path: &std::path::Path,
    options: &mut usvg::Options<'_>,
    database: &Arc<Database>,
    calls: &Arc<AtomicUsize>,
) -> TestResult<TwoFaceSelectionOutcome> {
    let attempts = AtomicUsize::new(0);
    let mut mutation = Ok(());
    let result = super::super::super::super::with_validated_tree_parse(|| {
        attempts.fetch_add(1, Ordering::Relaxed);
        let first = select(options, database, 'x', &[]);
        let repeated = select(options, database, 'x', &[]);
        if attempts.load(Ordering::Relaxed) == 1 {
            mutation = std::fs::write(path, b"changed collection generation");
        }
        (first, repeated)
    });
    mutation?;
    Ok((
        result,
        calls.load(Ordering::Relaxed),
        attempts.load(Ordering::Relaxed),
    ))
}

fn assert_two_face_selection(
    result: &TwoFaceSelection,
    selector_calls: usize,
    attempts: usize,
    expected_calls: usize,
    expected_attempts: usize,
    expected_face: ID,
) {
    assert_eq!(selector_calls, expected_calls);
    assert_eq!(result.0, result.1);
    assert_eq!(result.0, Some(expected_face));
    assert_eq!(attempts, expected_attempts);
}

#[path = "svg_rasterize_text_fallback_memo_boundary_database_tests.rs"]
mod database_tests;
