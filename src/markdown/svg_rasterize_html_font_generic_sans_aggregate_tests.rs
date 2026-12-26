use super::{Database, diagnostic_lf_coverage, diagnostic_resolved_runs, diagnostic_run_reports};
use resvg::usvg::fontdb::Source;
use std::sync::Arc;

#[test]
fn aggregate_font_probe_rejects_a_database_without_a_base_face() {
    let database = Arc::new(Database::new());
    let result = diagnostic_resolved_runs(&database, "Arial", "Example");
    assert_eq!(
        result.err().as_deref(),
        Some("could not resolve the diagnostic base face and runs")
    );
}

#[test]
fn repeated_font_runs_share_line_metrics_but_keep_each_text_run() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(include_bytes!("../../assets/fonts/NotoSans-Regular.ttf").to_vec());
    let id = database.faces().next().ok_or("fixture has no face")?.id;
    let (single, faces, ascent, descent) =
        diagnostic_run_reports(&database, vec![(id, "A".into())])?;
    let (repeated, repeated_faces, repeated_ascent, repeated_descent) =
        diagnostic_run_reports(&database, vec![(id, "A".into()), (id, "B".into())])?;
    assert_eq!(single.len(), 1);
    assert_eq!(repeated.len(), 2);
    assert_eq!(repeated[1]["text"], "B");
    assert_eq!(faces, repeated_faces);
    assert_eq!((ascent, descent), (repeated_ascent, repeated_descent));
    Ok(())
}

#[test]
fn font_coverage_counts_registered_face_with_missing_file() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let missing = directory.path().join("missing.ttf");
    let retained = directory.path().join("retained.ttf");
    let moved = directory.path().join("moved.ttf");
    let bytes = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
    std::fs::write(&missing, bytes)?;
    std::fs::write(&retained, bytes)?;
    let mut database = Database::new();
    assert_eq!(
        database
            .load_font_source(Source::File(missing.clone()))
            .len(),
        1
    );
    assert_eq!(database.load_font_source(Source::File(retained)).len(), 1);
    std::fs::rename(&missing, &moved)?;
    let (_, inspected, total) = diagnostic_lf_coverage(&database)?;
    assert_eq!((inspected, total), (1, 2));
    std::fs::rename(moved, missing)?;
    let (_, inspected, total) = diagnostic_lf_coverage(&database)?;
    assert_eq!((inspected, total), (2, 2));
    Ok(())
}
