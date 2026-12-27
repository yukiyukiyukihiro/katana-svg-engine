/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::text_index::ByteIndex;
use super::{Glyph, ResolvedFont};
use crate::svg_engine::usvg::GlyphId;
use std::sync::Arc;

pub(super) struct GlyphRecord {
    pub(super) id: u32,
    pub(super) cluster: usize,
    pub(super) dx: i32,
    pub(super) dy: i32,
    pub(super) width: i32,
}

pub(super) fn append_glyph_records(
    count: usize,
    sub_text: &str,
    run_start: usize,
    ltr: bool,
    font: &Arc<ResolvedFont>,
    glyphs: &mut Vec<Glyph>,
    get: impl Fn(usize) -> Option<GlyphRecord>,
) {
    for i in 0..count {
        let Some(record) = get(i) else { return };
        let start = record.cluster;
        let end = if ltr {
            i.checked_add(1)
        } else {
            i.checked_sub(1)
        }
        .and_then(&get)
        .map_or(sub_text.len(), |record| record.cluster);
        glyphs.push(Glyph {
            byte_idx: ByteIndex::new(run_start + start),
            cluster_len: end.checked_sub(start).unwrap_or(0),
            text: sub_text[start..end].to_string(),
            id: GlyphId(record.id),
            dx: record.dx,
            dy: record.dy,
            width: record.width,
            font: font.clone(),
        });
    }
}
