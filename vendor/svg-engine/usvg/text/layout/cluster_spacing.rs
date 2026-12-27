/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::cluster::{GlyphCluster, GlyphClusters};
use super::cluster_glyphs::form_glyph_clusters;
use super::text_index::chunk_span_at;
use super::{Glyph, QUARTER_TURN_DEGREES, ZERO_TOLERANCE_ULPS};
use crate::svg_engine::usvg::tree::IsValidLength;
use crate::svg_engine::usvg::{ApproxZeroUlps, TextChunk, TextSpan, WritingMode};
use tiny_skia_path::Transform;
use unicode_script::UnicodeScript;

pub(super) fn glyphs_to_clusters(
    chunk: &TextChunk,
    glyphs: &[Glyph],
    writing_mode: WritingMode,
) -> Vec<GlyphCluster> {
    let has_letter_spacing = chunk
        .spans
        .iter()
        .any(|span| !span.letter_spacing.approx_zero_ulps(ZERO_TOLERANCE_ULPS));
    let has_word_spacing = chunk
        .spans
        .iter()
        .any(|span| !span.word_spacing.approx_zero_ulps(ZERO_TOLERANCE_ULPS));
    /* WHY: 字形クラスタの生成と間隔調整で同じspanを使う。末尾は生成可能なクラスタで判定する。 */
    let mut selected = GlyphClusters::new(glyphs)
        .filter_map(|(range, offset)| chunk_span_at(chunk, offset).map(|span| (range, span)))
        .peekable();
    let mut clusters = Vec::new();
    while let Some((range, span)) = selected.next() {
        let mut cluster = form_glyph_clusters(&glyphs[range], &chunk.text, span.font_size.get());
        if writing_mode == WritingMode::TopToBottom {
            apply_vertical_orientation(&mut cluster);
        }
        if has_letter_spacing && script_supports_letter_spacing(cluster.codepoint.script()) {
            apply_cluster_letter_spacing(&mut cluster, span, selected.peek().is_some());
        }
        if has_word_spacing && is_word_separator_characters(cluster.codepoint) {
            /* WHY: 単語間隔は字間の負送り補正後に適用し、負の送り幅も許容する。 */
            cluster.advance += span.word_spacing;
        }
        clusters.push(cluster);
    }

    clusters
}

/// Rotates clusters according to
/// [Unicode Vertical_Orientation Property](https://www.unicode.org/reports/tr50/tr50-19.html).
fn apply_vertical_orientation(cluster: &mut GlyphCluster) {
    let orientation = unicode_vo::char_orientation(cluster.codepoint);
    if orientation == unicode_vo::Orientation::Upright {
        orient_upright_cluster(cluster);
    } else {
        /* WHY: 回転する字形をベースライン間の中央へ移す。 */
        cluster.transform = cluster
            .transform
            .pre_translate(0.0, (cluster.ascent + cluster.descent) / 2.0);
    }
}

fn orient_upright_cluster(cluster: &mut GlyphCluster) {
    let mut ts = Transform::default();
    ts = ts.pre_translate(0.0, (cluster.ascent + cluster.descent) / 2.0);
    ts = ts.pre_rotate_at(
        -QUARTER_TURN_DEGREES,
        cluster.width / 2.0,
        -(cluster.ascent + cluster.descent) / 2.0,
    );
    cluster.path_transform = ts;
    cluster.ascent = cluster.width / 2.0;
    cluster.descent = -cluster.width / 2.0;
}

fn apply_cluster_letter_spacing(cluster: &mut GlyphCluster, span: &TextSpan, has_next: bool) {
    /* WHY: 末尾の間隔は境界矩形と配置に影響させない。 */
    if has_next {
        cluster.advance += span.letter_spacing;
    }
    /* WHY: 無効な負の送り幅はChromeと同じように消去する。 */
    if !cluster.advance.is_valid_length() {
        cluster.width = 0.0;
        cluster.advance = 0.0;
        cluster.glyphs = vec![];
    }
}

/// Checks that selected script supports letter spacing.
///
/// [In the CSS spec](https://www.w3.org/TR/css-text-3/#cursive-tracking).
///
/// The list itself is from: https://github.com/harfbuzz/harfbuzz/issues/64
fn script_supports_letter_spacing(script: unicode_script::Script) -> bool {
    use unicode_script::Script;

    !matches!(
        script,
        Script::Arabic
            | Script::Syriac
            | Script::Nko
            | Script::Manichaean
            | Script::Psalter_Pahlavi
            | Script::Mandaic
            | Script::Mongolian
            | Script::Phags_Pa
            | Script::Devanagari
            | Script::Bengali
            | Script::Gurmukhi
            | Script::Modi
            | Script::Sharada
            | Script::Syloti_Nagri
            | Script::Tirhuta
            | Script::Ogham
    )
}

fn is_word_separator_characters(c: char) -> bool {
    matches!(
        c as u32,
        0x0020 | 0x00A0 | 0x1361 | 0x010100 | 0x010101 | 0x01039F | 0x01091F
    )
}
