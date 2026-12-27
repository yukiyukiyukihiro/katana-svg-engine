use super::*;

#[test]
fn local_cache_replacement_and_generation_match_are_exact() -> Result<(), String> {
    let (database, id) = database()?;
    let generation = generation(&database, id);
    let mut cache = Cache::default();
    cache.entries.push_back(entry(
        &database,
        id,
        generation.clone(),
        Arc::from([1_u8, 2, 3]),
    )?);
    remove_matching(&mut cache, &database, id, 0);
    assert!(cache.entries.is_empty());
    cache.entries.push_back(entry(
        &database,
        id,
        generation.clone(),
        Arc::from([4_u8, 5]),
    )?);
    assert!(entry_matches(
        &cache.entries[0],
        &database,
        id,
        0,
        &generation
    ));
    assert_eq!(cache.entries[0].cmap_sfnt.len(), 2);
    Ok(())
}

#[test]
fn local_cache_fifo_and_byte_limits_are_bounded() -> Result<(), String> {
    let (database, id) = database()?;
    let generation = generation(&database, id);
    let bytes = Arc::from(vec![0_u8; MAX_CACHE_BYTES / MAX_ENTRIES]);
    let mut cache = Cache::default();
    for index in 0..MAX_ENTRIES {
        let entry_id = if index == 0 { id } else { ID::dummy() };
        cache.entries.push_back(entry(
            &database,
            entry_id,
            generation.clone(),
            Arc::clone(&bytes),
        )?);
    }
    cache.retained_bytes = MAX_CACHE_BYTES;
    reserve_capacity(&mut cache, bytes.len());
    assert_eq!(cache.entries.len(), MAX_ENTRIES - 1);
    assert!(cache.retained_bytes <= MAX_CACHE_BYTES - bytes.len());
    Ok(())
}

#[test]
fn local_cache_purges_dropped_database() -> Result<(), String> {
    let (database, id) = database()?;
    let generation = generation(&database, id);
    let mut cache = Cache::default();
    cache
        .entries
        .push_back(entry(&database, id, generation, Arc::from([1_u8]))?);
    drop(database);
    purge_dead(&mut cache);
    assert!(cache.entries.is_empty());
    assert_eq!(cache.retained_bytes, 0);
    Ok(())
}
