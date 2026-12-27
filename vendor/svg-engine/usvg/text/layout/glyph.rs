/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ResolvedFont;
use super::text_index::ByteIndex;
use crate::svg_engine::usvg::GlyphId;
use std::sync::Arc;

/// A glyph.
///
/// Basically, a glyph ID and it's metrics.
#[derive(Clone)]
pub(crate) struct Glyph {
    /// The glyph ID in the font.
    pub(crate) id: GlyphId,

    /// Position in bytes in the original string.
    ///
    /// We use it to match a glyph with a character in the text chunk and therefore with the style.
    pub(crate) byte_idx: ByteIndex,

    /* WHY: クラスタ長はバイト単位で管理する。 */
    pub(crate) cluster_len: usize,

    /// The text from the original string that corresponds to that glyph.
    pub(crate) text: String,

    /// The glyph offset in font units.
    pub(crate) dx: i32,

    /// The glyph offset in font units.
    pub(crate) dy: i32,

    /// The glyph width / X-advance in font units.
    pub(crate) width: i32,

    /// Reference to the source font.
    ///
    /// Each glyph can have it's own source font.
    pub(crate) font: Arc<ResolvedFont>,
}

impl Glyph {
    pub(super) fn is_missing(&self) -> bool {
        self.id.0 == 0
    }
}
