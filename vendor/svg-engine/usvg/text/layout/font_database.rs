/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ResolvedFont;
use super::font_metrics::{UNITS_PER_EM_RANGE, resolved_font_from_metrics};
use crate::svg_engine::usvg::{Font, FontResolver, Text};
use fontdb::{Database, ID};
use skrifa::prelude::Size;
use skrifa::{MetadataProvider, Tag};
use std::collections::HashMap;
use std::sync::Arc;

pub(super) fn load_text_fonts(
    text_node: &Text,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
) -> FontsCache {
    let mut fonts_cache = HashMap::new();
    for span in text_node.chunks.iter().flat_map(|chunk| &chunk.spans) {
        if fonts_cache.contains_key(&span.font) {
            continue;
        }
        let Some(font) = (resolver.select_font)(&span.font, fontdb)
            .and_then(|id| fontdb.load_font(id, &span.font.variations))
        else {
            continue;
        };
        fonts_cache.insert(span.font.clone(), Arc::new(font));
    }
    fonts_cache
}

pub(crate) trait DatabaseExt {
    fn load_font(
        &self,
        id: ID,
        variations: &[crate::svg_engine::usvg::FontVariation],
    ) -> Option<ResolvedFont>;
    fn has_char(&self, id: ID, c: char) -> bool;
}

impl ResolvedFont {
    /* WHY: CSSのexは実glyphのx-heightを使い、行組み用の既存fallback metricは変更しない。 */
    pub(crate) fn css_font_x_height(
        font: &Font,
        resolver: &FontResolver<'_>,
        fontdb: &mut Arc<Database>,
    ) -> Option<f32> {
        let id = (resolver.select_font)(font, fontdb)?;
        fontdb.with_face_data(id, |data, face_index| {
            let font_ref = skrifa::FontRef::from_index(data, face_index).ok()?;
            let location = font_ref.axes().location(
                font.variations
                    .iter()
                    .map(|variation| (Tag::from_be_bytes(variation.tag), variation.value)),
            );
            let metrics = font_ref.metrics(Size::unscaled(), &location);
            if !UNITS_PER_EM_RANGE.contains(&metrics.units_per_em) {
                return None;
            }
            let x_height = metrics
                .x_height
                .filter(|height| height.is_finite() && *height > 0.0)
                .or_else(|| {
                    let glyph = font_ref.charmap().map('x')?;
                    let bounds = font_ref
                        .glyph_metrics(Size::unscaled(), &location)
                        .bounds(glyph)?;
                    let height = bounds.y_max;
                    (height.is_finite() && height > 0.0).then_some(height)
                })?;
            Some(x_height / metrics.units_per_em as f32)
        })?
    }
}

impl DatabaseExt for Database {
    #[inline(never)]
    fn load_font(
        &self,
        id: ID,
        variations: &[crate::svg_engine::usvg::FontVariation],
    ) -> Option<ResolvedFont> {
        self.with_face_data(id, |data, face_index| -> Option<ResolvedFont> {
            let font = skrifa::FontRef::from_index(data, face_index).ok()?;

            /* WHY: 可変フォントのメトリクスは選択した軸の位置に依存する。座標を正規化し、単位はフォント単位のまま扱う。 */
            let location = font.axes().location(
                variations
                    .iter()
                    .map(|v| (Tag::from_be_bytes(v.tag), v.value)),
            );
            let coords = location.coords();
            let metrics = font.metrics(Size::unscaled(), &location);

            resolved_font_from_metrics(&font, &metrics, coords, id)
        })?
    }

    #[inline(never)]
    fn has_char(&self, id: ID, c: char) -> bool {
        let res = self.with_face_data(id, |font_data, face_index| -> Option<bool> {
            let font = skrifa::FontRef::from_index(font_data, face_index).ok()?;
            let char_map = skrifa::charmap::Charmap::new(&font);
            char_map.map(c)?;
            Some(true)
        });

        res == Some(Some(true))
    }
}

pub(crate) type FontsCache = HashMap<Font, Arc<ResolvedFont>>;
