/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::FontVariation;

const AXIS_TAG_BYTES: usize = 4;

/// Parses the `font-variation-settings` CSS property.
///
/// Syntax: `normal | [ <string> <number> ]#`
/// Example: `"wght" 700, "wdth" 50`
pub(super) fn parse_font_variation_settings(node: SvgNode) -> Vec<FontVariation> {
    let Some(value) = font_variation_settings_value(node) else {
        return Vec::new();
    };

    /* WHY: normal は個別の軸指定を解除する。 */
    if value.eq_ignore_ascii_case("normal") || value.is_empty() {
        return Vec::new();
    }

    let mut variations = Vec::new();

    for part in value.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some(variation) = parse_variation_part(part) {
            variations.push(variation);
        }
    }

    variations
}

fn font_variation_settings_value<'a, 'input: 'a>(node: SvgNode<'a, 'input>) -> Option<&'a str> {
    let n = node
        .ancestors()
        .find(|n| n.has_attribute(AId::FontVariationSettings))?;
    let value = n.attribute(AId::FontVariationSettings).unwrap_or("");
    log::debug!("Found font-variation-settings: '{}'", value);
    Some(value)
}

fn parse_variation_part(part: &str) -> Option<FontVariation> {
    let mut chars = part.chars().peekable();
    let tag_str = parse_variation_tag(&mut chars)?;
    while chars.peek().map_or(false, |c| c.is_whitespace()) {
        chars.next();
    }
    let value_str: String = chars.collect();
    let value_str = value_str.trim();
    let value = match value_str.parse::<f32>() {
        Ok(v) => v,
        Err(_) => {
            log::warn!("Invalid font-variation-settings value: '{}'", value_str);
            return None;
        }
    };
    let tag = tag_str.as_bytes().try_into().ok()?;
    Some(FontVariation::new(tag, value))
}

fn parse_variation_tag(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<String> {
    let quote = match chars.next() {
        Some('"') => '"',
        Some('\'') => '\'',
        _ => return None,
    };
    let mut tag = String::new();
    for c in chars.by_ref() {
        if c == quote {
            break;
        }
        tag.push(c);
    }
    if tag.len() != AXIS_TAG_BYTES {
        log::warn!(
            "Invalid font-variation-settings tag: '{}' (must be 4 characters)",
            tag
        );
        return None;
    }
    Some(tag)
}
