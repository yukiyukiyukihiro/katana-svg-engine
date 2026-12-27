use super::*;

#[test]
fn shaped_run_database_cache_evicts_the_oldest_entry_at_capacity() {
    let databases = (0..=MAX_CACHED_SHAPED_RUN_DATABASES)
        .map(|_| Arc::new(usvg::fontdb::Database::new()))
        .collect::<Vec<_>>();
    let mut entries = Vec::new();

    for database in &databases {
        shaped_run_cache_entry(&mut entries, database);
    }

    assert_eq!(entries.len(), MAX_CACHED_SHAPED_RUN_DATABASES);
    assert!(
        entries[0]
            .database
            .upgrade()
            .is_some_and(|cached| Arc::ptr_eq(&cached, &databases[1]))
    );
}

#[test]
fn shaped_run_cache_evicts_a_width_at_capacity() -> Result<(), String> {
    let database = Arc::new(usvg::fontdb::Database::new());
    SHAPED_RUN_CACHE.with(|cache| cache.borrow_mut().clear());
    for index in 0..MAX_CACHED_SHAPED_RUNS {
        let key = shaped_run_key(index);
        let generation = super::super::font_source_generation(&database, key.face_id);
        cache_shaped_run_width(&database, key, index as f32, generation);
    }
    let inserted_key = shaped_run_key(MAX_CACHED_SHAPED_RUNS);

    let generation = super::super::font_source_generation(&database, inserted_key.face_id);
    cache_shaped_run_width(&database, inserted_key.clone(), 1.0, generation);

    let cache_state = SHAPED_RUN_CACHE.with(|cache| {
        let entries = cache.borrow();
        entries
            .iter()
            .find(|entry| {
                entry
                    .database
                    .upgrade()
                    .is_some_and(|cached| Arc::ptr_eq(&cached, &database))
            })
            .map(|entry| (entry.values.len(), entry.values.contains_key(&inserted_key)))
    });
    assert_width_capacity_state(cache_state)?;
    Ok(())
}

#[test]
fn shaped_run_cache_skips_a_run_larger_than_the_byte_budget() {
    let database = Arc::new(usvg::fontdb::Database::new());
    SHAPED_RUN_CACHE.with(|cache| cache.borrow_mut().clear());
    let key = shaped_run_key_with_text('x', MAX_CACHED_SHAPED_RUN_BYTES + 1);

    let generation = super::super::font_source_generation(&database, key.face_id);
    cache_shaped_run_width(&database, key, 1.0, generation);

    let cache_state = SHAPED_RUN_CACHE.with(|cache| {
        cache.borrow().iter().any(|entry| {
            entry
                .database
                .upgrade()
                .is_some_and(|cached| Arc::ptr_eq(&cached, &database))
                && !entry.values.is_empty()
        })
    });
    assert!(!cache_state);
}

#[test]
fn empty_cache_entry_stops_eviction_when_insertion_cannot_fit() {
    let database = Arc::new(usvg::fontdb::Database::new());
    let mut entries = Vec::new();
    let entry = shaped_run_cache_entry(&mut entries, &database);

    super::super::evict_shaped_runs_for_insertion(entry, MAX_CACHED_SHAPED_RUN_BYTES + 1);

    assert_eq!(entries[0].retained_bytes, 0);
    assert!(entries[0].values.is_empty());
}

#[test]
fn shaped_run_cache_evicts_entries_to_fit_the_byte_budget() -> Result<(), String> {
    let database = Arc::new(usvg::fontdb::Database::new());
    SHAPED_RUN_CACHE.with(|cache| cache.borrow_mut().clear());
    let retained_text_length = MAX_CACHED_SHAPED_RUN_BYTES / 2 + 1;
    let first_key = shaped_run_key_with_text('a', retained_text_length);
    let second_key = shaped_run_key_with_text('b', retained_text_length);

    let generation = super::super::font_source_generation(&database, first_key.face_id);
    cache_shaped_run_width(&database, first_key, 1.0, generation);
    let generation = super::super::font_source_generation(&database, second_key.face_id);
    cache_shaped_run_width(&database, second_key.clone(), 2.0, generation);

    let cache_state = SHAPED_RUN_CACHE.with(|cache| {
        cache.borrow().iter().find_map(|entry| {
            entry
                .database
                .upgrade()
                .is_some_and(|cached| Arc::ptr_eq(&cached, &database))
                .then_some((
                    entry.values.len(),
                    entry.values.contains_key(&second_key),
                    entry.retained_bytes,
                ))
        })
    });
    assert_byte_budget_state(cache_state)?;
    Ok(())
}

fn assert_width_capacity_state(cache_state: Option<(usize, bool)>) -> Result<(), String> {
    let (cached_width_count, contains_inserted_key) =
        cache_state.ok_or("shaped run cache entry was not created")?;
    assert_eq!(cached_width_count, MAX_CACHED_SHAPED_RUNS);
    assert!(contains_inserted_key);
    Ok(())
}

fn assert_byte_budget_state(cache_state: Option<(usize, bool, usize)>) -> Result<(), String> {
    let (cached_width_count, contains_second_key, retained_bytes) =
        cache_state.ok_or("shaped run cache entry was not created")?;
    assert_eq!(cached_width_count, 1);
    assert!(contains_second_key);
    assert!(retained_bytes <= MAX_CACHED_SHAPED_RUN_BYTES);
    Ok(())
}

fn shaped_run_key_with_text(fill: char, length: usize) -> ShapedRunKey {
    ShapedRunKey::new(
        usvg::fontdb::ID::default(),
        &fill.to_string().repeat(length),
        FontShape::new(BODY_FONT_SIZE, REGULAR_WEIGHT, false),
        None,
    )
}

fn shaped_run_key(index: usize) -> ShapedRunKey {
    ShapedRunKey::new(
        usvg::fontdb::ID::default(),
        &format!("run-{index}"),
        FontShape::new(BODY_FONT_SIZE, REGULAR_WEIGHT, false),
        None,
    )
}

const REGULAR_WEIGHT: u16 = 400;
const BODY_FONT_SIZE: f32 = 16.0;
