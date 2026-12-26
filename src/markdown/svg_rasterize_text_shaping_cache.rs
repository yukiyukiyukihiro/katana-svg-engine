use super::FontShape;
use super::TextSpacingTrim;
use super::font::{FontSourceGeneration, font_source_generation};
use super::harfrust::shape_text_with_face_with_trim;
use resvg::usvg;
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, Weak},
};

const MAX_CACHED_SHAPED_RUN_DATABASES: usize = 8;
const MAX_CACHED_SHAPED_RUNS: usize = 4096;
const MAX_CACHED_SHAPED_RUN_BYTES: usize = 4 * 1024 * 1024;
const SHA256_DIGEST_BYTES: usize = 32;

#[path = "svg_rasterize_text_shaping_cache_generation.rs"]
mod generation;

#[cfg(test)]
#[path = "svg_rasterize_text_shaping_cache_generation_tests.rs"]
pub(super) mod generation_tests;

#[derive(Clone, Hash, PartialEq, Eq)]
struct ShapedRunKey {
    face_id: usvg::fontdb::ID,
    text_sha256: [u8; SHA256_DIGEST_BYTES],
    source_bytes: usize,
    font_size_bits: u32,
    weight: u16,
    italic: bool,
    font_feature_sha256: Option<[u8; SHA256_DIGEST_BYTES]>,
    trim: TextSpacingTrim,
}

#[derive(Clone, Copy)]
struct CachedShapedRun {
    advance: f32,
    svg_endpoints: Option<(f32, f32)>,
    ink_bounds: Option<super::harfrust::SvgInkBounds>,
}

struct ShapedRunCacheEntry {
    database: Weak<usvg::fontdb::Database>,
    values: HashMap<ShapedRunKey, CachedShapedRun>,
    generations: HashMap<usvg::fontdb::ID, generation::FaceGeneration>,
    retained_bytes: usize,
}

thread_local! {
    static SHAPED_RUN_CACHE: RefCell<Vec<ShapedRunCacheEntry>> = const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub(super) fn cached_shaped_run(
    database: &Arc<usvg::fontdb::Database>,
    face_id: usvg::fontdb::ID,
    text: &str,
    font: FontShape,
    font_feature_settings: Option<&str>,
) -> Option<f32> {
    cached_shaped_run_with_trim(database, face_id, text, font, font_feature_settings)
}

pub(super) fn cached_shaped_run_with_trim(
    database: &Arc<usvg::fontdb::Database>,
    face_id: usvg::fontdb::ID,
    text: &str,
    font: FontShape,
    font_feature_settings: Option<&str>,
) -> Option<f32> {
    let key = ShapedRunKey::new(face_id, text, font, font_feature_settings);
    let before = font_source_generation(database, face_id);
    if let Some(run) = cached_shaped_run_record_for_generation(database, &key, &before) {
        return Some(run.advance);
    }
    let (width, full_metrics) =
        shape_run_for_cache(database, face_id, text, font, font_feature_settings)?;
    let after = font_source_generation(database, face_id);
    if before != after {
        return None;
    }
    cache_run_after_generation(database, key, width, full_metrics, after);
    Some(width)
}

fn shape_run_for_cache(
    database: &Arc<usvg::fontdb::Database>,
    face_id: usvg::fontdb::ID,
    text: &str,
    font: FontShape,
    font_feature_settings: Option<&str>,
) -> Option<(f32, Option<super::harfrust::SvgTextRunMetrics>)> {
    let full_metrics = cacheable_svg_metrics(database, face_id, text, font, font_feature_settings);
    let width = full_metrics.map_or_else(
        || shape_text_with_face_with_trim(database, face_id, text, font, font_feature_settings),
        |metrics| Some(metrics.advance),
    )?;
    Some((width, full_metrics))
}

fn cacheable_svg_metrics(
    database: &Arc<usvg::fontdb::Database>,
    face_id: usvg::fontdb::ID,
    text: &str,
    font: FontShape,
    settings: Option<&str>,
) -> Option<super::harfrust::SvgTextRunMetrics> {
    (settings.is_none() && !super::features::has_han_candidate(text)).then(|| {
        super::harfrust::shape_svg_run_metrics_with_face(database, face_id, text, font, false)
            .map(|(metrics, _)| metrics)
    })?
}

fn cache_run_after_generation(
    database: &Arc<usvg::fontdb::Database>,
    key: ShapedRunKey,
    width: f32,
    full_metrics: Option<super::harfrust::SvgTextRunMetrics>,
    generation: FontSourceGeneration,
) {
    if !generation.reusable() {
        return;
    }
    if let Some(metrics) = full_metrics {
        cache_shaped_run_record(
            database,
            key,
            CachedShapedRun {
                advance: metrics.advance,
                svg_endpoints: Some((metrics.ascent, metrics.descent)),
                ink_bounds: metrics.ink_bounds,
            },
            generation,
        );
    } else {
        cache_shaped_run_width(database, key, width, generation);
    }
}

#[cfg(test)]
fn cached_shaped_run_width(
    database: &Arc<usvg::fontdb::Database>,
    key: &ShapedRunKey,
) -> Option<f32> {
    cached_shaped_run_record(database, key).map(|run| run.advance)
}

#[cfg(test)]
fn cached_shaped_run_record(
    database: &Arc<usvg::fontdb::Database>,
    key: &ShapedRunKey,
) -> Option<CachedShapedRun> {
    let generation = font_source_generation(database, key.face_id);
    if !generation.reusable() {
        return None;
    }
    cached_shaped_run_record_for_generation(database, key, &generation)
}

#[path = "svg_rasterize_text_shaping_cache_store.rs"]
mod store;
use store::{
    cache_shaped_run_record, cache_shaped_run_width, cached_shaped_run_record_for_generation,
};
#[cfg(test)]
use store::{evict_shaped_runs_for_insertion, shaped_run_cache_entry};

#[path = "svg_rasterize_text_shaping_cache_svg.rs"]
mod svg;
pub(super) use svg::cached_svg_run;
#[cfg(test)]
use svg::validate_and_cache_svg_run;

#[cfg(test)]
#[path = "svg_rasterize_text_shaping_cache_suite_tests.rs"]
mod tests;
