/* Copyright 2024 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::layout::DatabaseExt;
use super::{FallbackSelectionFn, Font, FontResolver, FontSelectionFn};
use crate::svg_engine::usvg::{FontStretch, FontStyle};
use svgtypes::FontFamily;

impl FontResolver<'_> {
    /// Creates a default font selection resolver.
    ///
    /// The default implementation forwards to
    /// [`query`](fontdb::Database::query) on the font database specified in the
    /// [`Options`](crate::svg_engine::usvg::Options).
    pub fn default_font_selector() -> FontSelectionFn<'static> {
        Box::new(move |font, fontdb| {
            let name_list = fontdb_families(font);

            let query = fontdb::Query {
                families: &name_list,
                weight: fontdb::Weight(font.weight),
                stretch: fontdb_stretch(font.stretch),
                style: fontdb_style(font.style),
            };

            let id = fontdb.query(&query);
            if id.is_none() {
                log_missing_font(font);
            }

            id
        })
    }

    /// Creates a default font fallback selection resolver.
    ///
    /// The default implementation searches through the entire `fontdb`
    /// to find a font that has the correct style and supports the character.
    pub fn default_fallback_selector() -> FallbackSelectionFn<'static> {
        Box::new(|c, exclude_fonts, fontdb| {
            let base_font_id = exclude_fonts[0];
            let base_face = fontdb.face(base_font_id)?;

            /* Iterate over fonts and check if any of them support the specified char. */
            for face in fontdb.faces() {
                /* Ignore fonts, that were used for shaping already. */
                if exclude_fonts.contains(&face.id) {
                    continue;
                }

                /* Check that the new face has the same style. */
                if base_face.style != face.style
                    && base_face.weight != face.weight
                    && base_face.stretch != face.stretch
                {
                    continue;
                }

                if !fontdb.has_char(face.id, c) {
                    continue;
                }

                log_fallback(base_face, face);
                return Some(face.id);
            }

            None
        })
    }
}

fn fontdb_families(font: &Font) -> Vec<fontdb::Family<'_>> {
    let mut name_list = Vec::new();
    for family in &font.families {
        name_list.push(match family {
            FontFamily::Serif => fontdb::Family::Serif,
            FontFamily::SansSerif => fontdb::Family::SansSerif,
            FontFamily::Cursive => fontdb::Family::Cursive,
            FontFamily::Fantasy => fontdb::Family::Fantasy,
            FontFamily::Monospace => fontdb::Family::Monospace,
            FontFamily::Named(s) => fontdb::Family::Name(s),
        });
    }
    name_list.push(fontdb::Family::Serif);
    name_list
}

fn log_missing_font(font: &Font) {
    log::warn!(
        "No match for '{}' font-family.",
        font.families
            .iter()
            .map(|f| f.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
}

fn fontdb_stretch(stretch: FontStretch) -> fontdb::Stretch {
    match stretch {
        FontStretch::UltraCondensed => fontdb::Stretch::UltraCondensed,
        FontStretch::ExtraCondensed => fontdb::Stretch::ExtraCondensed,
        FontStretch::Condensed => fontdb::Stretch::Condensed,
        FontStretch::SemiCondensed => fontdb::Stretch::SemiCondensed,
        FontStretch::Normal => fontdb::Stretch::Normal,
        FontStretch::SemiExpanded => fontdb::Stretch::SemiExpanded,
        FontStretch::Expanded => fontdb::Stretch::Expanded,
        FontStretch::ExtraExpanded => fontdb::Stretch::ExtraExpanded,
        FontStretch::UltraExpanded => fontdb::Stretch::UltraExpanded,
    }
}

fn fontdb_style(style: FontStyle) -> fontdb::Style {
    match style {
        FontStyle::Normal => fontdb::Style::Normal,
        FontStyle::Italic => fontdb::Style::Italic,
        FontStyle::Oblique => fontdb::Style::Oblique,
    }
}

fn log_fallback(base_face: &fontdb::FaceInfo, face: &fontdb::FaceInfo) {
    let base_family = base_face
        .families
        .iter()
        .find(|f| f.1 == fontdb::Language::English_UnitedStates)
        .unwrap_or(&base_face.families[0]);
    let new_family = face
        .families
        .iter()
        .find(|f| f.1 == fontdb::Language::English_UnitedStates)
        .unwrap_or(&face.families[0]);
    log::warn!("Fallback from {} to {}.", base_family.0, new_family.0);
}
