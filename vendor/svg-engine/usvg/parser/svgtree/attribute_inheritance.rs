/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::AId;

impl AId {
    pub(super) fn allows_inherit_value(&self) -> bool {
        self.inherit_value_font()
            || self.inherit_value_text()
            || self.inherit_value_paint()
            || self.inherit_value_other()
    }

    fn inherit_value_font(&self) -> bool {
        matches!(
            self,
            AId::FontFamily
                | AId::FontKerning
                | AId::FontOpticalSizing
                | AId::FontSize
                | AId::FontStretch
                | AId::FontStyle
                | AId::FontVariant
                | AId::FontWeight
                | AId::Kerning
        )
    }

    fn inherit_value_text(&self) -> bool {
        matches!(
            self,
            AId::AlignmentBaseline
                | AId::BaselineShift
                | AId::Direction
                | AId::DominantBaseline
                | AId::LetterSpacing
                | AId::TextAnchor
                | AId::TextDecoration
                | AId::TextRendering
                | AId::WordSpacing
                | AId::WritingMode
        )
    }

    fn inherit_value_paint(&self) -> bool {
        matches!(
            self,
            AId::Color
                | AId::ColorInterpolationFilters
                | AId::Fill
                | AId::FillOpacity
                | AId::FillRule
                | AId::FloodColor
                | AId::FloodOpacity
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

    fn inherit_value_other(&self) -> bool {
        matches!(
            self,
            AId::ClipPath
                | AId::ClipRule
                | AId::Display
                | AId::Filter
                | AId::ImageRendering
                | AId::MarkerEnd
                | AId::MarkerMid
                | AId::MarkerStart
                | AId::Mask
                | AId::Opacity
                | AId::Overflow
                | AId::ShapeRendering
                | AId::Visibility
        )
    }
}

pub(super) fn is_non_inheritable(id: AId) -> bool {
    matches!(
        id,
        AId::AlignmentBaseline
            | AId::BaselineShift
            | AId::ClipPath
            | AId::Display
            | AId::Filter
            | AId::FloodColor
            | AId::FloodOpacity
            | AId::Mask
            | AId::Opacity
            | AId::Overflow
            | AId::LightingColor
            | AId::StopColor
            | AId::StopOpacity
            | AId::TextDecoration
            | AId::Transform
            | AId::TransformOrigin
    )
}
