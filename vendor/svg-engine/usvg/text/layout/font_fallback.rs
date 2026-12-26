/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::font_database::DatabaseExt;
use super::font_dispatch::shape_text_with_font;
use super::{Glyph, ResolvedFont};
use crate::svg_engine::usvg::{Font, FontOpticalSizing, FontResolver};
use fontdb::ID;
use std::sync::Arc;

impl Glyph {
    /// Text shaping with font fallback.
    pub(crate) fn shape_text(
        text: &str,
        font: Arc<ResolvedFont>,
        small_caps: bool,
        apply_kerning: bool,
        requested_font: &crate::svg_engine::usvg::Font,
        font_size: f32,
        font_optical_sizing: crate::svg_engine::usvg::FontOpticalSizing,
        resolver: &FontResolver,
        fontdb: &mut Arc<fontdb::Database>,
    ) -> Vec<Glyph> {
        let context = FallbackContext {
            text,
            small_caps,
            apply_kerning,
            requested_font,
            font_size,
            font_optical_sizing,
            resolver,
        };
        let glyphs = shape_with_fallback(&context, font, fontdb);
        warn_missing_glyphs(text, &glyphs);
        glyphs
    }
}

struct FallbackContext<'a> {
    text: &'a str,
    small_caps: bool,
    apply_kerning: bool,
    requested_font: &'a Font,
    font_size: f32,
    font_optical_sizing: FontOpticalSizing,
    resolver: &'a FontResolver<'a>,
}

fn shape_with_fallback(
    context: &FallbackContext<'_>,
    font: Arc<ResolvedFont>,
    fontdb: &mut Arc<fontdb::Database>,
) -> Vec<Glyph> {
    let mut glyphs = shape_with_selected_font(context, font.clone(), fontdb);
    let mut used_fonts = vec![font.id];
    loop {
        let missing = glyphs
            .iter()
            .find(|glyph| glyph.is_missing())
            .map(|glyph| glyph.byte_idx.char_from(context.text));
        let Some(c) = missing else { break };
        let Some(fallback_font) = select_fallback_font(context, c, &used_fonts, fontdb) else {
            break;
        };
        let fallback_glyphs = shape_with_selected_font(context, fallback_font.clone(), fontdb);
        if !merge_fallback_glyphs(&mut glyphs, fallback_glyphs) {
            break;
        }
        used_fonts.push(fallback_font.id);
    }
    glyphs
}

fn shape_with_selected_font(
    context: &FallbackContext<'_>,
    font: Arc<ResolvedFont>,
    fontdb: &fontdb::Database,
) -> Vec<Glyph> {
    shape_text_with_font(
        context.text,
        font,
        context.small_caps,
        context.apply_kerning,
        context.requested_font.variations(),
        context.font_size,
        context.font_optical_sizing,
        fontdb,
    )
    .unwrap_or_default()
}

fn select_fallback_font(
    context: &FallbackContext<'_>,
    c: char,
    used_fonts: &[ID],
    fontdb: &mut Arc<fontdb::Database>,
) -> Option<Arc<ResolvedFont>> {
    let selected = match &context.resolver.select_styled_fallback {
        Some(selector) => selector(context.requested_font, c, used_fonts, fontdb),
        None => (context.resolver.select_fallback)(c, used_fonts, fontdb),
    };
    selected
        .and_then(|id| fontdb.load_font(id, context.requested_font.variations()))
        .map(Arc::new)
}

fn merge_fallback_glyphs(glyphs: &mut Vec<Glyph>, fallback: Vec<Glyph>) -> bool {
    let all_matched = fallback.iter().all(|g| !g.is_missing());
    let same_boundaries = glyphs.len() == fallback.len()
        && glyphs
            .iter()
            .zip(&fallback)
            .all(|(primary, other)| primary.byte_idx == other.byte_idx);
    if all_matched && !same_boundaries {
        *glyphs = fallback;
        return false;
    }
    if glyphs.len() != fallback.len() {
        return false;
    }
    if all_matched && same_boundaries {
        replace_missing_clusters(glyphs, &fallback);
    } else {
        for i in 0..glyphs.len() {
            if glyphs[i].is_missing() && !fallback[i].is_missing() {
                glyphs[i] = fallback[i].clone();
            }
        }
    }
    true
}

fn warn_missing_glyphs(text: &str, glyphs: &[Glyph]) {
    for glyph in glyphs {
        if glyph.is_missing() {
            let c = glyph.byte_idx.char_from(text);
            log::warn!(
                "No fonts with a {}/U+{:X} character were found.",
                c,
                c as u32
            );
        }
    }
}

fn replace_missing_clusters(glyphs: &mut [Glyph], fallback_glyphs: &[Glyph]) {
    let mut start = 0;
    while start < glyphs.len() {
        let cluster = glyphs[start].byte_idx;
        let mut end = start + 1;
        while end < glyphs.len() && glyphs[end].byte_idx == cluster {
            end += 1;
        }
        if glyphs[start..end].iter().any(Glyph::is_missing) {
            glyphs[start..end].clone_from_slice(&fallback_glyphs[start..end]);
        }
        start = end;
    }
}
