use super::*;

#[test]
fn weak_database_expiration_rejects_stored_token() -> TestResult<()> {
    let (database, generations, _path) = database_with_file()?;
    let request = request("Noto Sans");
    let (token, bytes) = build(&request, Arc::clone(&database), generations.clone())?;
    let mut store = super::super::TokenStore::new();
    store.insert(request.clone(), token, bytes);
    drop(database);
    let (replacement, _, _replacement_path) = database_with_file()?;
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        assert!(store.get(&request, &replacement, &generations).is_none());
    });
    Ok(())
}

#[test]
fn distinct_database_identity_rejects_same_generation_shape() -> TestResult<()> {
    let (first, generations, _first_path) = database_with_file()?;
    let (second, _, _second_path) = database_with_file()?;
    let request = request("Noto Sans");
    let (token, bytes) = build(&request, Arc::clone(&first), generations.clone())?;
    let mut store = super::super::TokenStore::new();
    store.insert(request.clone(), token, bytes);
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        assert!(store.get(&request, &second, &generations).is_none());
    });
    Ok(())
}

#[test]
#[cfg(unix)]
fn changed_file_generation_rejects_stored_token_for_same_database() -> TestResult<()> {
    let (database, _, path) = database_with_file()?;
    let request = request("Noto Sans");
    let generation_a: FontGenerations = font_generations(&database);
    let (token, bytes) = build(&request, Arc::clone(&database), generation_a.clone())?;
    let mut store = super::super::TokenStore::new();
    store.insert(request.clone(), token, bytes);
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        assert!(store.get(&request, &database, &generation_a).is_some());
    });
    let mut changed_font = FONT_BYTES.to_vec();
    changed_font.push(0);
    std::fs::write(&path.0, changed_font).map_err(|error| error.to_string())?;
    let generation_b: FontGenerations = font_generations(&database);
    assert_ne!(generation_a, generation_b);
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        assert!(store.get(&request, &database, &generation_b).is_none());
    });
    Ok(())
}

#[test]
fn ninth_real_request_evicts_oldest_entry() -> TestResult<()> {
    let (store, fixtures) = real_entries()?;
    assert_eviction(&store, &fixtures);
    Ok(())
}

#[test]
fn aggregate_budget_evicts_oldest_real_entry() -> TestResult<()> {
    let mut fixtures = Vec::with_capacity(MAX_STORED_TOKENS);
    let mut store = super::super::TokenStore::new();
    for index in 0..MAX_STORED_TOKENS {
        let (database, generations, path) = database_with_file()?;
        let request = aggregate_request(index);
        let (token, bytes) = build(&request, Arc::clone(&database), generations.clone())?;
        store.insert(request, token, bytes);
        fixtures.push((database, generations, path));
    }
    assert_aggregate_eviction(&store, &fixtures);
    Ok(())
}

fn assert_aggregate_eviction(store: &super::super::TokenStore, fixtures: &[Fixture]) {
    let first_request = aggregate_request(0);
    let last_index = MAX_STORED_TOKENS - 1;
    let last_request = aggregate_request(last_index);
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        assert!(
            store
                .get(&first_request, &fixtures[0].0, &fixtures[0].1)
                .is_none()
        );
        assert!(
            store
                .get(
                    &last_request,
                    &fixtures[last_index].0,
                    &fixtures[last_index].1
                )
                .is_some()
        );
    });
}

fn real_entries() -> TestResult<(super::super::TokenStore, Vec<Fixture>)> {
    let mut fixtures = Vec::with_capacity(MAX_STORED_TOKENS + 1);
    let mut store = super::super::TokenStore::new();
    for index in 0..=MAX_STORED_TOKENS {
        let (database, generations, path) = database_with_file()?;
        let request = request(&format!("Noto Sans, missing-{index}"));
        let (token, bytes) = build(&request, Arc::clone(&database), generations.clone())?;
        store.insert(request, token, bytes);
        fixtures.push((database, generations, path));
    }
    Ok((store, fixtures))
}

fn assert_eviction(store: &super::super::TokenStore, fixtures: &[Fixture]) {
    let (first_database, first_generations, _) = &fixtures[0];
    let first_request = request("Noto Sans, missing-0");
    let (last_database, last_generations, _) = &fixtures[MAX_STORED_TOKENS];
    let last_request = request(&format!("Noto Sans, missing-{MAX_STORED_TOKENS}"));
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        assert!(
            store
                .get(&first_request, first_database, first_generations)
                .is_none()
        );
        assert!(
            store
                .get(&last_request, last_database, last_generations)
                .is_some()
        );
    });
}

#[cfg(unix)]
fn font_generations(database: &Arc<Database>) -> FontGenerations {
    super::super::super::super::with_render_scoped_stamp_batch(|| {
        database
            .faces()
            .map(|face| (face.id, font_source_generation(database, face.id)))
            .collect()
    })
}
