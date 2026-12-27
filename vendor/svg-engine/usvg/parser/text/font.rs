/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, SvgNode};
use super::super::{OptionLog, converter};
use super::axes::add_standard_variations;
use super::variation::parse_font_variation_settings;
use crate::svg_engine::usvg::{Font, FontStretch, FontStyle};
use svgtypes::{FontFamily, parse_font_families};

const THIN_WEIGHT: usize = 100;
const EXTRA_LIGHT_WEIGHT: usize = 200;
const LIGHT_WEIGHT: usize = 300;
const NORMAL_WEIGHT: usize = 400;
const MEDIUM_WEIGHT: usize = 500;
const SEMI_BOLD_WEIGHT: usize = 600;
const BOLD_WEIGHT: usize = 700;
const EXTRA_BOLD_WEIGHT: usize = 800;
const BLACK_WEIGHT: usize = 900;
const WEIGHT_STEP: usize = 100;

pub(in crate::svg_engine::usvg::parser) fn convert_font(
    node: SvgNode,
    state: &converter::State,
) -> Font {
    let style: FontStyle = node.find_attribute(AId::FontStyle).unwrap_or_default();
    let stretch = conv_font_stretch(node);
    let weight = resolve_font_weight(node);
    let mut variations = parse_font_variation_settings(node);
    add_standard_variations(&mut variations, style, stretch, weight);
    let families = resolve_font_families(node, state);

    Font {
        families,
        style,
        stretch,
        weight,
        variations,
    }
}

fn resolve_font_families(node: SvgNode, state: &converter::State) -> Vec<FontFamily> {
    let font_families = if let Some(n) = node.ancestors().find(|n| n.has_attribute(AId::FontFamily))
    {
        n.attribute(AId::FontFamily).unwrap_or("")
    } else {
        ""
    };

    let mut families = parse_font_families(font_families)
        .ok()
        .log_none(|| {
            log::warn!(
                "Failed to parse {} value: '{}'. Falling back to {}.",
                AId::FontFamily,
                font_families,
                state.opt.font_family
            );
        })
        .unwrap_or_default();

    if families.is_empty() {
        families.push(FontFamily::Named(state.opt.font_family.clone()));
    }

    families
}

/* WHY: 相対指定の narrower と wider の解決は未対応。 */
fn conv_font_stretch(node: SvgNode) -> FontStretch {
    if let Some(n) = node.ancestors().find(|n| n.has_attribute(AId::FontStretch)) {
        match n.attribute(AId::FontStretch).unwrap_or("") {
            "narrower" | "condensed" => FontStretch::Condensed,
            "ultra-condensed" => FontStretch::UltraCondensed,
            "extra-condensed" => FontStretch::ExtraCondensed,
            "semi-condensed" => FontStretch::SemiCondensed,
            "semi-expanded" => FontStretch::SemiExpanded,
            "wider" | "expanded" => FontStretch::Expanded,
            "extra-expanded" => FontStretch::ExtraExpanded,
            "ultra-expanded" => FontStretch::UltraExpanded,
            _ => FontStretch::Normal,
        }
    } else {
        FontStretch::Normal
    }
}

fn resolve_font_weight(node: SvgNode) -> u16 {
    let nodes: Vec<_> = node.ancestors().collect();
    let mut weight = NORMAL_WEIGHT;
    for n in nodes.iter().rev().skip(1) {
        /* WHY: ルートはウェイトの継承元にならない。 */
        weight = match n.attribute(AId::FontWeight).unwrap_or("") {
            "normal" => NORMAL_WEIGHT,
            "bold" => BOLD_WEIGHT,
            "100" => THIN_WEIGHT,
            "200" => EXTRA_LIGHT_WEIGHT,
            "300" => LIGHT_WEIGHT,
            "400" => NORMAL_WEIGHT,
            "500" => MEDIUM_WEIGHT,
            "600" => SEMI_BOLD_WEIGHT,
            "700" => BOLD_WEIGHT,
            "800" => EXTRA_BOLD_WEIGHT,
            "900" => BLACK_WEIGHT,
            "bolder" => relative_font_weight(weight, true),
            "lighter" => relative_font_weight(weight, false),
            _ => weight,
        };
    }

    weight as u16
}

fn relative_font_weight(weight: usize, bolder: bool) -> usize {
    /* WHY: 既定の太さでは Chrome と Inkscape の相対指定に合わせる。 */
    if weight == NORMAL_WEIGHT {
        return if bolder {
            BOLD_WEIGHT
        } else {
            EXTRA_LIGHT_WEIGHT
        };
    }
    let value = if bolder {
        weight + WEIGHT_STEP
    } else {
        weight - WEIGHT_STEP
    };
    value.clamp(THIN_WEIGHT, BLACK_WEIGHT)
}
