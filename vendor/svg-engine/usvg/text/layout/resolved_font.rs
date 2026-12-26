/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::{AlignmentBaseline, DominantBaseline};
use fontdb::ID;
use std::num::NonZeroU16;

const MIDPOINT_RATIO: f32 = 0.5;
const HANGING_BASELINE_RATIO: f32 = 0.8;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolvedFont {
    pub(crate) id: ID,

    pub(super) units_per_em: NonZeroU16,
    pub(super) has_optical_sizing_axis: bool,

    /* WHY: 以下のメトリクスはフォント単位で保持する。 */
    pub(super) ascent: i16,
    pub(super) descent: i16,
    pub(super) x_height: NonZeroU16,

    pub(super) underline_position: i16,
    pub(super) underline_thickness: NonZeroU16,

    /* WHY: TrueType の規定に従い、打ち消し線と下線の太さを共有する。 https://docs.microsoft.com/en-us/typography/opentype/spec/os2#ystrikeoutsize */
    pub(super) line_through_position: i16,

    pub(super) subscript_offset: i16,
    pub(super) superscript_offset: i16,
}

impl ResolvedFont {
    #[inline]
    pub(crate) fn scale(&self, font_size: f32) -> f32 {
        font_size / self.units_per_em.get() as f32
    }

    #[inline]
    pub(crate) fn ascent(&self, font_size: f32) -> f32 {
        self.ascent as f32 * self.scale(font_size)
    }

    #[inline]
    pub(crate) fn descent(&self, font_size: f32) -> f32 {
        self.descent as f32 * self.scale(font_size)
    }

    #[inline]
    pub(crate) fn height(&self, font_size: f32) -> f32 {
        self.ascent(font_size) - self.descent(font_size)
    }

    #[inline]
    pub(crate) fn x_height(&self, font_size: f32) -> f32 {
        self.x_height.get() as f32 * self.scale(font_size)
    }

    #[inline]
    pub(crate) fn underline_position(&self, font_size: f32) -> f32 {
        self.underline_position as f32 * self.scale(font_size)
    }

    #[inline]
    pub(super) fn underline_thickness(&self, font_size: f32) -> f32 {
        self.underline_thickness.get() as f32 * self.scale(font_size)
    }

    #[inline]
    pub(crate) fn line_through_position(&self, font_size: f32) -> f32 {
        self.line_through_position as f32 * self.scale(font_size)
    }

    #[inline]
    pub(super) fn subscript_offset(&self, font_size: f32) -> f32 {
        self.subscript_offset as f32 * self.scale(font_size)
    }

    #[inline]
    pub(super) fn superscript_offset(&self, font_size: f32) -> f32 {
        self.superscript_offset as f32 * self.scale(font_size)
    }

    pub(super) fn dominant_baseline_shift(
        &self,
        baseline: DominantBaseline,
        font_size: f32,
    ) -> f32 {
        let alignment = match baseline {
            DominantBaseline::Auto | DominantBaseline::NoChange => AlignmentBaseline::Auto,
            DominantBaseline::UseScript => AlignmentBaseline::Auto, /* WHY: 未対応のため自動選択に従う。 */
            DominantBaseline::ResetSize => AlignmentBaseline::Auto, /* WHY: 未対応のため自動選択に従う。 */
            DominantBaseline::Ideographic => AlignmentBaseline::Ideographic,
            DominantBaseline::Alphabetic => AlignmentBaseline::Alphabetic,
            DominantBaseline::Hanging => AlignmentBaseline::Hanging,
            DominantBaseline::Mathematical => AlignmentBaseline::Mathematical,
            DominantBaseline::Central => AlignmentBaseline::Central,
            DominantBaseline::Middle => AlignmentBaseline::Middle,
            DominantBaseline::TextAfterEdge => AlignmentBaseline::TextAfterEdge,
            DominantBaseline::TextBeforeEdge => AlignmentBaseline::TextBeforeEdge,
        };

        self.alignment_baseline_shift(alignment, font_size)
    }

    /* WHY: SVG 1.1 の基準線配置にはブラウザ間の差がある。BASE テーブルがないフォントにも対応するため、Chrome に合わせてメトリクスから位置を近似する。 https://www.w3.org/TR/SVG11/text.html#BaselineAlignmentProperties */
    pub(super) fn alignment_baseline_shift(
        &self,
        alignment: AlignmentBaseline,
        font_size: f32,
    ) -> f32 {
        match alignment {
            AlignmentBaseline::Auto | AlignmentBaseline::Baseline => 0.0,
            AlignmentBaseline::BeforeEdge | AlignmentBaseline::TextBeforeEdge => {
                self.ascent(font_size)
            }
            AlignmentBaseline::Middle => self.x_height(font_size) * MIDPOINT_RATIO,
            AlignmentBaseline::Central => {
                self.ascent(font_size) - self.height(font_size) * MIDPOINT_RATIO
            }
            AlignmentBaseline::AfterEdge | AlignmentBaseline::TextAfterEdge => {
                self.descent(font_size)
            }
            AlignmentBaseline::Ideographic => self.descent(font_size),
            AlignmentBaseline::Alphabetic => 0.0,
            AlignmentBaseline::Hanging => self.ascent(font_size) * HANGING_BASELINE_RATIO,
            AlignmentBaseline::Mathematical => self.ascent(font_size) * MIDPOINT_RATIO,
        }
    }
}
