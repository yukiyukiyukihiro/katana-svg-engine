/* Copyright 2024 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::GlyphPainter;
use super::builder::{Builder, XmlWriterExt};
use skrifa::MetadataProvider;
use skrifa::outline::DrawSettings;
use skrifa::prelude::Size;

impl GlyphPainter<'_> {
    pub(super) fn clip_with_path(&mut self, path: &str) {
        let clip_id = format!("cp{}", self.clip_path_index);
        self.clip_path_index += 1;

        self.svg.start_element("clipPath");
        self.svg.write_attribute("id", &clip_id);
        self.svg.start_element("path");
        self.svg
            .write_transform_attribute("transform", self.outline_transform);
        self.svg.write_attribute("d", &path);
        self.svg.end_element();
        self.svg.end_element();

        self.svg.start_element("g");
        self.svg
            .write_attribute_fmt("clip-path", format_args!("url(#{})", clip_id));
    }

    /// Outlines a glyph into `path_buf` at the current variation location
    /// (an empty path on failure), records the current transform as the
    /// outline transform and returns the outline's conservative bounding box
    /// in the glyph's local coordinate space.
    pub(super) fn outline_glyph(
        &mut self,
        glyph_id: skrifa::GlyphId,
    ) -> Option<tiny_skia_path::Rect> {
        self.path_buf.clear();

        let mut bounds = None;
        let outlined = if let Some(outliner) = self.font.outline_glyphs().get(glyph_id) {
            let mut builder = Builder::new(self.path_buf);
            let size = Size::unscaled();
            let ok = outliner
                .draw(DrawSettings::unhinted(size, self.location), &mut builder)
                .is_ok();
            if ok {
                builder.finish();
                bounds = builder.bounds();
            }
            ok
        } else {
            false
        };
        if !outlined {
            /* WHY: 失敗するまでに途中の輪郭が書き込まれる場合がある。 */
            self.path_buf.clear();
        }

        /* WHY: 輪郭は現在の変換を使って出力する。 */
        self.outline_transform = self.transform;

        bounds
    }
}
