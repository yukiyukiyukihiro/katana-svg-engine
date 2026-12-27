/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ZERO_TOLERANCE_ULPS;
use crate::svg_engine::usvg::{ApproxZeroUlps, GlyphId};
use fontdb::ID;
use tiny_skia_path::Transform;

const SBIX_BASELINE_OFFSET_EM: f32 = 0.128;

/// A glyph that has already been positioned correctly.
///
/// Note that the transform already takes the font size into consideration, so applying the
/// transform to the outline of the glyphs is all that is necessary to display it correctly.
#[derive(Clone, Debug)]
pub struct PositionedGlyph {
    /// Returns the transform of the glyph itself within the cluster. For example,
    /// for zalgo text, it contains the transform to position the glyphs above/below
    /// the main glyph.
    pub(super) glyph_ts: Transform,
    /// Returns the transform of the whole cluster that the glyph is part of.
    pub(super) cluster_ts: Transform,
    /// Returns the transform of the span that the glyph is a part of.
    pub(super) span_ts: Transform,
    /// The units per em of the font the glyph belongs to.
    pub(super) units_per_em: u16,
    /// The font size the glyph should be scaled to.
    pub(super) font_size: f32,
    /// The ID of the glyph.
    pub id: GlyphId,
    /// The text from the original string that corresponds to that glyph.
    pub text: String,
    /// The ID of the font the glyph should be taken from. Can be used with the
    /// [font database of the tree](crate::svg_engine::usvg::Tree::fontdb) this glyph is part of.
    pub font: ID,
}

impl PositionedGlyph {
    /// Returns the font size for this glyph.
    pub fn font_size(&self) -> f32 {
        self.font_size
    }

    /// Returns the transform of glyph.
    pub fn transform(&self) -> Transform {
        let sx = self.font_size / self.units_per_em as f32;

        self.span_ts
            .pre_concat(self.cluster_ts)
            .pre_concat(Transform::from_scale(sx, sx))
            .pre_concat(self.glyph_ts)
    }

    /// Returns the transform of glyph, assuming that an outline
    /// glyph is being used (i.e. from the `glyf` or `CFF/CFF2` table).
    pub fn outline_transform(&self) -> Transform {
        /* WHY: アウトラインは既定で上下が反転する。 */
        self.transform()
            .pre_concat(Transform::from_scale(1.0, -1.0))
    }

    /// Returns the transform for the glyph, assuming that a CBTD-based raster glyph
    /// is being used.
    pub fn cbdt_transform(&self, x: f32, y: f32, pixels_per_em: f32) -> Transform {
        self.transform()
            .pre_concat(Transform::from_scale(
                self.units_per_em as f32 / pixels_per_em,
                self.units_per_em as f32 / pixels_per_em,
            ))
            /* WHY: 画像の左上を基準にした座標から、ベースラインを基準にした座標へ移す。 */
            .pre_translate(x, -y)
    }

    /// Returns the transform for the glyph, assuming that a sbix-based raster glyph
    /// is being used.
    pub fn sbix_transform(
        &self,
        x: f32,
        y: f32,
        x_min: f32,
        y_min: f32,
        pixels_per_em: f32,
        height: f32,
    ) -> Transform {
        /* WHY: sbix では CBDT と異なりグリフの輪郭の境界も原点に影響する。 */
        let bbox_x_shift = -x_min;

        let bbox_y_shift = if y_min.approx_zero_ulps(ZERO_TOLERANCE_ULPS) {
            /* WHY: Apple Color Emoji の縦方向のずれはフォントに含まれないため、y がゼロのときだけ macOS の位置を近似する。 https://github.com/harfbuzz/harfbuzz/issues/2679#issuecomment-1345595425 */
            SBIX_BASELINE_OFFSET_EM * self.units_per_em as f32
        } else {
            -y_min
        };

        self.transform()
            .pre_concat(Transform::from_translate(bbox_x_shift, bbox_y_shift))
            .pre_concat(Transform::from_scale(
                self.units_per_em as f32 / pixels_per_em,
                self.units_per_em as f32 / pixels_per_em,
            ))
            /* WHY: 画像の左上を基準にした座標から、ベースラインを基準にした座標へ移す。 */
            .pre_translate(x, -height - y)
    }

    /// Returns the transform for the glyph, assuming that an SVG glyph is
    /// being used.
    pub fn svg_transform(&self) -> Transform {
        self.transform()
    }

    /// Returns the transform for the glyph, assuming that a COLR glyph is
    /// being used.
    pub fn colr_transform(&self) -> Transform {
        self.outline_transform()
    }
}
