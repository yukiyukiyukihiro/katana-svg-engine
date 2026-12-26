/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::text_index::ByteIndex;
use super::{Glyph, PositionedGlyph};
use tiny_skia_path::Transform;

#[derive(Clone, Debug)]
pub(super) struct GlyphCluster {
    pub(super) byte_idx: ByteIndex,
    pub(super) codepoint: char,
    pub(super) width: f32,
    pub(super) advance: f32,
    pub(super) text_length_spacing: f32,
    pub(super) ascent: f32,
    pub(super) descent: f32,
    pub(super) has_relative_shift: bool,
    pub(super) glyphs: Vec<PositionedGlyph>,
    pub(super) transform: Transform,
    pub(super) path_transform: Transform,
    pub(super) visible: bool,
}

impl GlyphCluster {
    pub(crate) fn height(&self) -> f32 {
        self.ascent - self.descent
    }

    pub(crate) fn transform(&self) -> Transform {
        self.path_transform.post_concat(self.transform)
    }
}

/// An iterator over glyph clusters.
///
/// Input:  0 2 2 2 3 4 4 5 5
/// Result: 0 1     4 5   7
pub(crate) struct GlyphClusters<'a> {
    data: &'a [Glyph],
    idx: usize,
}

impl<'a> GlyphClusters<'a> {
    pub(crate) fn new(data: &'a [Glyph]) -> Self {
        GlyphClusters { data, idx: 0 }
    }
}

impl Iterator for GlyphClusters<'_> {
    type Item = (std::ops::Range<usize>, ByteIndex);

    fn next(&mut self) -> Option<Self::Item> {
        if self.idx == self.data.len() {
            return None;
        }

        let start = self.idx;
        let cluster = self.data[self.idx].byte_idx;
        for g in &self.data[self.idx..] {
            if g.byte_idx != cluster {
                break;
            }

            self.idx += 1;
        }

        Some((start..self.idx, cluster))
    }
}
