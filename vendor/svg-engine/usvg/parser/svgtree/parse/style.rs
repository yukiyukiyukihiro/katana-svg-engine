/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{AId, Document, EId, NodeId};
use super::attributes::append_attribute;
use super::css::XmlNode;
use simplecss::Declaration;
use svgtypes::FontShorthand;

pub(super) fn apply_element_styles<'input>(
    node: roxmltree::Node<'_, 'input>,
    parent_id: NodeId,
    tag_name: EId,
    style_sheet: &simplecss::StyleSheet,
    attrs_start_idx: usize,
    doc: &mut Document<'input>,
) {
    let mut insert = |aid, value: &str, important| {
        insert_style_attribute(
            parent_id,
            tag_name,
            aid,
            value,
            important,
            attrs_start_idx,
            doc,
        );
    };
    let mut write = |declaration: &Declaration| write_style_declaration(declaration, &mut insert);
    for rule in &style_sheet.rules {
        if rule.selector.matches(&XmlNode(node)) {
            for declaration in &rule.declarations {
                write(declaration);
            }
        }
    }
    if let Some(value) = node.attribute("style") {
        for_each_inline_declaration(value, &mut write);
    }
}

fn insert_style_attribute(
    parent_id: NodeId,
    tag_name: EId,
    aid: AId,
    value: &str,
    important: bool,
    attrs_start_idx: usize,
    doc: &mut Document,
) {
    let idx = doc.attrs[attrs_start_idx..]
        .iter_mut()
        .position(|a| a.name == aid);
    let added = append_attribute(
        parent_id,
        tag_name,
        aid,
        roxmltree::StringStorage::new_owned(value),
        important,
        doc,
    );
    if added {
        if let Some(idx) = idx {
            apply_style_precedence(doc, attrs_start_idx + idx, important);
        }
    }
}

fn apply_style_precedence(doc: &mut Document, existing_idx: usize, important: bool) {
    let last_idx = doc.attrs.len() - 1;
    /* WHY: 同じ優先度では後の宣言を採用し、important は normal より優先する。 */
    let has_precedence = !doc.attrs[existing_idx].important || important;
    if has_precedence {
        doc.attrs.swap(existing_idx, last_idx);
    }
    doc.attrs.pop();
}

fn write_style_declaration(declaration: &Declaration, insert: &mut impl FnMut(AId, &str, bool)) {
    let imp = declaration.important;
    let val = declaration.value;
    if declaration.name == "marker" {
        insert(AId::MarkerStart, val, imp);
        insert(AId::MarkerMid, val, imp);
        insert(AId::MarkerEnd, val, imp);
    } else if declaration.name == "font" {
        write_font_declaration(val, imp, insert);
    } else if let Some(aid) = AId::from_str(declaration.name).filter(|id| id.is_presentation()) {
        insert(aid, val, imp);
    }
}

fn write_font_declaration(value: &str, important: bool, insert: &mut impl FnMut(AId, &str, bool)) {
    let Ok(shorthand) = FontShorthand::from_str(value) else {
        log::warn!("Failed to parse {} value: '{}'", AId::Font, value);
        return;
    };
    reset_font_properties(important, insert);
    apply_font_shorthand(shorthand, important, insert);
}

fn reset_font_properties(important: bool, insert: &mut impl FnMut(AId, &str, bool)) {
    insert(AId::FontStyle, "normal", important);
    insert(AId::FontVariant, "normal", important);
    insert(AId::FontWeight, "normal", important);
    insert(AId::FontStretch, "normal", important);
    insert(AId::LineHeight, "normal", important);
    insert(AId::FontSizeAdjust, "none", important);
    insert(AId::FontKerning, "auto", important);
    insert(AId::FontVariantCaps, "normal", important);
    insert(AId::FontVariantLigatures, "normal", important);
    insert(AId::FontVariantNumeric, "normal", important);
    insert(AId::FontVariantEastAsian, "normal", important);
    insert(AId::FontVariantPosition, "normal", important);
}

fn apply_font_shorthand(
    shorthand: FontShorthand<'_>,
    important: bool,
    insert: &mut impl FnMut(AId, &str, bool),
) {
    shorthand
        .font_stretch
        .map(|s| insert(AId::FontStretch, s, important));
    shorthand
        .font_weight
        .map(|s| insert(AId::FontWeight, s, important));
    shorthand
        .font_variant
        .map(|s| insert(AId::FontVariant, s, important));
    shorthand
        .font_style
        .map(|s| insert(AId::FontStyle, s, important));
    insert(AId::FontSize, shorthand.font_size, important);
    insert(AId::FontFamily, shorthand.font_family, important);
}

fn for_each_inline_declaration(style: &str, mut write: impl FnMut(&Declaration<'_>)) {
    let mut parser = cssparser::Parser::new(style);
    while !parser.is_exhausted() {
        let segment = parser.parse_until_before(cssparser::Delimiter::Semicolon, |input| {
            let start = input.position();
            crate::css_parser_shared::CssParserShared::consume_nested(input)?;
            Ok::<_, cssparser::ParseError<()>>(input.slice_from(start))
        });
        for declaration in segment
            .into_iter()
            .flat_map(simplecss::DeclarationTokenizer::from)
        {
            write(&declaration);
        }

        if parser.next_including_whitespace_and_comments().is_err() {
            break;
        }
    }
}
