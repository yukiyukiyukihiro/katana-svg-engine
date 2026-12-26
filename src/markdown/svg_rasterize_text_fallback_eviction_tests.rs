use super::*;

#[test]
fn expired_html_fallback_database_entries_are_swept() {
    let expired_database = Arc::new(usvg::fontdb::Database::new());
    let expired_entry = HtmlFallbackCacheEntry {
        database: Arc::downgrade(&expired_database),
        faces: HashMap::new(),
    };
    drop(expired_database);

    let database = Arc::new(usvg::fontdb::Database::new());
    let key = fallback_test_key();
    let mut entries = vec![expired_entry];

    insert_html_face(
        &mut entries,
        &database,
        key,
        test_selection(key.base_face_id),
    );

    assert_eq!(entries.len(), 1);
    assert!(
        entries[0]
            .database
            .upgrade()
            .is_some_and(|cached| { Arc::ptr_eq(&cached, &database) })
    );
}

#[test]
fn html_fallback_database_cache_evicts_oldest_entry_at_capacity() {
    let databases = (0..=MAX_CACHED_HTML_FALLBACK_DATABASES)
        .map(|_| Arc::new(usvg::fontdb::Database::new()))
        .collect::<Vec<_>>();
    let key = fallback_test_key();
    let mut entries = Vec::new();

    for database in &databases {
        insert_html_face(
            &mut entries,
            database,
            key,
            test_selection(key.base_face_id),
        );
    }

    assert_eq!(entries.len(), MAX_CACHED_HTML_FALLBACK_DATABASES);
    assert!(
        entries[0]
            .database
            .upgrade()
            .is_some_and(|cached| { Arc::ptr_eq(&cached, &databases[1]) })
    );
}

fn fallback_test_key() -> HtmlFallbackKey {
    HtmlFallbackKey {
        base_face_id: usvg::fontdb::ID::default(),
        character: 'x',
        requested_weight: REGULAR_WEIGHT,
        requested_italic: false,
    }
}

fn full_face_cache() -> HtmlFallbackCacheEntry {
    HtmlFallbackCacheEntry {
        database: Weak::new(),
        faces: (0..MAX_CACHED_HTML_FALLBACK_FACES)
            .map(|weight| {
                (
                    HtmlFallbackKey {
                        base_face_id: usvg::fontdb::ID::default(),
                        character: 'x',
                        requested_weight: weight as u16,
                        requested_italic: false,
                    },
                    test_selection(usvg::fontdb::ID::default()),
                )
            })
            .collect(),
    }
}

#[test]
fn html_fallback_face_cache_evicts_an_entry_at_capacity() {
    let mut entry = full_face_cache();
    let original_keys = entry.faces.keys().copied().collect::<HashSet<_>>();
    let new_key = HtmlFallbackKey {
        base_face_id: usvg::fontdb::ID::default(),
        character: 'x',
        requested_weight: MAX_CACHED_HTML_FALLBACK_FACES as u16,
        requested_italic: false,
    };

    insert_existing_html_face(&mut entry, new_key, test_selection(new_key.base_face_id));

    assert_eq!(entry.faces.len(), MAX_CACHED_HTML_FALLBACK_FACES);
    assert!(entry.faces.contains_key(&new_key));
    assert!(entry.faces.keys().any(|key| !original_keys.contains(key)));
}

fn test_selection(face_id: usvg::fontdb::ID) -> HtmlFallbackSelection {
    HtmlFallbackSelection {
        face_id,
        dependencies: Arc::from([]),
    }
}

const REGULAR_WEIGHT: u16 = 400;
