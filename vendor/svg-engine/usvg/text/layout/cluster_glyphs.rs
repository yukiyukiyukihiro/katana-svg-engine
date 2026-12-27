/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::cluster::GlyphCluster;
use super::{Glyph, PositionedGlyph};
use tiny_skia_path::Transform;

pub(super) fn form_glyph_clusters(glyphs: &[Glyph], text: &str, font_size: f32) -> GlyphCluster {
    debug_assert!(!glyphs.is_empty());

    let mut positioned_glyphs = vec![];
    let (width, advance) = position_cluster_glyphs(glyphs, font_size, &mut positioned_glyphs);
    make_glyph_cluster(
        &glyphs[0],
        text,
        font_size,
        width,
        advance,
        positioned_glyphs,
    )
}

fn position_cluster_glyphs(
    glyphs: &[Glyph],
    font_size: f32,
    positioned_glyphs: &mut Vec<PositionedGlyph>,
) -> (f32, f32) {
    let mut x = 0.0;
    let mut width = 0.0;
    let mut advance = 0.0;
    for glyph in glyphs {
        let sx = glyph.font.scale(font_size);

        positioned_glyphs.push(position_glyph(glyph, x, font_size));

        x += glyph.width as f32;

        let glyph_width = glyph.width as f32 * sx;
        advance += glyph_width;
        if glyph_width > width {
            width = glyph_width;
        }
    }

    (width, advance)
}

fn make_glyph_cluster(
    glyph: &Glyph,
    text: &str,
    font_size: f32,
    width: f32,
    advance: f32,
    positioned_glyphs: Vec<PositionedGlyph>,
) -> GlyphCluster {
    let byte_idx = glyph.byte_idx;
    let font = glyph.font.clone();
    GlyphCluster {
        byte_idx,
        codepoint: byte_idx.char_from(text),
        width,
        advance,
        text_length_spacing: 0.0,
        ascent: font.ascent(font_size),
        descent: font.descent(font_size),
        has_relative_shift: false,
        transform: Transform::default(),
        path_transform: Transform::default(),
        glyphs: positioned_glyphs,
        visible: true,
    }
}

fn position_glyph(glyph: &Glyph, x: f32, font_size: f32) -> PositionedGlyph {
    /* WHY: 後続glyphの位置はcluster内の現在位置からの相対値となる。 */
    let ts = Transform::from_translate(x + glyph.dx as f32, -glyph.dy as f32);
    PositionedGlyph {
        glyph_ts: ts,
        cluster_ts: Transform::default(),
        span_ts: Transform::default(),
        units_per_em: glyph.font.units_per_em.get(),
        font_size,
        font: glyph.font.id,
        text: glyph.text.clone(),
        id: glyph.id,
    }
}
