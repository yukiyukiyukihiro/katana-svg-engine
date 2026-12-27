use super::*;

#[test]
fn preserves_uncached_selector_arguments_order_and_none_results() -> TestResult<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::new(Mutex::new(Vec::new()));
    let mut options = recording_options(Arc::clone(&calls), Arc::clone(&observed));
    let database = binary_database();
    let first = first_face(&database)?;
    let second = ID::dummy();
    let result = with_attempt(|| selector_answers(&mut options, &database, first, second));
    assert_eq!(result, (Some(first), Some(first), Some(second), None, None));
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    let observed = observed
        .lock()
        .map_err(|_| std::io::Error::other("selector observations poisoned"))?;
    assert_eq!(
        observed.as_slice(),
        [
            ('あ', vec![first, second]),
            ('あ', vec![second, first]),
            ('∅', vec![])
        ]
    );
    Ok(())
}

#[test]
fn database_weak_identity_keeps_distinct_cache_partitions() -> TestResult<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let selector_calls = Arc::clone(&calls);
    let mut options = options_with(move |_, _, database| {
        selector_calls.fetch_add(1, Ordering::Relaxed);
        database.faces().next().map(|face| face.id)
    });
    let populated = binary_database();
    let empty = Arc::new(Database::new());
    let expected = first_face(&populated)?;
    let result = with_attempt(|| {
        let first = select(&mut options, &populated, 'x', &[]);
        let first_again = select(&mut options, &populated, 'x', &[]);
        let second = select(&mut options, &empty, 'x', &[]);
        let second_again = select(&mut options, &empty, 'x', &[]);
        (first, first_again, second, second_again)
    });
    assert_eq!(result, (Some(expected), Some(expected), None, None));
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}

#[test]
fn arc_make_mut_weak_dissociation_forces_a_fresh_miss() -> TestResult<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let selector_calls = Arc::clone(&calls);
    let mut options = options_with(move |_, _, database| {
        selector_calls.fetch_add(1, Ordering::Relaxed);
        if database.faces().count() == 1 {
            database.faces().next().map(|face| face.id)
        } else {
            database.faces().last().map(|face| face.id)
        }
    });
    let mut database = binary_database();
    let initial_face = first_face(&database)?;
    let selections = with_attempt(|| {
        let original = select(&mut options, &database, 'x', &[]);
        Arc::make_mut(&mut database).load_font_source(Source::Binary(Arc::new(FONT.to_vec())));
        let changed = select(&mut options, &database, 'x', &[]);
        (original, changed)
    });
    assert_eq!(selections.0, Some(initial_face));
    assert_ne!(selections.0, selections.1);
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}
