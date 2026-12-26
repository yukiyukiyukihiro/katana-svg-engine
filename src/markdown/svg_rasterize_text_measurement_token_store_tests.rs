use super::super::super::HtmlFontRequest;
use super::super::super::font::{FontSourceGeneration, font_source_generation};
use resvg::usvg::fontdb::{Database, Source};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

const FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
const MAX_STORED_TOKENS: usize = 8;
const OVERSIZED_FAMILY_COUNT: usize = 3000;
const OVERSIZED_FAMILY_WIDTH: usize = 100;
const AGGREGATE_FAMILY_COUNT: usize = 500;
const AGGREGATE_FAMILY_WIDTH: usize = 80;

type TestResult<T> = Result<T, String>;
type FontGenerations = Vec<(resvg::usvg::fontdb::ID, FontSourceGeneration)>;
type Fixture = (Arc<Database>, FontGenerations, TempFont);

struct TempFont(PathBuf);

impl Drop for TempFont {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn database_with_file() -> TestResult<Fixture> {
    let index = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "krr-token-store-{}-{index}.ttf",
        std::process::id()
    ));
    std::fs::write(&path, FONT_BYTES).map_err(|error| error.to_string())?;
    let mut database = Database::new();
    database.load_font_source(Source::File(path.clone()));
    let database = Arc::new(database);
    let generations = database
        .faces()
        .map(|face| (face.id, font_source_generation(&database, face.id)))
        .collect();
    Ok((database, generations, TempFont(path)))
}

fn request(label: &str) -> HtmlFontRequest {
    HtmlFontRequest::from_text(label, "A")
}

fn aggregate_request(index: usize) -> HtmlFontRequest {
    let family = (0..AGGREGATE_FAMILY_COUNT)
        .map(|name| {
            format!(
                "aggregate-{index}-{name:0width$}",
                width = AGGREGATE_FAMILY_WIDTH
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    HtmlFontRequest::from_text(&family, "A")
}

fn build(
    request: &HtmlFontRequest,
    database: Arc<Database>,
    generations: FontGenerations,
) -> TestResult<(super::super::HtmlTextMeasurementToken, usize)> {
    super::TokenStore::build_token(request, database, generations)
        .ok_or_else(|| "real token construction unexpectedly rejected".to_string())
}

#[test]
fn oversized_normalized_request_is_rejected_by_real_accounting() -> TestResult<()> {
    let (database, generations, _path) = database_with_file()?;
    let family = (0..OVERSIZED_FAMILY_COUNT)
        .map(|index| format!("family-{index:0width$}", width = OVERSIZED_FAMILY_WIDTH))
        .collect::<Vec<_>>()
        .join(",");
    let request = HtmlFontRequest::from_text(&family, "A");
    assert!(super::TokenStore::build_token(&request, database, generations).is_none());
    Ok(())
}

#[test]
fn direct_generation_match_rejects_an_expired_database() -> TestResult<()> {
    let (database, generations, _path) = database_with_file()?;
    let request = request("Noto Sans");
    let (token, _) = build(&request, Arc::clone(&database), generations.clone())?;
    drop(database);
    let (replacement, _, _replacement_path) = database_with_file()?;
    assert!(!super::same_database_and_generations(
        &token,
        &replacement,
        &generations
    ));
    Ok(())
}

#[path = "svg_rasterize_text_measurement_token_store_identity_tests.rs"]
mod identity_tests;
