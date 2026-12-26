use super::{
    css_stretch_match_rank, css_style_match_rank, fallback_attribute_score, font_has_char,
    matching_fallback_face, matching_font_face,
};
#[cfg(not(target_os = "macos"))]
use crate::markdown::svg_rasterize::font::platform::{PlatformFontStrategy, font_platform};
use crate::markdown::svg_rasterize::font::{bundled_font_db, html_font_db_for_text};
use resvg::usvg;
use resvg::usvg::fontdb::{Database, ID, Source, Stretch, Style, Weight};
use std::sync::Arc;

fn shaping_face_has_char(database: &Database, face_id: ID, character: char) -> bool {
    database
        .with_face_data(face_id, |data, face_index| {
            rustybuzz::Face::from_slice(data, face_index)
                .is_some_and(|face| face.glyph_index(character).is_some())
        })
        .unwrap_or(false)
}

fn full_scan_shaping_fallback(
    database: &Database,
    base_face_id: ID,
    character: char,
    requested_weight: u16,
    requested_italic: bool,
) -> Option<ID> {
    database.face(base_face_id)?;
    let requested_style = if requested_italic {
        Style::Italic
    } else {
        Style::Normal
    };
    database
        .faces()
        .filter(|face| face.id != base_face_id)
        .filter(|face| shaping_face_has_char(database, face.id, character))
        .min_by_key(|face| {
            fallback_attribute_score(
                face.style,
                face.weight,
                face.stretch,
                requested_style,
                Weight(requested_weight),
                Stretch::Normal,
            )
        })
        .map(|face| face.id)
}

fn expected_html_cjk_fallback(
    database: &Database,
    base_face_id: ID,
    character: char,
    requested_weight: u16,
    requested_italic: bool,
) -> Option<ID> {
    #[cfg(not(target_os = "macos"))]
    {
        let requested_style = if requested_italic {
            Style::Italic
        } else {
            Style::Normal
        };
        if let Some(preferred) = font_platform()
            .cjk_fallback_face(database, character, requested_weight, requested_style)
            .filter(|id| *id != base_face_id)
            .filter(|id| shaping_face_has_char(database, *id, character))
        {
            return Some(preferred);
        }
    }
    full_scan_shaping_fallback(
        database,
        base_face_id,
        character,
        requested_weight,
        requested_italic,
    )
}

struct FallbackFixture {
    database: Database,
    base: ID,
    regular_first: ID,
    italic_first: ID,
    bold: ID,
}

const REGULAR_WEIGHT: u16 = 400;
const BOLD_WEIGHT: u16 = 700;
const SFNT_RECORD_BYTES: usize = 16;
const SFNT_HEADER_BYTES: usize = 12;
const SFNT_OFFSET_FIELD: usize = 8;
const SFNT_TABLE_COUNT: std::ops::Range<usize> = 4..6;
const TTC_PAIR_HEADER: u32 = 20;
const TTC_VERSION_ONE: u32 = 0x0001_0000;

fn bundled_latin_face() -> Result<usvg::fontdb::FaceInfo, String> {
    let database = bundled_font_db();
    let face_id = matching_font_face(&database, "Noto Sans", REGULAR_WEIGHT, false)
        .ok_or("bundled Latin face must exist")?;
    database
        .face(face_id)
        .cloned()
        .ok_or("bundled face must exist".to_string())
}

pub(super) fn duplicate_sfnt_as_two_face_ttc(sfnt: &[u8]) -> Result<Vec<u8>, String> {
    let table_count = sfnt_table_count(sfnt)?;
    let directory_end = table_count
        .checked_mul(SFNT_RECORD_BYTES)
        .and_then(|length| length.checked_add(SFNT_HEADER_BYTES))
        .ok_or("SFNT table directory length overflowed")?;
    if sfnt.len() < directory_end {
        return Err("SFNT table directory is truncated".to_string());
    }
    let capacity = sfnt
        .len()
        .checked_add(TTC_PAIR_HEADER as usize)
        .ok_or("TTC fixture length overflowed")?;
    let mut ttc = Vec::with_capacity(capacity);
    ttc.extend_from_slice(b"ttcf");
    ttc.extend_from_slice(&TTC_VERSION_ONE.to_be_bytes());
    ttc.extend_from_slice(&2_u32.to_be_bytes());
    ttc.extend_from_slice(&TTC_PAIR_HEADER.to_be_bytes());
    ttc.extend_from_slice(&TTC_PAIR_HEADER.to_be_bytes());
    ttc.extend_from_slice(sfnt);
    relocate_ttc_table_offsets(&mut ttc, table_count)?;
    Ok(ttc)
}

fn sfnt_table_count(sfnt: &[u8]) -> Result<usize, String> {
    let count = sfnt
        .get(SFNT_TABLE_COUNT)
        .ok_or("SFNT table count must exist")?;
    Ok(u16::from_be_bytes([count[0], count[1]]) as usize)
}

fn relocate_ttc_table_offsets(ttc: &mut [u8], table_count: usize) -> Result<(), String> {
    for index in 0..table_count {
        let offset = TTC_PAIR_HEADER as usize
            + SFNT_HEADER_BYTES
            + index * SFNT_RECORD_BYTES
            + SFNT_OFFSET_FIELD;
        let table_offset = ttc
            .get(offset..offset + size_of::<u32>())
            .ok_or("SFNT table offset must exist")?;
        let absolute = u32::from_be_bytes(
            table_offset
                .try_into()
                .map_err(|_| "SFNT table offset must exist")?,
        )
        .checked_add(TTC_PAIR_HEADER)
        .ok_or("TTC table offset overflowed")?;
        ttc.get_mut(offset..offset + size_of::<u32>())
            .ok_or("TTC table offset must exist")?
            .copy_from_slice(&absolute.to_be_bytes());
    }
    Ok(())
}

#[path = "svg_rasterize_text_font_family_inline_tests.rs"]
mod family;

#[path = "svg_rasterize_text_font_fallback_oracle_inline_tests.rs"]
mod fallback_oracle;

#[path = "svg_rasterize_text_font_glyph_probe_inline_tests.rs"]
mod glyph_probe;

#[path = "svg_rasterize_text_font_fallback_selection_inline_tests.rs"]
mod fallback_selection;
