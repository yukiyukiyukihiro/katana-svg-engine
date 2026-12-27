/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{Document, EId, NodeId, NodeKind, ShortRange};
use super::SVG_NS;
use super::attributes::copy_presentational_attributes;
use super::references::parse_svg_use_element;
use super::style::apply_element_styles;
use roxmltree::Error;
use std::collections::HashMap;

const MAX_XML_DEPTH: u32 = 1024;
const MAX_SVG_NODES: usize = 1_000_000;

pub(in crate::svg_engine::usvg::parser::svgtree) fn parse_tag_name(
    node: roxmltree::Node,
) -> Option<EId> {
    if !node.is_element() {
        return None;
    }

    if !matches!(node.tag_name().namespace(), None | Some(SVG_NS)) {
        return None;
    }

    EId::from_str(node.tag_name().name())
}

pub(super) fn parse_xml_node_children<'input>(
    parent: roxmltree::Node<'_, 'input>,
    origin: roxmltree::Node,
    parent_id: NodeId,
    style_sheet: &simplecss::StyleSheet,
    ignore_ids: bool,
    depth: u32,
    doc: &mut Document<'input>,
    id_map: &HashMap<&str, roxmltree::Node<'_, 'input>>,
) -> Result<(), Error> {
    for node in parent.children() {
        parse_xml_node(
            node,
            origin,
            parent_id,
            style_sheet,
            ignore_ids,
            depth,
            doc,
            id_map,
        )?;
    }

    Ok(())
}

pub(super) fn parse_xml_node<'input>(
    node: roxmltree::Node<'_, 'input>,
    origin: roxmltree::Node,
    parent_id: NodeId,
    style_sheet: &simplecss::StyleSheet,
    ignore_ids: bool,
    depth: u32,
    doc: &mut Document<'input>,
    id_map: &HashMap<&str, roxmltree::Node<'_, 'input>>,
) -> Result<(), Error> {
    if depth > MAX_XML_DEPTH {
        return Err(Error::NodesLimitReached);
    }

    let tag_name = match renderable_tag(node) {
        Some(id) => id,
        None => return Ok(()),
    };

    let node_id = parse_svg_element(node, parent_id, tag_name, style_sheet, ignore_ids, doc)?;
    if tag_name == EId::Text {
        super::super::text::parse_svg_text_element(node, node_id, style_sheet, doc)?;
    } else if tag_name == EId::Use {
        parse_svg_use_element(node, origin, node_id, style_sheet, depth + 1, doc, id_map)?;
    } else {
        parse_xml_node_children(
            node,
            origin,
            node_id,
            style_sheet,
            ignore_ids,
            depth + 1,
            doc,
            id_map,
        )?;
    }

    Ok(())
}

fn renderable_tag(node: roxmltree::Node) -> Option<EId> {
    let tag_name = parse_tag_name(node)?;
    if tag_name == EId::Style {
        return None;
    }
    /* WHY: リンクは子要素を持つグループとして描画する。 */
    Some(if tag_name == EId::A { EId::G } else { tag_name })
}

pub(in crate::svg_engine::usvg::parser::svgtree) fn parse_svg_element<'input>(
    xml_node: roxmltree::Node<'_, 'input>,
    parent_id: NodeId,
    tag_name: EId,
    style_sheet: &simplecss::StyleSheet,
    ignore_ids: bool,
    doc: &mut Document<'input>,
) -> Result<NodeId, Error> {
    let attrs_start_idx = doc.attrs.len();
    copy_presentational_attributes(xml_node, parent_id, tag_name, ignore_ids, doc);
    apply_element_styles(
        xml_node,
        parent_id,
        tag_name,
        style_sheet,
        attrs_start_idx,
        doc,
    );
    if doc.nodes.len() > MAX_SVG_NODES {
        return Err(Error::NodesLimitReached);
    }
    let node_id = doc.append(
        parent_id,
        NodeKind::Element {
            tag_name,
            attributes: ShortRange::new(attrs_start_idx as u32, doc.attrs.len() as u32),
        },
    );
    Ok(node_id)
}
