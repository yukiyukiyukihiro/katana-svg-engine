/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::{FontStretch, FontStyle, FontVariation};

const ULTRA_CONDENSED_WIDTH_PERCENT: f32 = 50.0;
const EXTRA_CONDENSED_WIDTH_PERCENT: f32 = 62.5;
const CONDENSED_WIDTH_PERCENT: f32 = 75.0;
const SEMI_CONDENSED_WIDTH_PERCENT: f32 = 87.5;
const NORMAL_WIDTH_PERCENT: f32 = 100.0;
const SEMI_EXPANDED_WIDTH_PERCENT: f32 = 112.5;
const EXPANDED_WIDTH_PERCENT: f32 = 125.0;
const EXTRA_EXPANDED_WIDTH_PERCENT: f32 = 150.0;
const ULTRA_EXPANDED_WIDTH_PERCENT: f32 = 200.0;
const OBLIQUE_SLANT: f32 = -12.0;

pub(super) fn add_standard_variations(
    variations: &mut Vec<FontVariation>,
    style: FontStyle,
    stretch: FontStretch,
    weight: u16,
) {
    /* WHY: 可変フォントの軸が明示されていない場合だけ標準の CSS プロパティを反映する。 */

    let has_wght = variations.iter().any(|v| &v.tag == b"wght");
    let has_wdth = variations.iter().any(|v| &v.tag == b"wdth");
    let has_ital = variations.iter().any(|v| &v.tag == b"ital");
    let has_slnt = variations.iter().any(|v| &v.tag == b"slnt");

    if !has_wght {
        variations.push(FontVariation::new(*b"wght", weight as f32));
    }

    /* WHY: wdth 軸は標準幅を 100 とする百分率で表す。 */

    if !has_wdth {
        let wdth = font_stretch_percentage(stretch);
        if wdth != NORMAL_WIDTH_PERCENT {
            variations.push(FontVariation::new(*b"wdth", wdth));
        }
    }

    add_style_variations(variations, style, has_ital, has_slnt);
}

fn add_style_variations(
    variations: &mut Vec<FontVariation>,
    style: FontStyle,
    has_ital: bool,
    has_slnt: bool,
) {
    if !has_ital && style == FontStyle::Italic {
        variations.push(FontVariation::new(*b"ital", 1.0));
    }

    /* WHY: 斜体の既定値として 12 度の傾きを使う。 */

    if !has_slnt && style == FontStyle::Oblique {
        variations.push(FontVariation::new(*b"slnt", OBLIQUE_SLANT));
    }
}

fn font_stretch_percentage(stretch: FontStretch) -> f32 {
    match stretch {
        FontStretch::UltraCondensed => ULTRA_CONDENSED_WIDTH_PERCENT,
        FontStretch::ExtraCondensed => EXTRA_CONDENSED_WIDTH_PERCENT,
        FontStretch::Condensed => CONDENSED_WIDTH_PERCENT,
        FontStretch::SemiCondensed => SEMI_CONDENSED_WIDTH_PERCENT,
        FontStretch::Normal => NORMAL_WIDTH_PERCENT,
        FontStretch::SemiExpanded => SEMI_EXPANDED_WIDTH_PERCENT,
        FontStretch::Expanded => EXPANDED_WIDTH_PERCENT,
        FontStretch::ExtraExpanded => EXTRA_EXPANDED_WIDTH_PERCENT,
        FontStretch::UltraExpanded => ULTRA_EXPANDED_WIDTH_PERCENT,
    }
}
