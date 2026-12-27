use super::*;

fn selector_database_limit_bypasses_ninth_database() -> TestResult<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut options = counted_options(Arc::clone(&calls));
    let databases: Vec<_> = (0..=super::super::super::super::entries::MAX_DATABASES)
        .map(|_| binary_database())
        .collect();
    super::super::super::super::super::with_validated_tree_parse(|| {
        for database in &databases {
            select(&mut options, database, 'x', &[]);
        }
        select(&mut options, &databases[0], 'x', &[]);
    });
    assert_eq!(calls.load(Ordering::Relaxed), databases.len());
    Ok(())
}

#[test]
fn database_limit_bypasses_only_new_database_and_preserves_existing_entry() -> TestResult<()> {
    selector_database_limit_bypasses_ninth_database()
}

#[test]
fn key_byte_limit_bypasses_oversized_keys_but_keeps_small_keys() -> TestResult<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut options = counted_options(Arc::clone(&calls));
    let database = binary_database();
    let face = first_face(&database)?;
    let excluded =
        vec![
            face;
            super::super::super::super::entries::MAX_KEY_BYTES / std::mem::size_of::<ID>() + 1
        ];
    super::super::super::super::super::with_validated_tree_parse(|| {
        select(&mut options, &database, 'x', &excluded);
        select(&mut options, &database, 'x', &excluded);
        select(&mut options, &database, 'y', &[]);
        select(&mut options, &database, 'y', &[]);
    });
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    Ok(())
}

#[test]
fn two_hundred_fifty_seven_paths_retry_durable_parse_and_keep_weak_parse_uncached() -> TestResult<()>
{
    let directory = FontDirectory::create()?;
    let (first_path, database) = database_with_257_file_paths(&directory)?;
    assert_eq!(database.faces().count(), FILE_PATH_COUNT);
    let file_is_durable =
        super::super::super::super::super::font::file_stamp_durable_reusable(&first_path);
    let expected_attempts = if file_is_durable { 2 } else { 1 };
    let expected_calls = if file_is_durable { 4 } else { 2 };
    let first_face_id = first_face(&database)?;
    let calls = Arc::new(AtomicUsize::new(0));
    let mut options = counted_options(Arc::clone(&calls));
    let attempts = AtomicUsize::new(0);
    let result = super::super::super::super::super::with_validated_tree_parse(|| {
        attempts.fetch_add(1, Ordering::Relaxed);
        let first = select(&mut options, &database, 'x', &[]);
        let repeated = select(&mut options, &database, 'x', &[]);
        (first, repeated)
    });
    assert_eq!(attempts.load(Ordering::Relaxed), expected_attempts);
    assert_eq!(result.0, result.1);
    assert_eq!(result.0, Some(first_face_id));
    assert_eq!(calls.load(Ordering::Relaxed), expected_calls);
    Ok(())
}
#[test]
fn multiple_faces_keep_one_generation_with_durable_retry_or_weak_uncached_parse() -> TestResult<()>
{
    let (_directory, path, database) = two_face_file_database()?;
    let file_is_durable = super::super::file_is_durable(&path);
    let expected_attempts = if file_is_durable { 2 } else { 1 };
    let expected_calls = super::super::selector_calls_for_file(&path);
    let first_face_id = assert_two_faces_from_path(&database, &path);
    let generation_before =
        super::super::super::super::super::font::font_source_generation(&database, first_face_id);

    let calls = Arc::new(AtomicUsize::new(0));
    let mut options = counted_options(Arc::clone(&calls));
    let (result, selector_calls, attempts) =
        run_two_face_mutating_selection(&path, &mut options, &database, &calls)?;
    assert_two_face_selection(
        &result,
        selector_calls,
        attempts,
        expected_calls,
        expected_attempts,
        first_face_id,
    );
    let generation_after =
        super::super::super::super::super::font::font_source_generation(&database, first_face_id);
    assert!(generation_after.is_file());
    assert!(generation_after.reusable());
    assert_ne!(generation_before, generation_after);
    Ok(())
}
