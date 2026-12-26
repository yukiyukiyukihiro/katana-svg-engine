use super::font::{append_font_run, matching_fallback_with_probe};
#[path = "svg_rasterize_text_fallback_generation.rs"]
mod fallback_generation;
use fallback_generation::{
    FallbackResolution, FileGenerationDependencies, probe_with_generation, selection_for_cache,
    selection_is_current,
};
#[path = "svg_rasterize_text_fallback_cache.rs"]
mod fallback_cache;
use fallback_cache::{HtmlFallbackKey, insert_cached, lookup_cached, remove_cached};
#[cfg(test)]
use fallback_generation::{FontSourceGeneration, MAX_FILE_DEPENDENCIES};
use resvg::usvg;
use std::collections::HashMap;
use std::sync::Arc;

pub(super) fn html_font_runs(
    database: &Arc<usvg::fontdb::Database>,
    base_face_id: usvg::fontdb::ID,
    text: &str,
    requested_weight: u16,
    requested_italic: bool,
) -> Vec<(usvg::fontdb::ID, String)> {
    super::font::with_reusable_stamp_batch(|| {
        html_font_runs_without_stamp_batch(
            database,
            base_face_id,
            text,
            requested_weight,
            requested_italic,
        )
    })
}

fn html_font_runs_without_stamp_batch(
    database: &Arc<usvg::fontdb::Database>,
    base_face_id: usvg::fontdb::ID,
    text: &str,
    requested_weight: u16,
    requested_italic: bool,
) -> Vec<(usvg::fontdb::ID, String)> {
    let mut runs: Vec<(usvg::fontdb::ID, String)> = Vec::new();
    let mut render_faces = HashMap::new();
    for character in text.chars() {
        let face_id = cached_html_face(
            database,
            base_face_id,
            character,
            requested_weight,
            requested_italic,
            &mut render_faces,
        );
        append_font_run(&mut runs, face_id, character);
    }
    runs
}

fn cached_html_face(
    database: &Arc<usvg::fontdb::Database>,
    base_face_id: usvg::fontdb::ID,
    character: char,
    requested_weight: u16,
    requested_italic: bool,
    render_faces: &mut HashMap<HtmlFallbackKey, usvg::fontdb::ID>,
) -> usvg::fontdb::ID {
    let key = HtmlFallbackKey {
        base_face_id,
        character,
        requested_weight,
        requested_italic,
    };
    cached_html_face_for_key(database, key, render_faces)
}

fn cached_html_face_for_key(
    database: &Arc<usvg::fontdb::Database>,
    key: HtmlFallbackKey,
    render_faces: &mut HashMap<HtmlFallbackKey, usvg::fontdb::ID>,
) -> usvg::fontdb::ID {
    if let Some(face_id) = render_faces.get(&key) {
        return *face_id;
    }
    let cached = lookup_cached(database, key);
    if let Some(selection) = cached {
        if selection_is_current(database, &selection) {
            render_faces.insert(key, selection.face_id);
            return selection.face_id;
        }
        remove_cached(database, key);
    }
    let resolution = resolve_html_fallback_face(database, key);
    let face_id = resolution.face_id;
    if let Some(selection) = selection_for_cache(resolution) {
        insert_cached(database, key, selection);
    }
    render_faces.insert(key, face_id);
    face_id
}

fn resolve_html_fallback_face(
    database: &Arc<usvg::fontdb::Database>,
    key: HtmlFallbackKey,
) -> FallbackResolution {
    let mut dependencies = FileGenerationDependencies::new();
    let (face_id, cacheable) = {
        let mut probe = |id, ch| probe_with_generation(database, id, ch, &mut dependencies);
        let support = probe(key.base_face_id, key.character);
        if support == Some(true) {
            (key.base_face_id, true)
        } else {
            let (fallback, cacheable) = matching_fallback_with_probe(
                database,
                key.base_face_id,
                key.character,
                key.requested_weight,
                key.requested_italic,
                probe,
            );
            (
                fallback.unwrap_or(key.base_face_id),
                support.is_some() && cacheable,
            )
        }
    };
    FallbackResolution::new(face_id, cacheable, dependencies)
}

#[cfg(test)]
#[path = "svg_rasterize_text_font_fixture_support.rs"]
pub(super) mod test_support;
#[cfg(test)]
use test_support::{B_CMAP_LENGTH, b_cmap, sfnt_checksum};

#[cfg(test)]
pub(super) fn font_with_only_b_cmap(font: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (record, offset) = table_record(font, b"cmap")?;
    let (_, head) = table_record(font, b"head")?;
    let glyph = rustybuzz::ttf_parser::Face::parse(font, 0)
        .map_err(|_| "font invalid")?
        .glyph_index('B')
        .ok_or("B glyph missing")?
        .0;
    let cmap = b_cmap(glyph);
    let mut changed = font.to_vec();
    changed[offset..offset + cmap.len()].copy_from_slice(&cmap);
    changed[record + 4..record + 8].copy_from_slice(&sfnt_checksum(&cmap).to_be_bytes());
    changed[record + 12..record + 16].copy_from_slice(&B_CMAP_LENGTH.to_be_bytes());
    changed[head + 8..head + 12].fill(0);
    let adjustment = 0xB1B0_AFBA_u32.wrapping_sub(sfnt_checksum(&changed));
    changed[head + 8..head + 12].copy_from_slice(&adjustment.to_be_bytes());
    Ok(changed)
}

#[cfg(test)]
pub(super) fn table_record(
    font: &[u8],
    tag: &[u8; 4],
) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    let table_count = u16::from_be_bytes(font[4..6].try_into()?) as usize;
    for index in 0..table_count {
        let record = 12 + index * 16;
        let offset = u32::from_be_bytes(font[record + 8..record + 12].try_into()?) as usize;
        if &font[record..record + 4] == tag {
            return Ok((record, offset));
        }
    }
    Err("font table missing".into())
}

#[cfg(test)]
#[path = "svg_rasterize_text_fallback_suite_tests.rs"]
mod tests;
