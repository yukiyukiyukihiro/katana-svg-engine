#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
#[path = "svg_rasterize_html_font_lazy_diagnostic_tests.rs"]
mod lazy_diagnostic;
#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
pub(in crate::markdown::svg_rasterize) use lazy_diagnostic::record_actual_selected_face;
#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
pub use lazy_diagnostic::{
    FontSourceCapture, Mode as FontSourceCaptureMode, SourceRoute as FontSourceRoute,
};
#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_font_lazy_parse.rs"]
mod lazy_parse;
#[cfg(target_os = "macos")]
pub(in super::super) use lazy_parse::rasterize as rasterize_html_known_or_eager;
#[path = "svg_rasterize_html_font_entities.rs"]
mod entities;
#[path = "svg_rasterize_html_font_request.rs"]
mod request;
#[path = "svg_rasterize_html_font_sources.rs"]
mod sources;
#[cfg(target_os = "macos")]
pub(in crate::markdown::svg_rasterize) use sources::{
    bold_alias_id, has_native_interface_candidate, is_interface_face, is_internal_family,
    is_system_ui_primary,
};
#[path = "svg_rasterize_html_font_system.rs"]
mod system;
pub(in crate::markdown::svg_rasterize) use system::platform;

#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_font_known_admission.rs"]
mod admission;
#[path = "svg_rasterize_html_font_discovery.rs"]
mod discovery;
#[path = "svg_rasterize_html_font_discovery_cache.rs"]
mod discovery_cache;
#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_font_creation_proof.rs"]
mod proof;
#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_font_shared_raster.rs"]
mod shared_raster;
use discovery::CacheValue;
#[cfg(target_os = "macos")]
pub(in crate::markdown::svg_rasterize) use discovery::DiscoveryMode;
pub(in crate::markdown::svg_rasterize) use discovery::{DatabaseKey, MeasuredDatabase};
pub(in super::super) use discovery_cache::{html_font_db_for_measured_text, measured_database};
#[cfg(all(test, target_os = "macos"))]
pub(in crate::markdown::svg_rasterize) use shared_raster::render_html_with_options;
#[cfg(test)]
#[path = "svg_rasterize_html_font_request_tests.rs"]
mod request_tests;

pub(in super::super) use request::HtmlFontRequest;
#[cfg(target_os = "macos")]
pub(in crate::markdown::svg_rasterize) use request::is_cjk_character;
#[cfg(target_os = "macos")]
pub(in crate::markdown::svg_rasterize) use request::needs_native_script_fallback;
use resvg::usvg;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, OnceLock},
};

const MAX_CACHED_HTML_FONT_DATABASES: usize = 8;

struct HtmlFontDatabaseCache {
    entries: VecDeque<(DatabaseKey, CacheValue)>,
}

impl HtmlFontDatabaseCache {
    fn get_or_load(&mut self, request: HtmlFontRequest) -> Arc<usvg::fontdb::Database> {
        self.get_mode(DatabaseKey::eager(request)).database
    }
}

pub(in super::super) fn html_rasterizer_options(markup: &str) -> usvg::Options<'static> {
    let database = html_font_db_for_markup(markup);
    #[cfg(target_os = "macos")]
    let (database, use_native_outline) = {
        let extended = crate::markdown::svg_rasterize::native_html_faces::apply(markup, &database);
        let use_native_outline = !Arc::ptr_eq(&extended, &database);
        (extended, use_native_outline)
    };
    let mut options = super::rasterizer_options_with_font_db(database);
    super::super::text_shaping::install_html_font_resolver(&mut options);
    #[cfg(target_os = "macos")]
    if use_native_outline {
        options.font_resolver.glyph_outline_fallback = Some(Box::new(
            crate::markdown::svg_rasterize::native_html_faces::glyph_outline,
        ));
    }
    options
}

pub(in super::super) fn html_font_db_for_markup(markup: &str) -> Arc<usvg::fontdb::Database> {
    html_font_db_for_request(html_font_cache(), HtmlFontRequest::from_markup(markup))
}

#[cfg(any(test, feature = "test-support"))]
pub(in super::super) fn html_font_db_for_text(
    font_family: &str,
    text: &str,
) -> Arc<usvg::fontdb::Database> {
    html_font_db_for_request(
        html_font_cache(),
        HtmlFontRequest::from_text(font_family, text),
    )
}

fn html_font_db_for_request(
    cache: &Mutex<HtmlFontDatabaseCache>,
    request: HtmlFontRequest,
) -> Arc<usvg::fontdb::Database> {
    get_or_load_from_lock(cache.lock(), request)
}

fn get_or_load_from_lock(
    lock: std::sync::LockResult<std::sync::MutexGuard<'_, HtmlFontDatabaseCache>>,
    request: HtmlFontRequest,
) -> Arc<usvg::fontdb::Database> {
    cache_guard(lock).get_or_load(request)
}

fn cache_guard(
    lock: std::sync::LockResult<std::sync::MutexGuard<'_, HtmlFontDatabaseCache>>,
) -> std::sync::MutexGuard<'_, HtmlFontDatabaseCache> {
    lock.unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn html_font_cache() -> &'static Mutex<HtmlFontDatabaseCache> {
    static CACHE: OnceLock<Mutex<HtmlFontDatabaseCache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Mutex::new(HtmlFontDatabaseCache {
            entries: VecDeque::new(),
        })
    })
}

#[cfg(test)]
#[path = "svg_rasterize_html_font_memory_snapshot.rs"]
mod memory;
#[cfg(test)]
use memory::parse_process_rss;
#[cfg(test)]
pub(in super::super) use memory::{
    HtmlFontMemorySnapshot, current_process_rss_kib, html_font_memory_snapshot,
};

#[cfg(test)]
#[path = "svg_rasterize_html_font_tests.rs"]
mod tests;

#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
#[path = "svg_rasterize_html_font_decision_observer.rs"]
mod decision_observer;

#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
#[path = "svg_rasterize_html_font_admission_test_support.rs"]
pub mod admission_test_support;

#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
#[path = "svg_rasterize_html_font_generic_sans_file_shared_diagnostic_tests.rs"]
pub mod file_shared_diagnostic;

#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
#[path = "svg_rasterize_html_font_generic_sans_face_comparison.rs"]
mod generic_sans_face_comparison;

#[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
#[path = "svg_rasterize_html_font_raster_observer.rs"]
pub(in crate::markdown::svg_rasterize) mod raster_observer;

#[cfg(all(test, target_os = "macos"))]
#[path = "svg_rasterize_html_font_cache_test_support.rs"]
mod cache_test_support;

#[cfg(test)]
#[path = "svg_rasterize_html_font_diagnostic_binary_fixture.rs"]
mod diagnostic_binary_fixture;
