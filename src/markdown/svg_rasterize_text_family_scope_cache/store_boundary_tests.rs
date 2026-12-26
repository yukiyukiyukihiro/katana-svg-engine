use super::{Arc, Cache, Database, ID, new_context, store_pending, store_selection};

fn real_cache() -> Result<(Arc<Database>, ID, Cache), String> {
    let mut database = Database::new();
    database.load_font_data(include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf").to_vec());
    let base = database.faces().next().ok_or("real font missing")?.id;
    let database = Arc::new(database);
    let context = new_context(&database, base, "Noto Sans", REGULAR_WEIGHT, false);
    let cache = Cache {
        contexts: vec![context],
        ..Cache::default()
    };
    Ok((database, base, cache))
}

#[test]
fn selection_preserves_known_character_and_refuses_exhausted_global_budget() -> Result<(), String> {
    let (_database, base, mut cache) = real_cache()?;
    super::super::super::font::with_validated_stamp_batch(|| {
        assert!(store_selection(&mut cache, 0, 'A', base));
        assert!(store_selection(&mut cache, 0, 'A', base));
        assert_eq!(cache.total_entries, 1);
        cache.total_entries = super::super::MAX_TOTAL_ENTRIES;
        assert!(!store_selection(&mut cache, 0, 'B', base));
        assert!(!cache.contexts[0].selections.contains_key(&'B'));
    });
    Ok(())
}

#[test]
fn full_context_without_eviction_order_rejects_new_selection() -> Result<(), String> {
    let (_database, base, mut cache) = real_cache()?;
    cache.contexts[0].selections = (0..super::super::MAX_CONTEXT_CHARS)
        .filter_map(|offset| char::from_u32(0x100 + offset as u32))
        .map(|character| (character, base))
        .collect();
    cache.total_entries = cache.contexts[0].selections.len();
    super::super::super::font::with_validated_stamp_batch(|| {
        assert!(!store_selection(&mut cache, 0, 'A', base));
        assert_eq!(cache.total_entries, super::super::MAX_CONTEXT_CHARS);
    });
    Ok(())
}

#[test]
fn selection_without_valid_stamp_scope_leaves_cache_unchanged() -> Result<(), String> {
    let (_database, base, mut cache) = real_cache()?;
    assert!(!store_selection(&mut cache, 0, 'A', base));
    assert_eq!(cache.total_entries, 0);
    assert!(cache.contexts[0].selections.is_empty());
    Ok(())
}

#[test]
fn pending_selection_stops_at_global_limit_without_partial_insert() -> Result<(), String> {
    let (_database, base, mut cache) = real_cache()?;
    cache.total_entries = super::super::MAX_TOTAL_ENTRIES;
    super::super::super::font::with_validated_stamp_batch(|| {
        store_pending(&mut cache, 0, [('A', base), ('B', base)]);
        assert!(cache.contexts[0].selections.is_empty());
        assert_eq!(cache.total_entries, super::super::MAX_TOTAL_ENTRIES);
    });
    Ok(())
}

const REGULAR_WEIGHT: u16 = 400;
