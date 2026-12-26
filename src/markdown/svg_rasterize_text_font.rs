#[path = "svg_rasterize_text_cmap_cache.rs"]
mod cmap_cache;
#[path = "svg_rasterize_text_file_generation.rs"]
mod file_generation;
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[path = "svg_rasterize_text_filesystem_policy.rs"]
mod filesystem_policy;
#[path = "svg_rasterize_text_glyph_cache.rs"]
mod glyph_cache;
#[path = "svg_rasterize_text_stamp_batch.rs"]
mod stamp_batch;
#[cfg(target_os = "macos")]
pub(in crate::markdown::svg_rasterize) use file_generation::{
    FileStamp, observe_path_stamp, stamp_open_font_file, stamp_path_uncached,
};
pub(super) use file_generation::{
    FontSourceGeneration, font_source_generation, font_source_generation_uncached,
    observe_file_face_generation,
};
pub(super) use glyph_cache::cached_font_has_char_with_generation;
#[cfg(windows)]
pub(super) use stamp_batch::{enable_windows_font_snapshots, windows_font_snapshot};
pub(super) use stamp_batch::{memo_usable, with_reusable_stamp_batch, with_validated_stamp_batch};

pub(super) fn with_render_scoped_stamp_batch<T>(operation: impl FnMut() -> T) -> T {
    stamp_batch::with_render_scoped_stamp_batch(operation)
}
#[cfg(test)]
pub(super) fn file_stamp_durable_reusable(path: &std::path::Path) -> bool {
    file_generation::stamp_path_uncached(path).is_ok_and(|stamp| stamp.durable_reusable())
}
#[cfg(target_os = "macos")]
#[path = "svg_rasterize_text_font_platform_fallback.rs"]
pub(super) mod platform_fallback;
#[path = "svg_rasterize_text_font_score.rs"]
mod score;
use resvg::usvg;
use score::fallback_face_attribute_score;
#[cfg(test)]
use score::{css_stretch_match_rank, css_style_match_rank, fallback_attribute_score};
#[derive(Clone, Copy)]
struct FallbackAttributes {
    weight: u16,
    style: usvg::fontdb::Style,
    stretch: usvg::fontdb::Stretch,
}

fn fallback_attributes(weight: u16, italic: bool) -> FallbackAttributes {
    FallbackAttributes {
        weight,
        style: requested_font_style(italic),
        stretch: usvg::fontdb::Stretch::Normal,
    }
}
#[path = "svg_rasterize_text_font_family.rs"]
mod family;
#[cfg(any(test, target_os = "macos"))]
pub(super) use family::css_font_family_names;
#[cfg(test)]
pub(super) use family::fontdb_family;
pub(super) use family::matching_font_face;

#[cfg(test)]
pub(super) fn font_runs(
    database: &usvg::fontdb::Database,
    base_face_id: usvg::fontdb::ID,
    text: &str,
) -> Vec<(usvg::fontdb::ID, String)> {
    let mut runs: Vec<(usvg::fontdb::ID, String)> = Vec::new();
    for character in text.chars() {
        let face_id = resolved_base_face(database, base_face_id, character);
        append_font_run(&mut runs, face_id, character);
    }
    runs
}
pub(super) fn append_font_run(
    runs: &mut Vec<(usvg::fontdb::ID, String)>,
    face_id: usvg::fontdb::ID,
    character: char,
) {
    if let Some((run_face_id, run)) = runs.last_mut()
        && *run_face_id == face_id
    {
        run.push(character);
    } else {
        runs.push((face_id, character.to_string()));
    }
}
#[cfg(test)]
fn resolved_base_face(
    database: &usvg::fontdb::Database,
    base_face_id: usvg::fontdb::ID,
    character: char,
) -> usvg::fontdb::ID {
    if font_has_char(database, base_face_id, character) {
        return base_face_id;
    }
    let (weight, italic) = database
        .face(base_face_id)
        .map_or((usvg::fontdb::Weight::NORMAL.0, false), |face| {
            (face.weight.0, face.style == usvg::fontdb::Style::Italic)
        });
    matching_fallback_face(database, base_face_id, character, weight, italic)
        .unwrap_or(base_face_id)
}
#[cfg(test)]
pub(super) fn matching_fallback_face(
    database: &usvg::fontdb::Database,
    base_face_id: usvg::fontdb::ID,
    character: char,
    requested_weight: u16,
    requested_italic: bool,
) -> Option<usvg::fontdb::ID> {
    matching_fallback_with_probe(
        database,
        base_face_id,
        character,
        requested_weight,
        requested_italic,
        |id, ch| probe_font_has_char(database, id, ch),
    )
    .0
}
pub(super) fn matching_fallback_with_probe(
    database: &usvg::fontdb::Database,
    base_face_id: usvg::fontdb::ID,
    character: char,
    requested_weight: u16,
    requested_italic: bool,
    probe: impl FnMut(usvg::fontdb::ID, char) -> Option<bool>,
) -> (Option<usvg::fontdb::ID>, bool) {
    #[cfg(target_os = "macos")]
    return matching_fallback_macos(
        database,
        base_face_id,
        character,
        requested_weight,
        requested_italic,
        probe,
    );
    #[cfg(not(target_os = "macos"))]
    matching_fallback_nonmacos(
        database,
        base_face_id,
        character,
        requested_weight,
        requested_italic,
        probe,
    )
}

#[path = "svg_rasterize_text_font_requested.rs"]
mod requested;
pub(super) use requested::matching_fallback_with_request;
#[cfg(test)]
use requested::requested_preflight;

#[path = "svg_rasterize_text_font_fallback.rs"]
mod fallback;
#[cfg(not(target_os = "macos"))]
use fallback::matching_fallback_nonmacos;
use fallback::matching_fallback_regular;
#[cfg(target_os = "macos")]
use fallback::{AliasProbe, matching_fallback_macos, system_ui_bold_alias};

#[path = "svg_rasterize_text_font_scan.rs"]
mod scan;
use scan::scan_fallback_faces;

fn requested_font_style(italic: bool) -> usvg::fontdb::Style {
    if italic {
        usvg::fontdb::Style::Italic
    } else {
        usvg::fontdb::Style::Normal
    }
}
#[cfg(test)]
pub(super) fn font_has_char(
    database: &usvg::fontdb::Database,
    face_id: usvg::fontdb::ID,
    character: char,
) -> bool {
    probe_font_has_char(database, face_id, character).unwrap_or(false)
}
#[path = "svg_rasterize_text_font_face_data.rs"]
mod face_data;
use face_data::probe_font_has_char;
pub(super) use face_data::with_layout_font_face_data;
#[cfg(test)]
#[path = "svg_rasterize_text_font_db_token_tests.rs"]
mod db_token_tests;
#[cfg(all(test, target_os = "macos"))]
#[path = "svg_rasterize_text_font_interface_bold_tests.rs"]
mod interface_bold_tests;
#[cfg(test)]
#[path = "svg_rasterize_text_font_requested_tests.rs"]
mod requested_tests;
#[cfg(test)]
#[path = "svg_rasterize_text_font_suite_tests.rs"]
mod tests;
