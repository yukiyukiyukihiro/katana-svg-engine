/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{AId, Attribute, Document, EId, NodeData, NodeId, NodeKind};
use css::resolve_css;
use nodes::parse_xml_node_children;
use recursion::{fix_recursive_fe_image, fix_recursive_links, fix_recursive_patterns};
use roxmltree::Error;
use std::collections::HashMap;

mod attributes;
mod css;
mod inheritance;
mod nodes;
mod recursion;
mod references;
mod style;

pub(super) use nodes::{parse_svg_element, parse_tag_name};

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const XLINK_NS: &str = "http://www.w3.org/1999/xlink";
const XML_NAMESPACE_NS: &str = "http://www.w3.org/XML/1998/namespace";

impl<'input> Document<'input> {
    /// Parses a [`Document`] from a [`roxmltree::Document`].
    pub fn parse_tree(
        xml: &roxmltree::Document<'input>,
        injected_stylesheet: Option<&'input str>,
    ) -> Result<Document<'input>, Error> {
        parse(xml, injected_stylesheet)
    }

    pub(crate) fn append(&mut self, parent_id: NodeId, kind: NodeKind) -> NodeId {
        let new_child_id = NodeId::from(self.nodes.len());
        self.nodes.push(NodeData {
            parent: Some(parent_id),
            next_sibling: None,
            children: None,
            kind,
        });

        let last_child_id = self.nodes[parent_id.get_usize()].children.map(|(_, id)| id);

        if let Some(id) = last_child_id {
            self.nodes[id.get_usize()].next_sibling = Some(new_child_id);
        }

        self.nodes[parent_id.get_usize()].children = Some(
            if let Some((first_child_id, _)) = self.nodes[parent_id.get_usize()].children {
                (first_child_id, new_child_id)
            } else {
                (new_child_id, new_child_id)
            },
        );

        new_child_id
    }

    fn append_attribute(
        &mut self,
        name: AId,
        value: roxmltree::StringStorage<'input>,
        important: bool,
    ) {
        self.attrs.push(Attribute {
            name,
            value,
            important,
        });
    }
}

fn parse<'input>(
    xml: &roxmltree::Document<'input>,
    injected_stylesheet: Option<&'input str>,
) -> Result<Document<'input>, Error> {
    let mut doc = Document {
        nodes: Vec::new(),
        attrs: Vec::new(),
        links: HashMap::new(),
    };

    let id_map = xml_id_map(xml);

    add_root(&mut doc);

    let style_sheet = resolve_css(xml, injected_stylesheet);

    parse_xml_node_children(
        xml.root(),
        xml.root(),
        doc.root().id,
        &style_sheet,
        false,
        0,
        &mut doc,
        &id_map,
    )?;

    require_svg_root(&doc)?;
    finalize_document(&mut doc);
    Ok(doc)
}

fn xml_id_map<'a, 'input: 'a>(
    xml: &'a roxmltree::Document<'input>,
) -> HashMap<&'a str, roxmltree::Node<'a, 'input>> {
    let mut id_map = HashMap::new();
    for node in xml.descendants() {
        if let Some(id) = node.attribute("id") {
            if !id_map.contains_key(id) {
                id_map.insert(id, node);
            }
        }
    }
    id_map
}

fn add_root(doc: &mut Document) {
    doc.nodes.push(NodeData {
        parent: None,
        next_sibling: None,
        children: None,
        kind: NodeKind::Root,
    });
}

fn require_svg_root(doc: &Document) -> Result<(), Error> {
    match doc.root().first_element_child() {
        Some(child) => {
            if child.tag_name() != Some(EId::Svg) {
                return Err(roxmltree::Error::NoRootNode);
            }
        }
        None => return Err(roxmltree::Error::NoRootNode),
    }
    Ok(())
}

fn finalize_document(doc: &mut Document) {
    /* WHY: すべての要素を追加してから ID を索引化し、後方にある定義も参照できるようにする。 */
    let mut links = HashMap::new();
    for node in doc.descendants() {
        if let Some(id) = node.attribute::<&str>(AId::Id) {
            links.insert(id.to_string(), node.id);
        }
    }
    doc.links = links;

    fix_recursive_patterns(doc);
    fix_recursive_links(EId::ClipPath, AId::ClipPath, doc);
    fix_recursive_links(EId::Mask, AId::Mask, doc);
    fix_recursive_links(EId::Filter, AId::Filter, doc);
    fix_recursive_fe_image(doc);
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../../src/svg_engine_svgtree_parse_model_tests.rs"
);
