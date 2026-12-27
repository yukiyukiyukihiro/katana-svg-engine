use super::*;

const HASH_TABLE_METADATA_BYTES: usize = 16;
const MAX_GLYPH_CODEPOINTS: usize = 65_536;
const GLYPH_CACHE_LANES: usize = 4;
const MAX_FILE_GENERATION_ENTRIES: usize = 1_024;
const FILE_GENERATION_CACHE_LANES: usize = 2;
const CACHE_ENTRY_VARIANTS: usize = 2;

#[test]
fn same_style_file_fallback_change_rechecks_the_selected_face()
-> Result<(), Box<dyn std::error::Error>> {
    let (face, original, replacement) = cmap_font_fixture()?;
    let (path, _guard) = temp_font_file("selected", &original)?;
    let (database, base, file_face, stable_face) =
        fallback_file_database(face, &original, &replacement, &path);
    assert_eq!(
        html_font_runs(&database, base, "A", 400, false)[0].0,
        file_face
    );
    write_file_with_new_modified_time(&path, &replacement)?;
    assert_eq!(
        html_font_runs(&database, base, "A", 400, false)[0].0,
        stable_face
    );
    Ok(())
}

#[test]
fn same_style_file_base_change_rechecks_base_support() -> Result<(), Box<dyn std::error::Error>> {
    let (face, original, replacement) = cmap_font_fixture()?;
    let (path, _guard) = temp_font_file("base", &replacement)?;
    let (database, base, fallback) = base_file_database(face, &original, &path);
    assert_eq!(
        html_font_runs(&database, base, "A", 400, false)[0].0,
        fallback
    );
    write_file_with_new_modified_time(&path, &original)?;
    assert_eq!(html_font_runs(&database, base, "A", 400, false)[0].0, base);
    Ok(())
}

#[test]
fn same_style_missing_selected_file_rechecks_the_fallback() -> Result<(), Box<dyn std::error::Error>>
{
    let (face, original, replacement) = cmap_font_fixture()?;
    let (path, _guard) = temp_font_file("selected-missing", &original)?;
    let (database, base, file_face, stable_face) =
        fallback_file_database(face, &original, &replacement, &path);
    assert_eq!(
        html_font_runs(&database, base, "A", 400, false)[0].0,
        file_face
    );
    std::fs::remove_file(path)?;
    assert_eq!(
        html_font_runs(&database, base, "A", 400, false)[0].0,
        stable_face
    );
    Ok(())
}

#[test]
fn same_style_consulted_better_file_change_rechecks_the_winner()
-> Result<(), Box<dyn std::error::Error>> {
    let (face, original, unsupported) = cmap_font_fixture()?;
    let (path, _guard) = temp_font_file("better", &unsupported)?;
    let (database, base, better, lower) =
        better_file_database(face, &original, &unsupported, &path);
    assert_eq!(html_font_runs(&database, base, "A", 400, false)[0].0, lower);
    write_file_with_new_modified_time(&path, &original)?;
    assert_eq!(
        html_font_runs(&database, base, "A", 400, false)[0].0,
        better
    );
    Ok(())
}

#[test]
fn unavailable_source_generations_cannot_reuse_fallback_choices()
-> Result<(), Box<dyn std::error::Error>> {
    let empty = usvg::fontdb::Database::new();
    assert!(!font_source_generation(&empty, usvg::fontdb::ID::default()).reusable());
    let bundled = bundled_font_db();
    let mut face = bundled
        .faces()
        .next()
        .ok_or("bundled face missing")?
        .clone();
    let mut database = usvg::fontdb::Database::new();
    let missing = std::env::temp_dir().join(format!(
        "krr-fallback-missing-generation-{}.ttf",
        std::process::id()
    ));
    face.source = usvg::fontdb::Source::File(missing);
    let id = database.push_face_info(face);
    assert!(!font_source_generation(&database, id).reusable());
    Ok(())
}

#[test]
fn consulted_file_generations_are_bounded_and_fit_the_cache_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let (path, _guard) = temp_font_file("dependency-bound", b"file stamp")?;
    let mut face = bundled_font_db()
        .faces()
        .next()
        .ok_or("bundled face missing")?
        .clone();
    face.source = usvg::fontdb::Source::File(path);
    let mut database = usvg::fontdb::Database::new();
    let ids = (0..=MAX_FILE_DEPENDENCIES)
        .map(|_| database.push_face_info(face.clone()))
        .collect::<Vec<_>>();
    let database = Arc::new(database);
    let mut dependencies = super::super::FileGenerationDependencies::new();
    for id in ids {
        let generation = font_source_generation(&database, id);
        dependencies.observe(id, generation.clone(), generation);
    }
    assert_eq!(dependencies.entries.len(), MAX_FILE_DEPENDENCIES);
    assert!(!dependencies.reusable);
    assert_file_generation_memory_bound();
    Ok(())
}

fn assert_file_generation_memory_bound() {
    let dependency_size =
        std::mem::size_of::<(usvg::fontdb::ID, super::super::FontSourceGeneration)>();
    let dependencies = MAX_CACHED_HTML_FALLBACK_DATABASES
        * MAX_CACHED_HTML_FALLBACK_FACES
        * MAX_FILE_DEPENDENCIES
        * dependency_size;
    let cache_slots =
        MAX_CACHED_HTML_FALLBACK_DATABASES * MAX_CACHED_HTML_FALLBACK_FACES * CACHE_ENTRY_VARIANTS;
    let cache_entry_size = std::mem::size_of::<(HtmlFallbackKey, HtmlFallbackSelection)>();
    let fallback_map = cache_slots * (cache_entry_size + 1 + HASH_TABLE_METADATA_BYTES);
    let glyph_capacity = MAX_GLYPH_CODEPOINTS * GLYPH_CACHE_LANES;
    let glyph_table = MAX_CACHED_HTML_FALLBACK_DATABASES
        * (glyph_capacity * (std::mem::size_of::<(usvg::fontdb::ID, char, bool)>() + 1)
            + HASH_TABLE_METADATA_BYTES
            + std::mem::size_of::<HashMap<(usvg::fontdb::ID, char), bool>>());
    let stamp_capacity = MAX_FILE_GENERATION_ENTRIES * FILE_GENERATION_CACHE_LANES;
    let stamp_table = MAX_CACHED_HTML_FALLBACK_DATABASES
        * (stamp_capacity * (dependency_size + 1)
            + HASH_TABLE_METADATA_BYTES
            + std::mem::size_of::<HashMap<usvg::fontdb::ID, super::super::FontSourceGeneration>>());
    let total = glyph_table + stamp_table + dependencies + fallback_map;
    assert!(dependency_size <= 128);
    assert!(total < 64 * 1024 * 1024);
}
