use super::*;

#[test]
fn changed_durable_file_invalidates_batch_and_retry_uses_new_stamp() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    let fixture_is_durable = super::super::super::file_stamp_durable_reusable(&fixture.path);
    let mut calls = 0;
    let mut write_result = Ok(());
    let result = with_validated_stamp_batch(|| {
        calls += 1;
        let first = fixture_stamp(&fixture);
        if calls == 1 && fixture_is_durable {
            write_result = std::fs::write(&fixture.path, b"replacement font payload");
        }
        first
    });
    write_result?;
    assert_eq!(calls, if fixture_is_durable { 2 } else { 1 });
    assert_eq!(result, fixture_stamp(&fixture));
    Ok(())
}

#[test]
fn deleted_file_retries_durable_batch_and_keeps_weak_batch_uncached() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    let fixture_is_durable = super::super::super::file_stamp_durable_reusable(&fixture.path);
    let observation = delete_file_during_batch(&fixture)?;
    assert_eq!(fixture_stamp(&fixture), None);
    assert_deleted_file_result(observation, fixture_is_durable);
    Ok(())
}

struct DeletedFileObservation {
    result: Option<FileStamp>,
    first_stamp: Option<FileStamp>,
    first_cache: Option<FileStamp>,
    first_memo_usable: bool,
    calls: usize,
}

fn delete_file_during_batch(fixture: &FontFileFixture) -> TestResult<DeletedFileObservation> {
    let mut calls = 0;
    let mut remove_result = Ok(());
    let mut first_stamp = None;
    let mut first_cache = None;
    let mut first_memo_usable = true;
    let result = with_validated_stamp_batch(|| {
        calls += 1;
        let stamp = fixture_stamp(fixture);
        if calls == 1 {
            first_stamp = stamp.clone();
            first_cache = cached_stamp(&fixture.path);
            first_memo_usable = memo_usable();
            remove_result = std::fs::remove_file(&fixture.path);
        }
        stamp
    });
    remove_result?;
    Ok(DeletedFileObservation {
        result,
        first_stamp,
        first_cache,
        first_memo_usable,
        calls,
    })
}

fn assert_deleted_file_result(observation: DeletedFileObservation, fixture_is_durable: bool) {
    assert_eq!(observation.calls, if fixture_is_durable { 2 } else { 1 });
    if fixture_is_durable {
        assert_eq!(observation.result, None);
    } else {
        assert!(observation.result.is_some());
        assert_eq!(observation.result, observation.first_stamp);
        assert!(observation.first_cache.is_none());
        assert!(!observation.first_memo_usable);
    }
}

#[test]
fn file_change_between_scopes_uses_the_new_stamp() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    let before = with_validated_stamp_batch(|| fixture_stamp(&fixture));
    std::fs::write(&fixture.path, b"new generation bytes")?;
    let after = with_validated_stamp_batch(|| fixture_stamp(&fixture));
    assert_ne!(before, after);
    assert_eq!(after, fixture_stamp(&fixture));
    Ok(())
}

#[test]
fn nested_scope_skips_memo_and_preserves_outer_snapshot() -> TestResult<()> {
    let outer = font_file_fixture()?;
    let inner = font_file_fixture()?;
    let outer_is_durable = super::super::super::file_stamp_durable_reusable(&outer.path);
    let mut calls = 0;
    let result = with_validated_stamp_batch(|| {
        calls += 1;
        nested_scope_snapshot(&outer, &inner)
    });
    assert_eq!(calls, 1);
    assert_nested_scope_expectations(&result, outer_is_durable);
    assert!(cached_stamp(&inner.path).is_none());
    Ok(())
}

#[test]
fn render_scope_reuses_stamps_and_releases_them_after_close() -> TestResult<()> {
    let fixture = font_file_fixture()?;
    let fixture_is_durable = super::super::super::file_stamp_durable_reusable(&fixture.path);
    let observed = with_render_scoped_stamp_batch(|| {
        let first = fixture_stamp(&fixture);
        let reused = with_reusable_stamp_batch(|| fixture_stamp(&fixture));
        (first, reused, cached_stamp(&fixture.path).is_some())
    });
    assert_eq!(observed.0, observed.1);
    assert_eq!(observed.2, fixture_is_durable);
    assert!(cached_stamp(&fixture.path).is_none());
    Ok(())
}

type NestedScopeSnapshot = (
    Option<FileStamp>,
    (Option<FileStamp>, bool, bool),
    Option<FileStamp>,
);

fn nested_scope_snapshot(outer: &FontFileFixture, inner: &FontFileFixture) -> NestedScopeSnapshot {
    let outer_before = fixture_stamp(outer);
    let inner_state = with_validated_stamp_batch(|| {
        (
            fixture_stamp(inner),
            cached_stamp(&outer.path).is_some(),
            cached_stamp(&inner.path).is_some(),
        )
    });
    (outer_before, inner_state, cached_stamp(&outer.path))
}

fn assert_nested_scope_expectations(result: &NestedScopeSnapshot, outer_is_durable: bool) {
    assert!(result.0.is_some() && result.1.0.is_some());
    assert!(!result.1.1);
    assert!(!result.1.2);
    assert_eq!(result.2.is_some(), outer_is_durable);
    if outer_is_durable {
        assert_eq!(result.2, result.0);
    } else {
        assert!(result.2.is_none());
    }
}
