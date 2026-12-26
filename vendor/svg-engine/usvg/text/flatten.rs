/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::mem;

use crate::svg_engine::usvg::GlyphId;
use fontdb::ID;
use skrifa::raw::types::BoundingBox;
use tiny_skia_path::{NonZeroRect, Transform};

use crate::svg_engine::usvg::text::GlyphOutlineFallbackFn;
use crate::svg_engine::usvg::*;

mod assets;
#[cfg(test)]
use assets::{colr_svg_writer, finish_colr_glyph, png_glyph_image, svg_document_glyph};
mod database;
mod span;

fn resolve_rendering_mode(text: &Text) -> ShapeRendering {
    match text.rendering_mode {
        TextRendering::OptimizeSpeed => ShapeRendering::CrispEdges,
        TextRendering::OptimizeLegibility => ShapeRendering::GeometricPrecision,
        TextRendering::GeometricPrecision => ShapeRendering::GeometricPrecision,
    }
}

/// Returns the effective variation settings for a glyph: the span's explicit
/// variations plus an automatically computed `opsz` value when
/// `font-optical-sizing: auto` is in effect and the font has an `opsz` axis
/// that wasn't set explicitly. This matches browser behavior
/// (CSS font-optical-sizing: auto).
fn effective_variations(
    has_opsz_axis: bool,
    span: &layout::Span,
    glyph: &layout::PositionedGlyph,
) -> Vec<FontVariation> {
    let mut variations = span.variations.clone();
    if span.font_optical_sizing == crate::svg_engine::usvg::FontOpticalSizing::Auto
        && !variations.iter().any(|v| &v.tag == b"opsz")
        && has_opsz_axis
    {
        variations.push(FontVariation::new(*b"opsz", glyph.font_size()));
    }
    variations
}

fn push_outline_paths(
    span: &layout::Span,
    builder: &mut tiny_skia_path::PathBuilder,
    new_children: &mut Vec<Node>,
    rendering_mode: ShapeRendering,
    abs_transform: Transform,
) {
    let builder = mem::replace(builder, tiny_skia_path::PathBuilder::new());
    if let Some(path) = builder.finish().and_then(|p| {
        Path::new(
            String::new(),
            span.visible,
            span.fill.clone(),
            span.stroke.clone(),
            span.paint_order,
            rendering_mode,
            std::sync::Arc::new(p),
            abs_transform,
        )
    }) {
        new_children.push(Node::Path(Box::new(path)));
    }
}

pub(super) fn flatten(
    text: &mut Text,
    cache: &mut Cache,
    glyph_outline_fallback: Option<&GlyphOutlineFallbackFn<'_>>,
) -> Option<(Group, NonZeroRect)> {
    let mut new_children = vec![];
    let abs_transform = text.abs_transform;
    let rendering_mode = resolve_rendering_mode(text);
    for span in &text.layouted {
        span::flatten_span(
            span,
            cache,
            rendering_mode,
            abs_transform,
            glyph_outline_fallback,
            &mut new_children,
        );
    }

    let mut group = Group {
        id: text.id.clone(),
        ..Group::empty()
    };
    for child in new_children {
        group.children.push(child);
    }
    group.calculate_bounding_boxes();
    let stroke_bbox = group.stroke_bounding_box().to_non_zero_rect()?;
    Some((group, stroke_bbox))
}

#[derive(Clone, Copy)]
pub(crate) struct GlyphCapabilities {
    pub(crate) has_opsz_axis: bool,
    pub(crate) has_embedded_glyphs: bool,
}

impl GlyphCapabilities {
    pub(crate) const UNKNOWN: Self = Self {
        has_opsz_axis: false,
        has_embedded_glyphs: true,
    };
}

pub(crate) trait DatabaseExt {
    fn outline(
        &self,
        id: ID,
        glyph_id: GlyphId,
        variations: &[FontVariation],
    ) -> Option<tiny_skia_path::Path>;
    fn glyph_capabilities(&self, id: ID) -> Option<GlyphCapabilities>;
    fn raster(&self, id: ID, glyph_id: GlyphId) -> Option<BitmapImage>;
    fn svg(&self, id: ID, glyph_id: GlyphId) -> Option<Node>;
    fn colr(&self, id: ID, glyph_id: GlyphId, variations: &[FontVariation]) -> Option<Tree>;
}

#[derive(Clone)]
pub(crate) struct BitmapImage {
    image: Image,
    x: i16,
    y: i16,
    pixels_per_em: u16,
    glyph_bbox: Option<BoundingBox<i16>>,
    is_sbix: bool,
}

fn bitmap_transform(image: &BitmapImage, glyph: &layout::PositionedGlyph) -> Transform {
    if image.is_sbix {
        glyph.sbix_transform(
            image.x as f32,
            image.y as f32,
            image.glyph_bbox.map(|bbox| bbox.x_min).unwrap_or(0) as f32,
            image.glyph_bbox.map(|bbox| bbox.y_min).unwrap_or(0) as f32,
            image.pixels_per_em as f32,
            image.image.size.height(),
        )
    } else {
        glyph.cbdt_transform(image.x as f32, image.y as f32, image.pixels_per_em as f32)
    }
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../src/svg_engine_text_flatten_png_glyph_model_tests.rs"
);
