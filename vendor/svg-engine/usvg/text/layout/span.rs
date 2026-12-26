/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::PositionedGlyph;
use crate::svg_engine::usvg::{Fill, PaintOrder, Path, Stroke};
use strict_num::NonZeroPositiveF32;

/// A span contains a number of layouted glyphs that share the same fill, stroke, paint order and
/// visibility.
#[derive(Clone, Debug)]
pub struct Span {
    /// The fill of the span.
    pub fill: Option<Fill>,
    /// The stroke of the span.
    pub stroke: Option<Stroke>,
    /// The paint order of the span.
    pub paint_order: PaintOrder,
    /// The font size of the span.
    pub font_size: NonZeroPositiveF32,
    /// Authored font slant (needed for synthetic italic on a fallback face).
    pub font_style: crate::svg_engine::usvg::FontStyle,
    /// Font variation settings for variable fonts.
    pub variations: Vec<crate::svg_engine::usvg::FontVariation>,
    /// Font optical sizing mode.
    pub font_optical_sizing: crate::svg_engine::usvg::FontOpticalSizing,
    /// The visibility of the span.
    pub visible: bool,
    /// The glyphs that make up the span.
    pub positioned_glyphs: Vec<PositionedGlyph>,
    /// An underline text decoration of the span.
    /// Needs to be rendered before all glyphs.
    pub underline: Option<Path>,
    /// An overline text decoration of the span.
    /// Needs to be rendered before all glyphs.
    pub overline: Option<Path>,
    /// A line-through text decoration of the span.
    /// Needs to be rendered after all glyphs.
    pub line_through: Option<Path>,
}
