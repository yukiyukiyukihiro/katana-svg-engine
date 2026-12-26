/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::AId;

impl AId {
    pub(super) fn is_presentation(&self) -> bool {
        self.presentation_font()
            || self.presentation_text()
            || self.presentation_paint()
            || self.presentation_other()
    }

    fn presentation_font(&self) -> bool {
        matches!(
            self,
            AId::FontFamily
                | AId::FontKerning // technically not presentation
                | AId::FontOpticalSizing // technically not presentation
                | AId::FontSize
                | AId::FontSizeAdjust
                | AId::FontStretch
                | AId::FontStyle
                | AId::FontVariant
                | AId::FontWeight
                | AId::FontVariationSettings
                | AId::GlyphOrientationHorizontal
                | AId::GlyphOrientationVertical
        )
    }

    fn presentation_text(&self) -> bool {
        matches!(
            self,
            AId::AlignmentBaseline
                | AId::BaselineShift
                | AId::Direction
                | AId::DominantBaseline
                | AId::LetterSpacing
                | AId::TextAnchor
                | AId::TextDecoration
                | AId::TextOverflow
                | AId::TextRendering
                | AId::UnicodeBidi
                | AId::WhiteSpace
                | AId::WordSpacing
                | AId::WritingMode
        )
    }

    fn presentation_paint(&self) -> bool {
        matches!(
            self,
            AId::Color
                | AId::ColorInterpolation
                | AId::ColorInterpolationFilters
                | AId::ColorRendering
                | AId::Fill
                | AId::FillOpacity
                | AId::FillRule
                | AId::FloodColor
                | AId::FloodOpacity
                | AId::LightingColor
                | AId::PaintOrder
                | AId::StopColor
                | AId::StopOpacity
                | AId::Stroke
                | AId::StrokeDasharray
                | AId::StrokeDashoffset
                | AId::StrokeLinecap
                | AId::StrokeLinejoin
                | AId::StrokeMiterlimit
                | AId::StrokeOpacity
                | AId::StrokeWidth
        )
    }

    fn presentation_other(&self) -> bool {
        matches!(
            self,
            AId::BackgroundColor // non-standard SVG attribute
                | AId::ClipPath
                | AId::ClipRule
                | AId::Display
                | AId::Filter
                | AId::ImageRendering
                | AId::Isolation // technically not presentation
                | AId::MarkerEnd
                | AId::MarkerMid
                | AId::MarkerStart
                | AId::Mask
                | AId::MaskType
                | AId::MixBlendMode // technically not presentation
                | AId::Opacity
                | AId::Overflow
                | AId::ShapeRendering
                | AId::Transform
                | AId::TransformOrigin
                | AId::VectorEffect
                | AId::Visibility
        )
    }

    /// Checks if the current attribute is inheritable.
    pub(super) fn is_inheritable(&self) -> bool {
        if self.is_presentation() {
            !super::attribute_inheritance::is_non_inheritable(*self)
        } else {
            false
        }
    }
}
