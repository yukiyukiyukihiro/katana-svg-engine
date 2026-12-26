use super::*;

fn assert_cached_html_face(
    database: &Arc<usvg::fontdb::Database>,
    base: usvg::fontdb::ID,
    expected: usvg::fontdb::ID,
    render_faces: &mut HashMap<HtmlFallbackKey, usvg::fontdb::ID>,
) {
    assert_eq!(
        cached_html_face(database, base, 'A', 400, false, render_faces),
        expected
    );
}

type RecoveryFixture = (
    Arc<usvg::fontdb::Database>,
    usvg::fontdb::ID,
    usvg::fontdb::ID,
    Vec<u8>,
    std::path::PathBuf,
);

fn recovery_fixture(missing_base: bool) -> Result<RecoveryFixture, Box<dyn std::error::Error>> {
    let bundled = bundled_font_db();
    let original = bundled.faces().next().ok_or("bundled face missing")?;
    let bytes = bundled
        .with_face_data(original.id, |data, _| data.to_vec())
        .ok_or("bundled data missing")?;
    let path = std::env::temp_dir().join(format!(
        "krr-glyph-recovery-{}-{missing_base}.ttf",
        std::process::id()
    ));
    let mut database = usvg::fontdb::Database::new();
    let mut missing = original.clone();
    missing.source = usvg::fontdb::Source::File(path.clone());
    if !missing_base {
        let mut corrupt = original.clone();
        corrupt.source = usvg::fontdb::Source::Binary(Arc::new(vec![0; 32]));
        database.push_face_info(corrupt);
    }
    let recovered = database.push_face_info(missing);
    let fallback = database.push_face_info(original.clone());
    Ok((Arc::new(database), recovered, fallback, bytes, path))
}

#[test]
fn missing_font_file_does_not_cache_the_fallback_choice() -> Result<(), Box<dyn std::error::Error>>
{
    let (database, base, fallback, bytes, path) = recovery_fixture(true)?;
    let mut render_faces = HashMap::new();
    assert_cached_html_face(&database, base, fallback, &mut render_faces);
    assert_eq!(render_faces.len(), 1);
    assert_cached_html_face(&database, base, fallback, &mut render_faces);
    std::fs::write(&path, bytes)?;
    assert_cached_html_face(&database, base, fallback, &mut render_faces);
    let mut next_render_faces = HashMap::new();
    let recovered = cached_html_face(&database, base, 'A', 400, false, &mut next_render_faces);
    std::fs::remove_file(path)?;
    assert_eq!(recovered, base);
    assert_eq!(next_render_faces.len(), 1);
    Ok(())
}

#[test]
fn unavailable_fallback_candidate_is_retried_after_its_file_returns()
-> Result<(), Box<dyn std::error::Error>> {
    let (database, candidate, fallback, bytes, path) = recovery_fixture(false)?;
    let base = database.faces().next().ok_or("base missing")?.id;
    let mut render_faces = HashMap::new();
    assert_cached_html_face(&database, base, fallback, &mut render_faces);
    assert_eq!(render_faces.len(), 1);
    std::fs::write(&path, bytes)?;
    assert_cached_html_face(&database, base, fallback, &mut render_faces);
    let mut next_render_faces = HashMap::new();
    let recovered = cached_html_face(&database, base, 'A', 400, false, &mut next_render_faces);
    std::fs::remove_file(path)?;
    assert_eq!(recovered, candidate);
    assert_eq!(next_render_faces.len(), 1);
    Ok(())
}
