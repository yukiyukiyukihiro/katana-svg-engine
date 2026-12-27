use super::super::super::font_file_fixture::{self as shared_font_file_fixture, FontFileFixture};
use super::*;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

const BUNDLED_SANS_SERIF_FONT: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
type TestResult<T> = Result<T, Box<dyn std::error::Error>>;
static TEMP_FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn font_file_fixture() -> TestResult<FontFileFixture> {
    shared_font_file_fixture::create(temp_path("font", "ttf"), BUNDLED_SANS_SERIF_FONT)
}

struct TempDirectory(PathBuf);

impl TempDirectory {
    fn create() -> TestResult<Self> {
        let path = temp_path("batch", "dir");
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_path(prefix: &str, extension: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "krr-stamp-batch-{prefix}-{}-{}.{}",
        std::process::id(),
        TEMP_FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed),
        extension
    ))
}

fn fixture_stamp(fixture: &FontFileFixture) -> Option<FileStamp> {
    super::super::file_generation::file_source_stamp(&fixture.database, fixture.face_id).1
}

#[test]
fn panic_unwind_restores_batch_tls_for_nested_and_top_level_scopes() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    let fixture_is_durable = super::super::file_stamp_durable_reusable(&fixture.path);
    let mut calls = 0;
    let completed = with_validated_stamp_batch(|| {
        calls += 1;
        let stamp = fixture_stamp(&fixture);
        let nested = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_validated_stamp_batch(|| std::panic::resume_unwind(Box::new(())))
        }));
        (
            nested.is_err(),
            stamp.is_some(),
            cached_stamp(&fixture.path).is_some(),
            memo_usable(),
        )
    });
    assert_eq!(calls, 1);
    assert!(completed.0 && completed.1);
    assert_eq!(completed.2, fixture_is_durable);
    assert_eq!(completed.3, fixture_is_durable);
    let top_level = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        with_validated_stamp_batch(|| std::panic::resume_unwind(Box::new(())))
    }));
    assert!(top_level.is_err());
    assert!(ACTIVE_BATCH.with(|active| active.borrow().is_none()));
    Ok(())
}

#[test]
fn unavailable_file_within_scope_retries_without_memo() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    std::fs::remove_file(&fixture.path)?;
    let mut calls = 0;
    let result = with_validated_stamp_batch(|| {
        calls += 1;
        fixture_stamp(&fixture)
    });
    assert_eq!(calls, 2);
    assert!(result.is_none());
    assert!(ACTIVE_BATCH.with(|active| active.borrow().is_none()));
    Ok(())
}

#[test]
fn missing_batch_state_never_accepts_memoized_result() {
    let mut calls = 0;
    let result = with_validated_stamp_batch(|| {
        calls += 1;
        if calls == 1 {
            ACTIVE_BATCH.with(|active| active.replace(None));
        }
        calls
    });
    assert_eq!(result, 2);
    assert!(ACTIVE_BATCH.with(|active| active.borrow().is_none()));
}

#[test]
fn duplicate_path_retains_stamp_only_on_durable_filesystems() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    let mut calls = 0;
    let result = with_validated_stamp_batch(|| {
        calls += 1;
        let stamp = fixture_stamp(&fixture);
        if let Some(observed) = stamp.clone() {
            remember_stamp(&fixture.path, observed);
        }
        stamp
    });
    assert_eq!(calls, 1);
    assert_eq!(result, fixture_stamp(&fixture));
    Ok(())
}

#[path = "svg_rasterize_text_stamp_batch_weak_tests.rs"]
mod weak_tests;

#[path = "svg_rasterize_text_stamp_batch_mutation_scope_tests.rs"]
mod mutation_scope_tests;
