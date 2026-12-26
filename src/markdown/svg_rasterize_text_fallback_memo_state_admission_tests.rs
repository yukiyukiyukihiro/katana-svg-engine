use super::*;

#[test]
fn lookup_and_store_bypass_cleanly_without_an_active_attempt() {
    let database = database();
    assert!(matches!(
        cache::lookup(&database, 'x', &[]),
        cache::Lookup::Bypass
    ));
    let key = entries::selector_key('x', &[]);
    assert!(matches!(
        entries::cached_lookup(&database, &key, entries::key_bytes(&key)),
        entries::CachedLookup::Bypass
    ));
    entries::add_database(&database);
    entries::store(&database, key, None);
    assert!(scope::ACTIVE_MEMO.with(|active| active.borrow().is_none()));
}

#[test]
fn stamp_batch_without_selector_scope_does_not_store_results() {
    let database = database();
    super::super::super::font::with_validated_stamp_batch(|| {
        assert!(scope::ACTIVE_MEMO.with(|active| active.borrow().is_none()));
        entries::store(&database, entries::selector_key('x', &[]), None);
        assert!(scope::ACTIVE_MEMO.with(|active| active.borrow().is_none()));
    });
}

#[test]
fn observed_database_populates_one_key_and_reuses_none_results() {
    let database = database();
    with_memo(|| {
        let key = entries::selector_key('x', &[]);
        let bytes = entries::key_bytes(&key);
        assert!(matches!(
            entries::cached_lookup(&database, &key, bytes),
            entries::CachedLookup::ObserveDatabase
        ));
        entries::add_database(&database);
        assert!(matches!(
            entries::cached_lookup(&database, &key, bytes),
            entries::CachedLookup::Miss
        ));
        entries::store(&database, key, None);
        let stored = entries::selector_key('x', &[]);
        assert!(matches!(
            entries::cached_lookup(&database, &stored, bytes),
            entries::CachedLookup::Hit(None)
        ));
    });
}

#[test]
fn copy_on_write_database_identity_does_not_reuse_the_old_partition() {
    let mut database = database();
    with_memo(|| {
        let key = entries::selector_key('x', &[]);
        entries::add_database(&database);
        entries::store(&database, key, None);
        Arc::make_mut(&mut database).load_font_source(Source::Binary(Arc::new(FONT.to_vec())));
        let changed = entries::selector_key('x', &[]);
        entries::store(&database, changed, None);
        let changed = entries::selector_key('x', &[]);
        assert!(matches!(
            entries::cached_lookup(&database, &changed, entries::key_bytes(&changed)),
            entries::CachedLookup::ObserveDatabase
        ));
    });
}

#[test]
fn full_entry_budget_rejects_new_keys() {
    let database = database();
    with_memo(|| {
        entries::add_database(&database);
        for character in (0x1000..)
            .filter_map(char::from_u32)
            .take(entries::MAX_ENTRIES)
        {
            let key = entries::selector_key(character, &[]);
            entries::store(&database, key, None);
        }
        let rejected = entries::selector_key('z', &[]);
        entries::store(&database, rejected, None);
        let rejected = entries::selector_key('z', &[]);
        assert!(matches!(
            entries::cached_lookup(&database, &rejected, entries::key_bytes(&rejected)),
            entries::CachedLookup::Bypass
        ));
    });
}

#[test]
fn direct_database_admission_preserves_existing_partitions_at_capacity() {
    let databases: Vec<_> = (0..=entries::MAX_DATABASES).map(|_| database()).collect();
    with_memo(|| {
        for database in &databases {
            entries::add_database(database);
        }
        let key = entries::selector_key('x', &[]);
        let bytes = entries::key_bytes(&key);
        assert!(matches!(
            entries::cached_lookup(&databases[0], &key, bytes),
            entries::CachedLookup::Miss
        ));
        assert!(matches!(
            entries::cached_lookup(&databases[entries::MAX_DATABASES], &key, bytes),
            entries::CachedLookup::Bypass
        ));
    });
}
