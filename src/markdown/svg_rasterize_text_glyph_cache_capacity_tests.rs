use super::*;

#[test]
fn expired_databases_are_removed_and_oldest_live_database_is_evicted() {
    let expired = Arc::new(Database::new());
    let mut entries = vec![GlyphCacheEntry {
        database: Arc::downgrade(&expired),
        glyphs: HashMap::new(),
        file_stamps: HashMap::new(),
    }];
    drop(expired);
    let databases = (0..=MAX_DATABASES)
        .map(|_| Arc::new(Database::new()))
        .collect::<Vec<_>>();
    let key = (ID::default(), 'A');
    assert_eq!(lookup(&mut entries, &databases[0], key, false, None), None);
    assert!(entries.is_empty());
    for database in &databases {
        insert(&mut entries, database, key, false, None);
    }
    assert_eq!(entries.len(), MAX_DATABASES);
    assert_eq!(lookup(&mut entries, &databases[0], key, false, None), None);
    assert_eq!(
        lookup(&mut entries, &databases[1], key, false, None),
        Some(false)
    );
}

#[test]
fn glyph_capacity_evicts_one_pair_and_keeps_valid_negative_values() -> Result<(), String> {
    let database = Arc::new(Database::new());
    let mut entries = vec![GlyphCacheEntry {
        database: Weak::new(),
        glyphs: HashMap::new(),
        file_stamps: HashMap::new(),
    }];
    for value in 0..=MAX_GLYPHS {
        let ch = char::from_u32(0x10000 + value as u32).ok_or("invalid fixture character")?;
        insert(&mut entries, &database, (ID::default(), ch), false, None);
    }
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].glyphs.len(), MAX_GLYPHS);
    assert_eq!(
        lookup(
            &mut entries,
            &database,
            (ID::default(), '\u{20000}'),
            false,
            None
        ),
        Some(false)
    );
    Ok(())
}

fn fill_database_cache(
    entries: &mut Vec<GlyphCacheEntry>,
    database: &Arc<Database>,
    characters: std::ops::RangeInclusive<char>,
) {
    for ch in characters {
        insert(entries, database, (ID::default(), ch), false, None);
    }
}

#[test]
fn eight_full_databases_keep_hash_table_allocation_bounded_after_churn() {
    let databases = (0..MAX_DATABASES)
        .map(|_| Arc::new(Database::new()))
        .collect::<Vec<_>>();
    let mut entries = Vec::new();
    for database in &databases {
        fill_database_cache(&mut entries, database, '\u{10000}'..='\u{1ffff}');
        fill_database_cache(&mut entries, database, '\u{20000}'..='\u{2000f}');
    }
    assert_eq!(entries.len(), MAX_DATABASES);
    assert!(entries.iter().all(|entry| entry.glyphs.len() == MAX_GLYPHS));
    let capacities = entries
        .iter()
        .map(|entry| entry.glyphs.capacity())
        .collect::<Vec<_>>();
    assert_allocation_bounds(&capacities);
}

fn assert_allocation_bounds(capacities: &[usize]) {
    let bucket_bytes = std::mem::size_of::<(GlyphKey, bool)>();
    let glyph_allocation_bound = glyph_table_allocation_bound(capacities, bucket_bytes);
    let stamp_bucket_bytes = std::mem::size_of::<(ID, FileStamp)>();
    let stamp_allocation_bound = MAX_DATABASES
        * ((MAX_FILE_STAMPS * 2) * (stamp_bucket_bytes + 1) + HASH_TABLE_CONTROL_GROUP_BYTES);
    let allocation_bound = glyph_allocation_bound + stamp_allocation_bound;
    eprintln!(
        "glyph cache: key={} bucket={bucket_bytes} capacities={capacities:?} glyph_bound={glyph_allocation_bound} stamp_bound={stamp_allocation_bound} total_bound={allocation_bound}",
        std::mem::size_of::<GlyphKey>()
    );
    assert!(bucket_bytes <= 24);
    assert!(stamp_bucket_bytes <= 128);
    assert!(allocation_bound < 64 * 1024 * 1024);
    assert!(
        capacities
            .iter()
            .all(|capacity| *capacity <= MAX_GLYPHS * 4)
    );
}

const HASH_TABLE_CONTROL_GROUP_BYTES: usize = 16;

fn glyph_table_allocation_bound(capacities: &[usize], bucket_bytes: usize) -> usize {
    capacities
        .iter()
        .map(|capacity| {
            capacity.next_power_of_two() * (bucket_bytes + 1) + HASH_TABLE_CONTROL_GROUP_BYTES
        })
        .sum()
}
