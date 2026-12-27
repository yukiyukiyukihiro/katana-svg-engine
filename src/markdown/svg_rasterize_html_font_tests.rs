use super::{
    HtmlFontDatabaseCache, get_or_load_from_lock, html_font_memory_snapshot, parse_process_rss,
};
use crate::markdown::svg_rasterize::font::html::request::HtmlFontRequest;
use std::collections::VecDeque;
use std::process::Command;
use std::sync::Mutex;

#[test]
fn font_memory_snapshot_counts_shared_binary_source_once() -> Result<(), String> {
    let bytes = crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES;
    let mut database = resvg::usvg::fontdb::Database::new();
    database.load_font_data(bytes.to_vec());
    let duplicate = database.faces().next().ok_or("font face missing")?.clone();
    database.push_face_info(duplicate);
    let snapshot = html_font_memory_snapshot(&database);
    assert_eq!(snapshot.total_faces, database.len());
    assert_eq!(snapshot.owned_font_bytes, bytes.len());
    assert_eq!(snapshot.system_font_file_faces, 0);
    Ok(())
}

#[test]
fn process_rss_parser_rejects_command_failures_and_invalid_output()
-> Result<(), Box<dyn std::error::Error>> {
    let command_failure = Command::new("definitely-not-a-real-command-for-krr").output();
    assert!(parse_process_rss(command_failure).is_none());

    let invalid_utf8 = Command::new("sh").args(["-c", "printf '\\377'"]).output()?;
    assert!(parse_process_rss(Ok(invalid_utf8)).is_none());

    let invalid_number = Command::new("sh")
        .args(["-c", "printf 'not-a-number\\n'"])
        .output()?;
    assert!(parse_process_rss(Ok(invalid_number)).is_none());

    let nonzero_status = Command::new("sh").args(["-c", "exit 1"]).output()?;
    assert!(parse_process_rss(Ok(nonzero_status)).is_none());
    Ok(())
}

#[test]
fn font_database_helper_recovers_a_poisoned_local_cache() -> Result<(), Box<dyn std::error::Error>>
{
    let cache = Mutex::new(HtmlFontDatabaseCache {
        entries: VecDeque::new(),
    });
    let guard = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let poisoned = Err(std::sync::PoisonError::new(guard));
    let database = get_or_load_from_lock(
        poisoned,
        HtmlFontRequest::from_text("Noto Sans", "cache recovery"),
    );
    assert!(database.faces().next().is_some());
    Ok(())
}
