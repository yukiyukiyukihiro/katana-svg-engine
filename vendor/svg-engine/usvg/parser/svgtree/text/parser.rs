/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::parse::{parse_svg_element, parse_tag_name};
use roxmltree::Error;

use super::super::{AId, Document, EId, NodeId, NodeKind};
use super::{XmlSpace, get_xmlspace, trim_text, trim_text_nodes};

const XLINK_NS: &str = "http://www.w3.org/1999/xlink";

pub(in crate::svg_engine::usvg::parser::svgtree) fn parse_svg_text_element<'input>(
    parent: roxmltree::Node<'_, 'input>,
    parent_id: NodeId,
    style_sheet: &simplecss::StyleSheet,
    doc: &mut Document<'input>,
) -> Result<(), Error> {
    debug_assert_eq!(parent.tag_name().name(), "text");

    let space = if doc.get(parent_id).has_attribute(AId::Space) {
        get_xmlspace(doc, parent_id, XmlSpace::Default)
    } else {
        if let Some(node) = doc
            .get(parent_id)
            .ancestors()
            .find(|n| n.has_attribute(AId::Space))
        {
            get_xmlspace(doc, node.id, XmlSpace::Default)
        } else {
            XmlSpace::Default
        }
    };

    parse_svg_text_element_impl(parent, parent_id, style_sheet, space, doc)?;

    trim_text_nodes(parent_id, space, doc);
    Ok(())
}

fn parse_svg_text_element_impl<'input>(
    parent: roxmltree::Node<'_, 'input>,
    parent_id: NodeId,
    style_sheet: &simplecss::StyleSheet,
    space: XmlSpace,
    doc: &mut Document<'input>,
) -> Result<(), Error> {
    for node in parent.children() {
        if node.is_text() {
            let text = trim_text(node.text().unwrap(), space);
            doc.append(parent_id, NodeKind::Text(text));
            continue;
        }

        let (tag_name, is_tref) = match text_tag(node, parent) {
            Some(v) => v,
            None => continue,
        };

        let node_id = parse_svg_element(node, parent_id, tag_name, style_sheet, false, doc)?;
        let space = get_xmlspace(doc, node_id, space);

        if is_tref {
            append_tref_text(node, node_id, space, doc);
        } else {
            parse_svg_text_element_impl(node, node_id, style_sheet, space, doc)?;
        }
    }

    Ok(())
}

fn text_tag(node: roxmltree::Node, parent: roxmltree::Node) -> Option<(EId, bool)> {
    let mut tag_name = parse_tag_name(node)?;
    if tag_name == EId::A {
        tag_name = EId::Tspan;
    }
    if !matches!(tag_name, EId::Tspan | EId::Tref | EId::TextPath) {
        return None;
    }
    if tag_name == EId::TextPath && parent.tag_name().name() != "text" {
        return None;
    }
    let is_tref = tag_name == EId::Tref;
    if is_tref {
        tag_name = EId::Tspan;
    }
    Some((tag_name, is_tref))
}

fn append_tref_text(node: roxmltree::Node, node_id: NodeId, space: XmlSpace, doc: &mut Document) {
    let link_value = node
        .attribute((XLINK_NS, "href"))
        .or_else(|| node.attribute("href"));
    if let Some(href) = link_value {
        if let Some(text) = resolve_tref_text(node.document(), href) {
            let text = trim_text(&text, space);
            doc.append(node_id, NodeKind::Text(text));
        }
    }
}

fn resolve_tref_text(xml: &roxmltree::Document, href: &str) -> Option<String> {
    let id = svgtypes::IRI::from_str(href).ok()?.0;

    /* WHY: trefの参照先がSVG要素であることを確認してから文字データを集める。 */
    let node = xml.descendants().find(|n| n.attribute("id") == Some(id))?;

    parse_tag_name(node)?;

    /* WHY: 属性を評価せず、参照要素配下のtext nodeだけを重複なく連結する。 */
    let text: String = node
        .descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect();
    if text.is_empty() { None } else { Some(text) }
}
