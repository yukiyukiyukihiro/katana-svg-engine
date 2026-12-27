/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ResolvedFont;
use crate::svg_engine::usvg::FontOpticalSizing;

pub(super) fn shaping_variations(
    variations: &[crate::svg_engine::usvg::FontVariation],
    font: &ResolvedFont,
    font_size: f32,
    optical_sizing: FontOpticalSizing,
) -> Vec<(harfrust::Tag, f32)> {
    use harfrust::Tag;
    let mut variations: Vec<_> = variations
        .iter()
        .map(|v| (Tag::from_be_bytes(v.tag), v.value))
        .collect();
    if optical_sizing == FontOpticalSizing::Auto {
        let has_explicit_opsz = variations.iter().any(|(tag, _)| *tag == *b"opsz");
        if !has_explicit_opsz && font.has_optical_sizing_axis {
            variations.push((crate::svg_engine::usvg::text::OPSZ, font_size));
        }
    }
    variations
}

pub(super) fn shaping_features(small_caps: bool, apply_kerning: bool) -> Vec<harfrust::Feature> {
    use harfrust::{Feature, Tag};
    let mut features = Vec::new();
    if small_caps {
        features.push(Feature::new(Tag::new(b"smcp"), 1, ..));
    }
    if !apply_kerning {
        features.push(Feature::new(Tag::new(b"kern"), 0, ..));
    }
    features
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../../src/svg_engine_shaping_options_model_tests.rs"
);
