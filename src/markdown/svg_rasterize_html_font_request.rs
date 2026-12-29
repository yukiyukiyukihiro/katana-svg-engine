use std::collections::BTreeSet;

use super::entities::decode_xml_entities;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(in super::super::super) struct HtmlFontRequest {
    pub(in super::super::super) families: Vec<String>,
    pub(in super::super::super) needs_cjk: bool,
    pub(in super::super::super) needs_emoji: bool,
    pub(in super::super::super) needs_unicode_fallback: bool,
}

impl HtmlFontRequest {
    pub(super) fn from_markup(markup: &str) -> Self {
        let mut families = BTreeSet::new();
        for value in font_family_values(markup) {
            for family in value.split(',') {
                let decoded_family = decode_xml_entities(family);
                let family = decoded_family.trim().trim_matches(['\'', '"']);
                if !family.is_empty() {
                    families.insert(family.to_lowercase());
                }
            }
        }
        #[cfg(target_os = "macos")]
        /* WHY: 登録済みの書体は描画optionsで追加するため、システム探索とDBのキーから外す。 */
        families.retain(|family| {
            !crate::markdown::svg_rasterize::native_html_faces::is_used_alias(markup, family)
        });
        Self {
            families: families.into_iter().collect(),
            needs_cjk: markup.chars().any(is_cjk_character),
            needs_emoji: markup.chars().any(is_emoji_character),
            needs_unicode_fallback: markup.chars().any(needs_unicode_fallback),
        }
    }

    pub(in super::super::super) fn from_text(font_family: &str, text: &str) -> Self {
        /* WHY: 既存の属性・宣言形式だけをマークアップとして解析し、通常の書体リストは直接読む。 */
        let mut families = if font_family.contains(['=', ':']) {
            Self::from_markup(font_family).families
        } else {
            Vec::new()
        };
        if families.is_empty() {
            families = normalized_font_families(font_family);
        }
        Self {
            families,
            needs_cjk: text.chars().any(is_cjk_character),
            needs_emoji: text.chars().any(is_emoji_character),
            needs_unicode_fallback: text.chars().any(needs_unicode_fallback),
        }
    }
}

fn normalized_font_families(font_family: &str) -> Vec<String> {
    let mut names = font_family.split(',').map(str::trim).filter_map(|token| {
        let decoded;
        let name = if token.contains('&') {
            decoded = decode_xml_entities(token);
            decoded.trim()
        } else {
            token
        };
        let name = name.trim_matches(['\'', '"']);
        (!name.is_empty()).then(|| name.to_lowercase())
    });
    /* WHY: 単一名に木を作らず、多重指定は重複数に比例した領域を残さない。 */
    if !font_family.contains(',') {
        return names.next().map_or_else(Vec::new, |name| vec![name]);
    }
    names.collect::<BTreeSet<_>>().into_iter().collect()
}

fn font_family_values(markup: &str) -> Vec<&str> {
    let lowercase = markup.to_ascii_lowercase();
    let mut values = Vec::new();
    collect_font_family_values(markup, &lowercase, "font-family=", true, &mut values);
    collect_font_family_values(markup, &lowercase, "font-family:", false, &mut values);
    values
}

fn collect_font_family_values<'a>(
    markup: &'a str,
    lowercase: &str,
    needle: &str,
    attribute_value: bool,
    values: &mut Vec<&'a str>,
) {
    let mut search_start = 0;
    while let Some(relative_index) = lowercase[search_start..].find(needle) {
        let value_start = search_start + relative_index + needle.len();
        let value = markup[value_start..].trim_start();
        let value = font_family_value(value, attribute_value);
        values.push(value);
        search_start = value_start;
    }
}

fn font_family_value(value: &str, attribute_value: bool) -> &str {
    if !attribute_value {
        return before_declaration_boundary(value).trim_matches(['\'', '"']);
    }
    match value.as_bytes().first().copied() {
        Some(quote) if matches!(quote, b'\'' | b'"') => quoted_attribute_value(&value[1..], quote),
        _ => bare_attribute_value(value),
    }
}

fn quoted_attribute_value(value: &str, quote: u8) -> &str {
    value
        .split_once(char::from(quote))
        .map_or(value, |(family, _)| family)
}

fn bare_attribute_value(value: &str) -> &str {
    value
        .split(|character: char| {
            character.is_ascii_whitespace() || matches!(character, ';' | '>' | '/')
        })
        .next()
        .unwrap_or("")
}

fn before_declaration_boundary(value: &str) -> &str {
    let value = value.split([';', '>']).next().unwrap_or("").trim_end();
    let unmatched_quote = (*b"'\"")
        .into_iter()
        .filter(|&quote| {
            value
                .bytes()
                .filter(|&character| character == quote)
                .count()
                % 2
                == 1
        })
        .filter_map(|quote| value.bytes().position(|character| character == quote))
        .min();
    unmatched_quote.map_or(value, |index| &value[..index])
}

#[cfg(target_os = "macos")]
pub(in crate::markdown::svg_rasterize) fn needs_native_script_fallback(character: char) -> bool {
    is_cjk_character(character)
        || (!character.is_ascii()
            && !matches!(
                icu_properties::CodePointMapData::<icu_properties::props::Script>::new()
                    .get(character),
                icu_properties::props::Script::Latin | icu_properties::props::Script::Common
            )
            && !icu_properties::CodePointSetData::new::<
                icu_properties::props::DefaultIgnorableCodePoint,
            >()
            .contains(character))
}

fn needs_unicode_fallback(character: char) -> bool {
    !character.is_ascii() && !is_cjk_character(character) && !is_emoji_character(character)
}

pub(in crate::markdown::svg_rasterize) fn is_cjk_character(character: char) -> bool {
    matches!(
        character as u32,
        0x2E80..=0x2EFF
            | 0x3000..=0x303F
            | 0x3040..=0x30FF
            | 0x3100..=0x312F
            | 0x3130..=0x318F
            | 0x31A0..=0x31BF
            | 0x31C0..=0x31EF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xAC00..=0xD7AF
            | 0xF900..=0xFAFF
            | 0xFF00..=0xFFEF
            | 0x20000..=0x2FA1F
    )
}

fn is_emoji_character(character: char) -> bool {
    matches!(
        character as u32,
        0x2300..=0x23FF | 0x2600..=0x27BF | 0x1F000..=0x1FAFF
    )
}

#[cfg(test)]
#[path = "svg_rasterize_html_font_request_parsing_tests.rs"]
mod tests;
