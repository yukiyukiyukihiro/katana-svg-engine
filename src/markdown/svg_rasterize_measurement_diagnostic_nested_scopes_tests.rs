use super::*;

#[test]
fn disabled_nested_scope_restores_enabled_outer() -> Result<(), &'static str> {
    let mut outer = enter(true);
    line_finish(true, None);
    let mut detail = line_metrics_detail(true).ok_or("enabled detail scope")?;
    detail.record_face_source(&resvg::usvg::fontdb::Source::Binary(std::sync::Arc::new(
        Vec::<u8>::new(),
    )));
    drop(detail);
    let mut disabled = enter(false);
    assert!(line_metrics_detail(false).is_none());
    line_finish(false, None);
    assert_eq!(disabled.finish(), Stats::default());
    baseline_finish(false, None);
    assert_eq!(
        outer.finish(),
        Stats {
            line_calls: 1,
            line_hits: 1,
            baseline_calls: 1,
            baseline_misses: 1,
            line_metric_face_binary_calls: 1,
            ..Stats::default()
        }
    );
    Ok(())
}

#[test]
fn unwind_and_double_finish_restore_outer_lifo_state() {
    let mut outer = enter(true);
    line_finish(true, None);
    let result = std::panic::catch_unwind(|| {
        let _inner = enter(true);
        baseline_finish(true, None);
        std::panic::resume_unwind(Box::new("diagnostic unwind"));
    });
    assert!(result.is_err());
    assert!(line_start().is_some());
    baseline_finish(false, None);
    assert_eq!(
        outer.finish(),
        Stats {
            line_calls: 1,
            line_hits: 1,
            baseline_calls: 1,
            baseline_misses: 1,
            ..Stats::default()
        }
    );
    assert_eq!(outer.finish(), Stats::default());
}

#[test]
fn inner_double_finish_does_not_consume_outer_scope() {
    let mut outer = enter(true);
    line_finish(true, None);
    let mut inner = enter(true);
    line_finish(false, None);
    let inner_stats = inner.finish();
    assert_eq!(inner_stats.line_misses, 1);
    assert_eq!(inner.finish(), Stats::default());
    line_finish(true, None);
    assert_eq!(outer.finish().line_calls, 2);
}
