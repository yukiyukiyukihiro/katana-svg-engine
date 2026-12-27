/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::glyph_records::{GlyphRecord, append_glyph_records};
use super::{Glyph, ResolvedFont};
use harfrust::{Buffer, Direction, Feature, ShapeOptions, ShaperFont};
use std::sync::Arc;

pub(super) fn shape_visual_runs(
    shaper: &ShaperFont<'_, '_>,
    text: &str,
    font: &Arc<ResolvedFont>,
    size: f32,
    features: &[Feature],
) -> Option<Vec<Glyph>> {
    let bidi = unicode_bidi::BidiInfo::new(text, Some(unicode_bidi::Level::ltr()));
    let paragraph = &bidi.paragraphs[0];
    let (levels, runs) = bidi.visual_runs(paragraph, paragraph.range.clone());
    let mut glyphs = Vec::new();
    for run in runs {
        let sub_text = &text[run.clone()];
        let ltr = levels[run.start].is_ltr();
        let buffer = shape_run(shaper, sub_text, ltr, size, features)?;
        append_run(&buffer, sub_text, run.start, ltr, font, &mut glyphs);
    }
    Some(glyphs)
}

fn shape_run(
    shaper: &ShaperFont<'_, '_>,
    sub_text: &str,
    ltr: bool,
    size: f32,
    features: &[Feature],
) -> Option<Buffer> {
    let direction = if ltr {
        Direction::LeftToRight
    } else {
        Direction::RightToLeft
    };
    let mut buffer = Buffer::new();
    buffer.push_str(sub_text);
    buffer.set_direction(direction);
    buffer.guess_segment_properties();
    harfrust::shape(
        shaper,
        &mut buffer,
        ShapeOptions::new()
            .point_size(Some(size))
            .features(features),
    )
    .ok()?;
    Some(buffer)
}

fn append_run(
    buffer: &Buffer,
    sub_text: &str,
    start: usize,
    ltr: bool,
    font: &Arc<ResolvedFont>,
    glyphs: &mut Vec<Glyph>,
) {
    let infos = buffer.glyph_infos();
    let positions = buffer.glyph_positions();
    append_glyph_records(buffer.len(), sub_text, start, ltr, font, glyphs, |index| {
        let info = infos.get(index)?;
        let position = positions.get(index)?;
        Some(GlyphRecord {
            id: info.glyph_id,
            cluster: info.cluster as usize,
            dx: position.x_offset,
            dy: position.y_offset,
            width: position.x_advance,
        })
    });
}
