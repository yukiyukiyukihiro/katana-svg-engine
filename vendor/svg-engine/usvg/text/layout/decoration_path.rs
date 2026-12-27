/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ResolvedFont;
use super::cluster::GlyphCluster;
use super::text_index::span_contains;
use crate::svg_engine::usvg::{PaintOrder, Path, ShapeRendering, TextDecorationStyle, TextSpan};
use std::sync::Arc;
use tiny_skia_path::{NonZeroRect, Transform};

pub(super) fn collect_decoration_spans(
    span: &TextSpan,
    clusters: &[GlyphCluster],
) -> Vec<DecorationSpan> {
    let mut spans = Vec::new();

    let mut started = false;
    let mut width = 0.0;
    let mut transform = Transform::default();

    for cluster in clusters {
        if span_contains(span, cluster.byte_idx) {
            if started && cluster.has_relative_shift {
                finish_decoration_span(&mut spans, &mut started, width, transform);
            }

            if !started {
                width = cluster.advance;
                started = true;
                transform = cluster.transform;
            } else {
                width += cluster.advance;
            }
        } else {
            finish_decoration_span(&mut spans, &mut started, width, transform);
        }
    }

    finish_decoration_span(&mut spans, &mut started, width, transform);
    spans
}

fn finish_decoration_span(
    spans: &mut Vec<DecorationSpan>,
    started: &mut bool,
    width: f32,
    transform: Transform,
) {
    if *started {
        spans.push(DecorationSpan { width, transform });
        *started = false;
    }
}

impl DecorationSpan {
    pub(crate) fn convert_decoration(
        dy: f32,
        span: &TextSpan,
        font: &ResolvedFont,
        mut decoration: TextDecorationStyle,
        decoration_spans: &[DecorationSpan],
        transform: Transform,
    ) -> Option<Path> {
        debug_assert!(!decoration_spans.is_empty());

        let thickness = font.underline_thickness(span.font_size.get());

        let mut builder = tiny_skia_path::PathBuilder::new();
        for dec_span in decoration_spans {
            if let Some(path) = decoration_span_path(dec_span, thickness, dy) {
                builder.push_path(&path);
            }
        }

        let mut path_data = builder.finish()?;
        path_data = path_data.transform(transform)?;

        Path::new(
            String::new(),
            span.visible,
            decoration.fill.take(),
            decoration.stroke.take(),
            PaintOrder::default(),
            ShapeRendering::default(),
            Arc::new(path_data),
            Transform::default(),
        )
    }
}

fn decoration_span_path(
    span: &DecorationSpan,
    thickness: f32,
    dy: f32,
) -> Option<tiny_skia_path::Path> {
    let rect = match NonZeroRect::from_xywh(0.0, -thickness / 2.0, span.width, thickness) {
        Some(v) => v,
        None => {
            log::warn!("a decoration span has a malformed bbox");
            return None;
        }
    };
    let ts = span.transform.pre_translate(0.0, dy);
    tiny_skia_path::PathBuilder::from_rect(rect.to_rect()).transform(ts)
}

/// A text decoration span.
///
/// Basically a horizontal line, that will be used for underline, overline and line-through.
/// It doesn't have a height, since it depends on the Font metrics.
#[derive(Clone, Copy)]
pub(crate) struct DecorationSpan {
    pub(crate) width: f32,
    pub(crate) transform: Transform,
}
