#[cfg(target_os = "macos")]
use super::*;

#[cfg(target_os = "macos")]
#[test]
fn eager_database_keeps_file_sources_without_changing_face_order() -> Result<(), String> {
    let mut cache = HtmlFontDatabaseCache {
        entries: VecDeque::new(),
    };
    let owned = first_request_weak_sources(&mut cache)?;
    let request = HtmlFontRequest::from_text("Helvetica", "漢");
    let expected = sources::build_html_font_db(&request);
    let eager = cache.get_mode(DatabaseKey::eager(request));
    let faces: Vec<_> = eager.database.faces().collect();
    assert_eq!(faces.len(), expected.len());
    for (actual, expected) in faces.iter().zip(expected.faces()) {
        assert_eq!(actual.index, expected.index);
        assert_eq!(actual.post_script_name, expected.post_script_name);
        assert_eq!(actual.families, expected.families);
        assert_eq!(actual.style, expected.style);
        assert_eq!(actual.weight, expected.weight);
        assert_eq!(actual.stretch, expected.stretch);
        assert_eq!(actual.monospaced, expected.monospaced);
    }
    assert!(faces.iter().any(|face| matches!(
        &face.source, Source::File(path) if owned.iter().any(|(source, _)| source == path)
    )));
    assert!(faces.iter().all(|face| !matches!(
        &face.source, Source::SharedFile(path, _) if owned.iter().any(|(source, _)| source == path)
    )));
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn eager_and_known_discovery_keep_separate_cache_entries_for_the_same_text() {
    let mut cache = HtmlFontDatabaseCache {
        entries: VecDeque::new(),
    };
    let request = HtmlFontRequest::from_text("Helvetica", "漢");
    let eager_key = DatabaseKey::eager(request.clone());
    let known_key = DatabaseKey {
        request,
        discovery: super::super::super::DiscoveryMode::KnownOnly,
    };

    let eager = cache.get_mode(eager_key.clone());
    let known = cache.get_mode(known_key.clone());

    assert!(eager.proof.is_none());
    assert!(!owned_shared_source(&known).is_empty());
    assert!(!Arc::ptr_eq(&eager.database, &known.database));
    assert!(Arc::ptr_eq(
        &eager.database,
        &cache.get_mode(eager_key).database
    ));
    assert!(Arc::ptr_eq(
        &known.database,
        &cache.get_mode(known_key).database
    ));
}

#[cfg(target_os = "macos")]
#[test]
fn zero_budget_builder_keeps_file_sources_unseeded() -> Result<(), String> {
    SvgRasterizeOps::with_html_font_render_scope(|| {
        let request = HtmlFontRequest::from_text("Helvetica", "preload source");
        let (database, _) = sources::build_known_html_font_db_with_shared_budget(&request, 0);
        let mut has_file_source = false;
        for face in database.faces() {
            match &face.source {
                Source::File(_) => has_file_source = true,
                Source::SharedFile(_, _) => {
                    return Err("zero-budget builder created a shared mapping".into());
                }
                _ => {}
            }
        }
        has_file_source
            .then_some(())
            .ok_or_else(|| "zero-budget builder did not keep a File source".into())
    })
}

#[cfg(target_os = "macos")]
fn full_cache_with_mapping() -> Result<HtmlFontDatabaseCache, String> {
    let bytes: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(vec![0_u8; 1024]);
    let mut cache = HtmlFontDatabaseCache {
        entries: VecDeque::new(),
    };
    let first_family = "__krr_cached_0";
    let first_key = DatabaseKey::eager(HtmlFontRequest::from_text(first_family, ""));
    cache.entries.push_back((
        first_key,
        value_with_source(Source::SharedFile(
            PathBuf::from("/System/Library/Fonts/one.ttc"),
            bytes,
        ))?,
    ));
    for index in 1..super::super::super::MAX_CACHED_HTML_FONT_DATABASES {
        let family = format!("__krr_cached_{index}");
        let key = DatabaseKey::eager(HtmlFontRequest::from_text(&family, ""));
        cache.entries.push_back((key, empty_value()));
    }
    Ok(cache)
}

#[cfg(target_os = "macos")]
#[test]
fn full_lru_evicts_oldest_shared_mapping_before_admission() -> Result<(), String> {
    let mut cache = full_cache_with_mapping()?;
    assert_eq!(
        cache.entries.len(),
        super::super::super::MAX_CACHED_HTML_FONT_DATABASES
    );
    assert_eq!(
        retained_mapping_bytes(cache.entries.iter().map(|(_, value)| value)),
        1024
    );

    let request = HtmlFontRequest::from_text("__krr_lru_eviction_probe__", "");
    let _ = cache.get_mode(DatabaseKey {
        request,
        discovery: super::super::super::DiscoveryMode::KnownOnly,
    });

    assert_eq!(
        cache.entries.len(),
        super::super::super::MAX_CACHED_HTML_FONT_DATABASES
    );
    assert_eq!(
        retained_mapping_bytes(cache.entries.iter().map(|(_, value)| value)),
        0
    );
    Ok(())
}
