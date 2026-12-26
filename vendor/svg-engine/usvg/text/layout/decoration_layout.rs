/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{DecorationSpan, ResolvedFont};
use crate::svg_engine::usvg::tree::BBox;
use crate::svg_engine::usvg::{Path, TextDecorationStyle, TextSpan, WritingMode};
use tiny_skia_path::Transform;

pub(super) struct SpanDecorations {
    pub(super) underline: Option<Path>,
    pub(super) overline: Option<Path>,
    pub(super) line_through: Option<Path>,
}

struct DecorationContext<'a> {
    span: &'a TextSpan,
    font: &'a ResolvedFont,
    mode: WritingMode,
    spans: &'a [DecorationSpan],
    ts: Transform,
}

pub(super) fn layout_span_decorations(
    span: &TextSpan,
    font: &ResolvedFont,
    mode: WritingMode,
    spans: &[DecorationSpan],
    ts: Transform,
    bbox: &mut BBox,
) -> SpanDecorations {
    let context = DecorationContext {
        span,
        font,
        mode,
        spans,
        ts,
    };
    let underline = layout_underline(&context, bbox);
    let overline = layout_overline(&context, bbox);
    let line_through = layout_line_through(&context, bbox);
    SpanDecorations {
        underline,
        overline,
        line_through,
    }
}

fn layout_underline(context: &DecorationContext<'_>, bbox: &mut BBox) -> Option<Path> {
    let decoration = context.span.decoration.underline.clone()?;
    let offset = match context.mode {
        WritingMode::LeftToRight => -context
            .font
            .underline_position(context.span.font_size.get()),
        WritingMode::TopToBottom => context.font.height(context.span.font_size.get()) / 2.0,
    };
    decoration_with_bounds(context, decoration, offset, bbox)
}

fn layout_overline(context: &DecorationContext<'_>, bbox: &mut BBox) -> Option<Path> {
    let decoration = context.span.decoration.overline.clone()?;
    let offset = match context.mode {
        WritingMode::LeftToRight => -context.font.ascent(context.span.font_size.get()),
        WritingMode::TopToBottom => -context.font.height(context.span.font_size.get()) / 2.0,
    };
    decoration_with_bounds(context, decoration, offset, bbox)
}

fn layout_line_through(context: &DecorationContext<'_>, bbox: &mut BBox) -> Option<Path> {
    let decoration = context.span.decoration.line_through.clone()?;
    let offset = match context.mode {
        WritingMode::LeftToRight => -context
            .font
            .line_through_position(context.span.font_size.get()),
        WritingMode::TopToBottom => 0.0,
    };
    decoration_with_bounds(context, decoration, offset, bbox)
}

fn decoration_with_bounds(
    context: &DecorationContext<'_>,
    decoration: TextDecorationStyle,
    offset: f32,
    bbox: &mut BBox,
) -> Option<Path> {
    let path = DecorationSpan::convert_decoration(
        offset,
        context.span,
        context.font,
        decoration,
        context.spans,
        context.ts,
    )?;
    *bbox = bbox.expand(path.data.bounds());
    Some(path)
}
