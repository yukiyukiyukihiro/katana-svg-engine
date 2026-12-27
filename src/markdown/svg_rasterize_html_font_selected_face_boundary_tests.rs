use super::*;
use crate::markdown::svg_rasterize::font::BUNDLED_SANS_SERIF_FONT;

type ContextInput = (Arc<Database>, Arc<CreationProof>, ID);
const BINARY_FIXTURE_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg"><text id="run" y="20" font-family="Noto Sans">AB</text></svg>"#;

fn binary_context_input(count: usize) -> Result<ContextInput, String> {
    let mut parsed = Database::new();
    parsed.load_font_data(BUNDLED_SANS_SERIF_FONT.to_vec());
    let face = parsed.faces().next().ok_or("bundled face missing")?.clone();
    let mut database = Database::new();
    for _ in 0..count {
        database.push_face_info(face.clone());
    }
    let id = database.faces().next().ok_or("context face missing")?.id;
    let mut proof = CreationProof::default();
    proof.capture_prefix(&database);
    Ok((Arc::new(database), Arc::new(proof), id))
}

#[test]
fn selected_binary_face_uses_original_id_without_mapping_alias() -> Result<(), String> {
    let (database, proof, id) = binary_context_input(1)?;
    let context =
        Context::new(Arc::clone(&database), proof, "AB".into()).ok_or("binary context missing")?;
    assert!(!context.finish(&database));
    let attempt = context.begin().ok_or("binary attempt missing")?;
    let mut parsed = Arc::new(database.as_ref().clone());
    assert_eq!(context.render_face(&mut parsed, id, None), Some(id));
    assert_eq!(parsed.len(), database.len());
    assert!(
        context
            .state
            .lock()
            .map_err(|_| "state poisoned")?
            .as_ref()
            .ok_or("state missing")?
            .aliases
            .is_empty()
    );
    assert!(context.finish(&parsed));
    drop(attempt);
    assert!(!context.finish(&parsed));
    assert_state_empty(&context)?;
    Ok(())
}

#[test]
fn selector_database_copy_on_write_invalidates_admission_but_keeps_real_glyphs()
-> Result<(), String> {
    let (database, proof, id) = binary_context_input(1)?;
    let context =
        Context::new(Arc::clone(&database), proof, "AB".into()).ok_or("binary context missing")?;
    let attempt = context.begin().ok_or("attempt missing")?;
    let valid = Arc::new(AtomicBool::new(true));
    let selected = Arc::new(AtomicBool::new(false));
    let mut options = mutating_selector_options(&database, id);
    context.install(&mut options, Arc::clone(&valid), Arc::clone(&selected));
    let tree =
        usvg::Tree::from_str(BINARY_FIXTURE_SVG, &options).map_err(|error| error.to_string())?;
    assert!(selected.load(Ordering::Relaxed));
    assert!(!valid.load(Ordering::Relaxed));
    assert_eq!(database.len(), 1);
    let Some(usvg::Node::Text(text)) = tree.node_by_id("run") else {
        return Err("selected text missing".into());
    };
    let glyphs: Vec<_> = text
        .layouted()
        .iter()
        .flat_map(|span| &span.positioned_glyphs)
        .collect();
    assert_eq!(glyphs.len(), 2);
    assert!(glyphs.iter().all(|glyph| glyph.font == id));
    drop(attempt);
    assert_state_empty(&context)?;
    Ok(())
}

fn mutating_selector_options(database: &Arc<Database>, id: ID) -> usvg::Options<'static> {
    let mut options = usvg::Options {
        fontdb: Arc::clone(database),
        ..usvg::Options::default()
    };
    options.font_resolver.select_font = Box::new(move |_, selected| {
        Arc::make_mut(selected).load_font_data(BUNDLED_SANS_SERIF_FONT.to_vec());
        Some(id)
    });
    options
}

#[path = "svg_rasterize_html_font_selected_face_poison_tests.rs"]
mod poison;

#[test]
fn selected_context_real_faces_admit_exact_capacity_and_reject_next() -> Result<(), String> {
    for count in [MAX_REGISTERED_FACES, MAX_REGISTERED_FACES + 1] {
        let (database, proof, _) = binary_context_input(count)?;
        assert_eq!(database.len(), count);
        let weak = Arc::downgrade(&database);
        let context = Context::new(database, proof, "AB".into());
        assert_eq!(context.is_some(), count == MAX_REGISTERED_FACES);
        if let Some(context) = context {
            let attempt = context.begin().ok_or("capacity attempt missing")?;
            assert!(context.finish(&context.original));
            drop(attempt);
            assert!(!context.finish(&context.original));
            assert_state_empty(&context)?;
            drop(context);
        }
        assert!(weak.upgrade().is_none());
    }
    Ok(())
}

#[test]
fn selected_attempt_drop_rejects_finish_and_releases_real_mapping() -> Result<(), String> {
    let fixture = Fixture::new()?;
    assert!(!fixture.context.finish(&fixture.context.original));
    let weak = SvgRasterizeOps::with_html_font_render_scope(|| finished_mapping(&fixture))?;
    assert!(weak.upgrade().is_none());
    assert!(!fixture.context.finish(&fixture.context.original));
    assert_state_empty(&fixture.context)?;
    Ok(())
}

fn finished_mapping(fixture: &Fixture) -> Result<fixture::WeakBytes, String> {
    let attempt = fixture.context.begin().ok_or("real attempt missing")?;
    let mut database = fixture.database();
    let alias = fixture.select(&mut database, fixture.a)?;
    let weak = fixture.assert_face(&database, fixture.a, alias)?;
    assert!(fixture.context.finish(&database));
    drop(database);
    assert!(weak.upgrade().is_some());
    drop(attempt);
    assert!(!fixture.context.finish(&fixture.context.original));
    assert!(weak.upgrade().is_none());
    Ok(weak)
}

type FaceSnapshot = Vec<resvg::usvg::fontdb::FaceInfo>;

fn file_capacity_context(fixture: &Fixture) -> Result<ContextInput, String> {
    let original = fixture
        .context
        .original
        .face(fixture.a)
        .ok_or("file face missing")?;
    let Source::File(path) = &original.source else {
        return Err("capacity fixture must use actual File".into());
    };
    let mut database = Database::new();
    let mut proof = CreationProof::default();
    proof.load(
        &mut database,
        &[path.to_str().ok_or("file path is not UTF-8")?],
    );
    assert_eq!(database.len(), 1);
    let face = database
        .faces()
        .next()
        .ok_or("loaded File face missing")?
        .clone();
    assert!(matches!(face.source, Source::File(_)));
    while database.len() < MAX_REGISTERED_FACES - 1 {
        database.push_face_info(face.clone());
    }
    let origin = database.faces().next().ok_or("capacity origin missing")?.id;
    proof.capture_prefix(&database);
    assert!(proof.current(&database));
    Ok((Arc::new(database), Arc::new(proof), origin))
}

#[path = "svg_rasterize_html_font_selected_face_boundary_capacity_tests.rs"]
mod capacity_tests;
