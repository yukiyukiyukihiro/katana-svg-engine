use super::*;
use resvg::usvg::fontdb::{Database, ID, Source};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

const FONT: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
type ObservedSelections = Arc<Mutex<Vec<(char, Vec<ID>)>>>;
type SelectionResults = (Option<ID>, Option<ID>, Option<ID>, Option<ID>, Option<ID>);
type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

#[path = "svg_rasterize_text_fallback_memo_styled_tests.rs"]
mod styled_tests;

struct FontFile(std::path::PathBuf);

impl FontFile {
    fn create() -> TestResult<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "krr-selector-{}-{}.ttf",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, FONT)?;
        Ok(Self(path))
    }
}

impl Drop for FontFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn binary_database() -> Arc<Database> {
    let mut database = Database::new();
    database.load_font_source(Source::Binary(Arc::new(FONT.to_vec())));
    Arc::new(database)
}

fn file_database(path: &std::path::Path) -> Arc<Database> {
    let mut database = Database::new();
    database.load_font_source(Source::File(path.to_path_buf()));
    Arc::new(database)
}

fn first_face(database: &Database) -> TestResult<ID> {
    database
        .faces()
        .next()
        .map(|face| face.id)
        .ok_or_else(|| "test font has no face".into())
}

fn options_with(
    selector: impl Fn(char, &[ID], &mut Arc<Database>) -> Option<ID> + Send + Sync + 'static,
) -> usvg::Options<'static> {
    let mut options = usvg::Options::default();
    options.font_resolver.select_fallback = Box::new(selector);
    install(&mut options);
    options
}

fn select(
    options: &mut usvg::Options<'_>,
    database: &Arc<Database>,
    character: char,
    excluded: &[ID],
) -> Option<ID> {
    let mut database = Arc::clone(database);
    (options.font_resolver.select_fallback)(character, excluded, &mut database)
}

fn with_attempt<T>(mut operation: impl FnMut() -> T) -> T {
    super::super::font::with_validated_stamp_batch(|| super::with_attempt(&mut operation))
}

fn recording_options(
    calls: Arc<AtomicUsize>,
    observed: ObservedSelections,
) -> usvg::Options<'static> {
    options_with(move |character, excluded, database| {
        calls.fetch_add(1, Ordering::Relaxed);
        let mut entries = observed.lock().expect("selector observations poisoned");
        entries.push((character, excluded.to_vec()));
        drop(entries);
        if character == '∅' {
            None
        } else {
            excluded
                .first()
                .copied()
                .or_else(|| database.faces().next().map(|face| face.id))
        }
    })
}

fn selector_answers(
    options: &mut usvg::Options<'_>,
    database: &Arc<Database>,
    first: ID,
    second: ID,
) -> SelectionResults {
    let selected = select(options, database, 'あ', &[first, second]);
    let repeated = select(options, database, 'あ', &[first, second]);
    let reversed = select(options, database, 'あ', &[second, first]);
    let missing = select(options, database, '∅', &[]);
    let missing_again = select(options, database, '∅', &[]);
    (selected, repeated, reversed, missing, missing_again)
}

fn counted_options(calls: Arc<AtomicUsize>) -> usvg::Options<'static> {
    options_with(move |_, _, database| {
        calls.fetch_add(1, Ordering::Relaxed);
        database.faces().next().map(|face| face.id)
    })
}

#[path = "svg_rasterize_text_fallback_memo_scope_tests.rs"]
mod scope_tests;

#[path = "svg_rasterize_text_fallback_generation_tests.rs"]
mod generation_tests;

#[path = "svg_rasterize_text_fallback_memo_selection_tests.rs"]
mod selection_tests;
