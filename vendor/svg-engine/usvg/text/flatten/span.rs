/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{bitmap_transform, effective_variations, push_outline_paths};
use crate::svg_engine::usvg::text::GlyphOutlineFallbackFn;
use crate::svg_engine::usvg::*;

pub(super) fn flatten_span(
    span: &layout::Span,
    cache: &mut Cache,
    rendering_mode: ShapeRendering,
    abs_transform: Transform,
    glyph_outline_fallback: Option<&GlyphOutlineFallbackFn<'_>>,
    children: &mut Vec<Node>,
) {
    push_decoration(span.overline.as_ref(), rendering_mode, children);
    push_decoration(span.underline.as_ref(), rendering_mode, children);
    let mut flattener = SpanFlattener {
        span,
        builder: tiny_skia_path::PathBuilder::new(),
        children,
        rendering_mode,
        abs_transform,
    };
    for glyph in &span.positioned_glyphs {
        flattener.append_glyph(glyph, cache, glyph_outline_fallback);
    }
    flattener.flush_outline();
    push_decoration(
        span.line_through.as_ref(),
        rendering_mode,
        flattener.children,
    );
}

fn push_decoration(path: Option<&Path>, rendering_mode: ShapeRendering, children: &mut Vec<Node>) {
    if let Some(path) = path {
        let mut path = path.clone();
        path.rendering_mode = rendering_mode;
        children.push(Node::Path(Box::new(path)));
    }
}

struct SpanFlattener<'a> {
    span: &'a layout::Span,
    builder: tiny_skia_path::PathBuilder,
    children: &'a mut Vec<Node>,
    rendering_mode: ShapeRendering,
    abs_transform: Transform,
}

impl SpanFlattener<'_> {
    fn append_glyph(
        &mut self,
        glyph: &layout::PositionedGlyph,
        cache: &mut Cache,
        glyph_outline_fallback: Option<&GlyphOutlineFallbackFn<'_>>,
    ) {
        let capabilities = cache.glyph_capabilities(glyph.font);
        let variations = effective_variations(capabilities.has_opsz_axis, self.span, glyph);
        if capabilities.has_embedded_glyphs
            && let Some(tree) = cache.fontdb_colr(glyph.font, glyph.id, &variations)
        {
            self.append_group(glyph.colr_transform(), Node::Group(Box::new(tree.root)));
        } else if capabilities.has_embedded_glyphs
            && let Some(node) = cache.fontdb_svg(glyph.font, glyph.id)
        {
            self.flush_outline();
            self.append_group(glyph.svg_transform(), node);
        } else if capabilities.has_embedded_glyphs
            && let Some(image) = cache.fontdb_raster(glyph.font, glyph.id)
        {
            self.flush_outline();
            let transform = bitmap_transform(&image, glyph);
            self.append_group(transform, Node::Image(Box::new(image.image)));
        } else {
            self.append_outline(glyph, &variations, cache, glyph_outline_fallback);
        }
    }

    fn append_outline(
        &mut self,
        glyph: &layout::PositionedGlyph,
        variations: &[FontVariation],
        cache: &mut Cache,
        glyph_outline_fallback: Option<&GlyphOutlineFallbackFn<'_>>,
    ) {
        let outline =
            cache.fontdb_outline(glyph.font, glyph.id, variations, glyph_outline_fallback);
        if let Some(outline) = outline.and_then(|path| path.transform(glyph.outline_transform())) {
            self.builder.push_path(&outline);
        }
    }

    fn flush_outline(&mut self) {
        /* WHY: 連続するoutlineをまとめ、glyphごとのPath生成を避ける。 */
        push_outline_paths(
            self.span,
            &mut self.builder,
            self.children,
            self.rendering_mode,
            self.abs_transform,
        );
    }

    fn append_group(&mut self, transform: Transform, child: Node) {
        let mut group = Group {
            transform,
            ..Group::empty()
        };
        group.children.push(child);
        group.calculate_bounding_boxes();
        self.children.push(Node::Group(Box::new(group)));
    }
}
