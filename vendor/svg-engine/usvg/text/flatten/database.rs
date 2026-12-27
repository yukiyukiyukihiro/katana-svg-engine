/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use fontdb::{Database, ID};
use skrifa::MetadataProvider;
use skrifa::Tag;
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider as _;

use super::{BitmapImage, DatabaseExt, FontVariation, GlyphCapabilities, Node, Tree, assets};
use crate::svg_engine::usvg::GlyphId;
use crate::svg_engine::usvg::text::OPSZ;

#[derive(Default)]
struct PathBuilder {
    builder: tiny_skia_path::PathBuilder,
}

impl OutlinePen for PathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.builder.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.builder.line_to(x, y);
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.builder.quad_to(cx0, cy0, x, y);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.builder.cubic_to(cx0, cy0, cx1, cy1, x, y);
    }
    fn close(&mut self) {
        self.builder.close();
    }
}

impl DatabaseExt for Database {
    #[inline(never)]
    fn outline(
        &self,
        id: ID,
        glyph_id: GlyphId,
        variations: &[FontVariation],
    ) -> Option<tiny_skia_path::Path> {
        self.with_face_data(id, |data, face_index| -> Option<tiny_skia_path::Path> {
            let font = skrifa::FontRef::from_index(data, face_index).ok()?;
            let outline = font.outline_glyphs().get(glyph_id.into())?;
            let mut builder = PathBuilder::default();
            let size = skrifa::prelude::Size::unscaled();
            /* WHY: 空のvariationは各軸の既定値を使うため、そのままlocationへ渡す。 */
            let location = font.axes().location(
                variations
                    .iter()
                    .map(|v| (Tag::from_be_bytes(v.tag), v.value)),
            );
            outline
                .draw(DrawSettings::unhinted(size, &location), &mut builder)
                .ok()?;
            builder.builder.finish()
        })?
    }

    fn glyph_capabilities(&self, id: ID) -> Option<GlyphCapabilities> {
        self.with_face_data(id, |data, face_index| {
            let font = skrifa::FontRef::from_index(data, face_index).ok()?;
            Some(GlyphCapabilities {
                has_opsz_axis: font.axes().get_by_tag(OPSZ).is_some(),
                has_embedded_glyphs: font.colr().is_ok()
                    || font.svg().is_ok()
                    || font.bitmap_strikes().format().is_some(),
            })
        })
        .flatten()
    }

    fn raster(&self, id: ID, glyph_id: GlyphId) -> Option<BitmapImage> {
        self.with_face_data(id, |data, face_index| -> Option<BitmapImage> {
            let font = skrifa::FontRef::from_index(data, face_index).ok()?;
            assets::raster_glyph(&font, glyph_id)
        })?
    }

    fn svg(&self, id: ID, glyph_id: GlyphId) -> Option<Node> {
        self.with_face_data(id, |data, face_index| -> Option<Node> {
            let font = skrifa::FontRef::from_index(data, face_index).ok()?;
            assets::svg_glyph(&font, glyph_id)
        })?
    }

    fn colr(&self, id: ID, glyph_id: GlyphId, variations: &[FontVariation]) -> Option<Tree> {
        self.with_face_data(id, |data, face_index| -> Option<Tree> {
            let font = skrifa::FontRef::from_index(data, face_index).ok()?;
            assets::colr_glyph(&font, glyph_id, variations)
        })?
    }
}
