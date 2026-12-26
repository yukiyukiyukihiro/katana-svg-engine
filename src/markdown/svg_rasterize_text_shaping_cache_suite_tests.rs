use super::super::{FontShape, font::matching_font_face};
use super::{
    MAX_CACHED_SHAPED_RUN_BYTES, MAX_CACHED_SHAPED_RUN_DATABASES, MAX_CACHED_SHAPED_RUNS,
    SHAPED_RUN_CACHE, ShapedRunKey, cache_shaped_run_width, cached_shaped_run,
    cached_shaped_run_record, shaped_run_cache_entry,
};
use crate::markdown::svg_rasterize::font::bundled_font_db;
use resvg::usvg;
use std::sync::Arc;

include!("svg_rasterize_text_shaping_cache_svg_metrics_tests.rs");

#[test]
fn repeated_run_measurements_reuse_the_cached_shaped_width() -> Result<(), String> {
    let database = bundled_font_db();
    let face_id = matching_font_face(&database, "Noto Sans", 400, false)
        .ok_or("bundled Noto Sans must be available")?;
    let text = "性能回帰フィクスチャ";
    let first = cached_shaped_run(
        &database,
        face_id,
        text,
        FontShape::new(16.0, 400, false),
        None,
    )
    .ok_or("the bundled font must shape the run")?;
    let second = cached_shaped_run(
        &database,
        face_id,
        text,
        FontShape::new(16.0, 400, false),
        None,
    )
    .ok_or("the cached run must remain available")?;

    assert_eq!(first, second);
    SHAPED_RUN_CACHE.with(|cache| {
        assert!(cache.borrow().iter().any(|entry| !entry.values.is_empty()));
    });
    Ok(())
}

#[test]
fn default_width_cache_retains_svg_geometry_for_the_same_shaped_run() -> Result<(), String> {
    let database = bundled_font_db();
    let face = matching_font_face(&database, "Noto Sans", 400, false)
        .ok_or("bundled Noto Sans must be available")?;
    let font = FontShape::new(16.0, 400, false);
    SHAPED_RUN_CACHE.with(|cache| cache.borrow_mut().clear());
    cached_shaped_run(&database, face, "ink", font, None).ok_or("the default run must shape")?;
    let key = ShapedRunKey::new(face, "ink", font, None);
    let cached =
        cached_shaped_run_record(&database, &key).ok_or("the default run must be cached")?;
    assert!(cached.svg_endpoints.is_some());
    assert!(cached.ink_bounds.is_some());
    Ok(())
}

#[test]
fn cached_width_keeps_distinct_text_and_kerning_settings_separate() -> Result<(), String> {
    let database = bundled_font_db();
    let face = matching_font_face(&database, "Noto Sans", 400, false)
        .ok_or("bundled Noto Sans must be available")?;
    let font = FontShape::new(16.0, 400, false);
    let kerned = cached_shaped_run(&database, face, "AV", font, None).ok_or("AV must shape")?;
    let unkerned = cached_shaped_run(&database, face, "AV", font, Some("'kern' 0"))
        .ok_or("unkerned AV must shape")?;
    let narrow = cached_shaped_run(&database, face, "II", font, None).ok_or("II must shape")?;
    assert!(unkerned > kerned);
    assert!(narrow < kerned);
    assert_eq!(
        cached_shaped_run(&database, face, "AV", font, None),
        Some(kerned)
    );
    Ok(())
}

#[test]
fn stale_font_generation_is_rejected_and_replaced() {
    super::generation_tests::assert_file_replacement_rejects_all_stale_runs();
}

#[test]
fn removed_font_sources_do_not_reuse_cached_widths() -> Result<(), String> {
    let mut database = Arc::new((*bundled_font_db()).clone());
    let face =
        matching_font_face(&database, "Noto Sans", 400, false).ok_or("bundled font must exist")?;
    let font = FontShape::new(16.0, 400, false);
    assert!(cached_shaped_run(&database, face, "AV", font, None).is_some());
    Arc::make_mut(&mut database).remove_face(face);
    assert!(cached_shaped_run(&database, face, "AV", font, None).is_none());
    Ok(())
}

#[path = "svg_rasterize_text_shaping_cache_capacity_tests.rs"]
mod capacity;
