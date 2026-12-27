/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::baseline::resolve_baseline;
use super::cluster::GlyphCluster;
use super::decoration_layout::{SpanDecorations, layout_span_decorations};
use super::decoration_path::collect_decoration_spans;
use super::font_database::FontsCache;
use super::text_index::span_contains;
use super::{PositionedGlyph, Span};
use crate::svg_engine::usvg::tree::BBox;
use crate::svg_engine::usvg::{Fill, FillRule, Text, TextChunk, TextFlow, TextSpan};
use tiny_skia_path::{NonZeroRect, Transform};

pub(super) struct SpanLayoutContext<'a> {
    pub(super) text_node: &'a Text,
    pub(super) chunk: &'a TextChunk,
    pub(super) fonts_cache: &'a FontsCache,
    pub(super) clusters: &'a [GlyphCluster],
    pub(super) text_ts: Transform,
    pub(super) x: f32,
    pub(super) y: f32,
}

pub(super) fn layout_chunk_spans(
    context: &SpanLayoutContext<'_>,
    bbox: &mut BBox,
    spans: &mut Vec<Span>,
) {
    for span in &context.chunk.spans {
        layout_one_span(context, span, bbox, spans);
    }
}

fn layout_one_span(
    context: &SpanLayoutContext<'_>,
    span: &TextSpan,
    bbox: &mut BBox,
    spans: &mut Vec<Span>,
) {
    let Some(font) = context.fonts_cache.get(&span.font) else {
        return;
    };
    let decoration_spans = collect_decoration_spans(span, context.clusters);
    let mut span_ts = context.text_ts;
    span_ts = span_ts.pre_translate(context.x, context.y);
    if let TextFlow::Linear = context.chunk.text_flow {
        let shift = resolve_baseline(span, font, context.text_node.writing_mode);
        span_ts = span_ts.pre_translate(0.0, shift);
    }
    let decorations = layout_span_decorations(
        span,
        font,
        context.text_node.writing_mode,
        &decoration_spans,
        span_ts,
        bbox,
    );
    let mut fill = span.fill.clone();
    if let Some(ref mut fill) = fill {
        fill.rule = FillRule::NonZero;
    }
    if let Some((fragments, span_bbox)) = convert_span(span, context.clusters, span_ts) {
        *bbox = bbox.expand(span_bbox);
        let positioned_glyphs = position_span_glyphs(fragments, span_ts);
        spans.push(make_layout_span(span, fill, positioned_glyphs, decorations));
    }
}

fn position_span_glyphs(fragments: Vec<GlyphCluster>, span_ts: Transform) -> Vec<PositionedGlyph> {
    fragments
        .into_iter()
        .flat_map(|mut gc| {
            let cluster_ts = gc.transform();
            gc.glyphs.iter_mut().for_each(|pg| {
                pg.cluster_ts = cluster_ts;
                pg.span_ts = span_ts;
            });
            gc.glyphs
        })
        .collect()
}

fn make_layout_span(
    span: &TextSpan,
    fill: Option<Fill>,
    positioned_glyphs: Vec<PositionedGlyph>,
    decorations: SpanDecorations,
) -> Span {
    Span {
        fill,
        stroke: span.stroke.clone(),
        paint_order: span.paint_order,
        font_size: span.font_size,
        font_style: span.font.style,
        variations: span.font.variations.clone(),
        font_optical_sizing: span.font_optical_sizing,
        visible: span.visible,
        positioned_glyphs,
        underline: decorations.underline,
        overline: decorations.overline,
        line_through: decorations.line_through,
    }
}

fn convert_span(
    span: &TextSpan,
    clusters: &[GlyphCluster],
    text_ts: Transform,
) -> Option<(Vec<GlyphCluster>, NonZeroRect)> {
    let mut span_clusters = vec![];
    let mut bboxes_builder = tiny_skia_path::PathBuilder::new();

    for cluster in clusters {
        if !cluster.visible {
            continue;
        }

        if span_contains(span, cluster.byte_idx) {
            span_clusters.push(cluster.clone());
        }

        push_cluster_bbox(cluster, &mut bboxes_builder);
    }

    let bboxes = bboxes_builder.finish()?.transform(text_ts)?;
    /* WHY: 矩形の直線だけを追加するため、変換済みの点の境界がそのままタイト境界になる。 */
    let bbox = bboxes.bounds().to_non_zero_rect()?;

    Some((span_clusters, bbox))
}

fn push_cluster_bbox(cluster: &GlyphCluster, builder: &mut tiny_skia_path::PathBuilder) {
    let mut advance = cluster.advance;
    if advance <= 0.0 {
        advance = 1.0;
    }
    /* WHY: 文字の境界は個々の輪郭の形状ではなく、フォントのメトリクスで決まる。 */
    if let Some(r) = NonZeroRect::from_xywh(0.0, -cluster.ascent, advance, cluster.height()) {
        if let Some(r) = r.transform(cluster.transform()) {
            builder.push_rect(r.to_rect());
        }
    }
}
