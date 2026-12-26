/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ResolvedFont;
use crate::svg_engine::usvg::FontOpticalSizing;

pub(super) fn shaping_variations(
    variations: &[crate::svg_engine::usvg::FontVariation],
    font: &ResolvedFont,
    font_size: f32,
    optical_sizing: FontOpticalSizing,
) -> Vec<svg_harfrust::Variation> {
    use svg_harfrust::{Tag, Variation};
    let mut variations: Vec<Variation> = variations
        .iter()
        .map(|v| Variation {
            tag: Tag::from_be_bytes(v.tag),
            value: v.value,
        })
        .collect();
    if optical_sizing == FontOpticalSizing::Auto {
        let has_explicit_opsz = variations.iter().any(|v| v.tag == *b"opsz");
        if !has_explicit_opsz && font.has_optical_sizing_axis {
            variations.push(Variation {
                tag: crate::svg_engine::usvg::text::OPSZ,
                value: font_size,
            });
        }
    }
    variations
}

pub(super) fn shaping_features(
    small_caps: bool,
    apply_kerning: bool,
) -> Vec<svg_harfrust::Feature> {
    use svg_harfrust::{Feature, Tag};
    let mut features = Vec::new();
    if small_caps {
        features.push(Feature::new(Tag::new(b"smcp"), 1, ..));
    }
    if !apply_kerning {
        features.push(Feature::new(Tag::new(b"kern"), 0, ..));
    }
    features
}
