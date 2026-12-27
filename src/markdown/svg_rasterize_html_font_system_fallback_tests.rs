use super::super::sources::load_font_paths;
use super::{load_system_font_paths, usvg};
use katana_render_support::process::ProcessService;
use std::collections::BTreeSet;
use std::io::Write;
use std::sync::{Arc, Mutex};

#[test]
fn both_missing_font_routes_report_the_resolution_failure() -> Result<(), Box<dyn std::error::Error>>
{
    const CASE: &str = "markdown::svg_rasterize::font::html::system::fallback_tests::both_missing_font_routes_report_the_resolution_failure";
    if !ProcessService::enter_isolated_test_child("KRR_SVG_FONT_LOG_CHILD", CASE)? {
        return Ok(());
    }
    let messages = Arc::new(Mutex::new(Vec::new()));
    capture_debug_messages(Arc::clone(&messages))?;
    check_missing_sources()?;
    let actual = messages
        .lock()
        .map_err(|_| std::io::Error::other("log poisoned"))?;
    for prefix in [
        "書体のパスが解決できないため",
        "書体の絶対パスを解決できないため",
    ] {
        assert!(
            actual.iter().any(|line| line.starts_with(prefix)),
            "{actual:?}"
        );
    }
    Ok(())
}

fn capture_debug_messages(observed: Arc<Mutex<Vec<String>>>) -> Result<(), log::SetLoggerError> {
    env_logger::Builder::new()
        .is_test(true)
        .filter_level(log::LevelFilter::Debug)
        .format(move |buf, record| {
            let message = record.args().to_string();
            observed
                .lock()
                .map_err(|_| std::io::Error::other("log poisoned"))?
                .push(message.clone());
            writeln!(buf, "{message}")
        })
        .try_init()
}

fn check_missing_sources() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let missing = directory.path().join("missing.ttf");
    let mut database = usvg::fontdb::Database::new();
    assert_eq!(
        load_font_paths(&mut database, &[missing.to_str().ok_or("non UTF-8 path")?]),
        0
    );
    let mut loaded = BTreeSet::new();
    load_system_font_paths(&mut database, BTreeSet::from([missing]), &mut loaded);
    assert!(loaded.is_empty());
    assert!(database.faces().next().is_none());
    Ok(())
}
