/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod baseline;
mod chunk_layout;
mod chunk_shaping;
mod cluster;
mod cluster_glyphs;
mod cluster_offsets;
mod cluster_spacing;
mod curve_cursor;
mod decoration_layout;
mod decoration_path;
mod font_database;
mod font_fallback;
mod font_metrics;
mod glyph;
mod glyph_records;
mod length_adjustment;
mod linear_placement;
mod path_normals;
mod path_placement;
mod positioned_glyph;
mod resolved_font;
mod shaping_options;
mod span;
mod span_layout;
mod text_index;
mod visual_runs;

#[cfg(target_os = "macos")]
#[path = "layout_cached_shaping.rs"]
mod cached_shaping;
#[path = "layout_font_dispatch.rs"]
mod font_dispatch;

const ZERO_TOLERANCE_ULPS: i32 = 4;
const QUARTER_TURN_DEGREES: f32 = 90.0;

pub(super) use chunk_layout::TextLayoutState;
pub(crate) use decoration_path::DecorationSpan;
pub(crate) use font_database::DatabaseExt;
pub(crate) use glyph::Glyph;
pub use positioned_glyph::PositionedGlyph;
pub(crate) use resolved_font::ResolvedFont;
pub use span::Span;

use crate::svg_engine::usvg::FontOpticalSizing;
#[cfg(target_os = "macos")]
use glyph_records::{GlyphRecord, append_glyph_records};
use shaping_options::{shaping_features, shaping_variations};
use visual_runs::shape_visual_runs;
