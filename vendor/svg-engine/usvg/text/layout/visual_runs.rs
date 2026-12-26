/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::glyph_records::{GlyphRecord, append_glyph_records};
use super::{Glyph, ResolvedFont};
use std::sync::Arc;
use svg_harfrust::ShapeOptions;

pub(super) fn shape_visual_runs(
    text: &str,
    font: &Arc<ResolvedFont>,
    shaper: &svg_harfrust::Shaper<'_>,
    features: &[svg_harfrust::Feature],
    font_size: f32,
    bidi_info: &unicode_bidi::BidiInfo<'_>,
    paragraph: &unicode_bidi::ParagraphInfo,
) -> Vec<Glyph> {
    let (levels, runs) = bidi_info.visual_runs(paragraph, paragraph.range.clone());
    let context = ShapingContext {
        text,
        font,
        shaper,
        features,
        font_size,
    };
    let mut glyphs = Vec::new();
    for run in &runs {
        append_shaped_run(&context, run, &levels, &mut glyphs);
    }
    glyphs
}

struct ShapingContext<'a> {
    text: &'a str,
    font: &'a Arc<ResolvedFont>,
    shaper: &'a svg_harfrust::Shaper<'a>,
    features: &'a [svg_harfrust::Feature],
    font_size: f32,
}

fn append_shaped_run(
    context: &ShapingContext<'_>,
    run: &std::ops::Range<usize>,
    levels: &[unicode_bidi::Level],
    glyphs: &mut Vec<Glyph>,
) {
    /* WHY: visual_runs は非空の段落を非空の区間に分割する。 */
    let sub_text = &context.text[run.clone()];
    let ltr = levels[run.start].is_ltr();
    let direction = if ltr {
        svg_harfrust::Direction::LeftToRight
    } else {
        svg_harfrust::Direction::RightToLeft
    };
    let mut buffer = svg_harfrust::UnicodeBuffer::new();
    buffer.push_str(sub_text);
    buffer.set_direction(direction);
    /* WHY: 言語の明示指定には未対応。 */
    buffer.guess_segment_properties();
    let output = context.shaper.shape(
        buffer,
        ShapeOptions::new()
            .point_size(Some(context.font_size))
            .features(context.features),
    );
    append_shaped_glyphs(&output, sub_text, run.start, ltr, context.font, glyphs);
}

fn append_shaped_glyphs(
    output: &svg_harfrust::GlyphBuffer,
    sub_text: &str,
    run_start: usize,
    ltr: bool,
    font: &Arc<ResolvedFont>,
    glyphs: &mut Vec<Glyph>,
) {
    let positions = output.glyph_positions();
    let infos = output.glyph_infos();
    append_glyph_records(
        output.len(),
        sub_text,
        run_start,
        ltr,
        font,
        glyphs,
        |index| {
            let info = infos.get(index)?;
            let position = positions.get(index)?;
            Some(GlyphRecord {
                id: info.glyph_id,
                cluster: info.cluster as usize,
                dx: position.x_offset,
                dy: position.y_offset,
                width: position.x_advance,
            })
        },
    );
}
