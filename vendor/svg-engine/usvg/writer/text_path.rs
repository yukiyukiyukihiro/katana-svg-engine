/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::path::write_path_data;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{Group, Node, Text, TextFlow, TextPath};
use xmlwriter::XmlWriter;

pub(super) fn has_text_paths(parent: &Group) -> bool {
    for node in &parent.children {
        if let Node::Group(group) = node {
            if has_text_paths(group) {
                return true;
            }
        } else if let Node::Text(text) = node
            && text
                .chunks
                .iter()
                .any(|chunk| matches!(chunk.text_flow, TextFlow::Path(_)))
        {
            return true;
        }
        let mut need_path = false;
        node.subroots(|subroot| {
            if !need_path && has_text_paths(subroot) {
                need_path = true;
            }
        });
        if need_path {
            return true;
        }
    }
    false
}

/// Write the `path` elements for text paths.
pub(super) fn write_text_path_paths(parent: &Group, opt: &WriteOptions, xml: &mut XmlWriter) {
    for node in &parent.children {
        if let Node::Group(group) = node {
            write_text_path_paths(group, opt, xml);
        } else if let Node::Text(text) = node {
            write_text_path_chunks(text, opt, xml);
        }

        node.subroots(|subroot| write_text_path_paths(subroot, opt, xml));
    }
}
fn write_text_path_chunks(text: &Text, opt: &WriteOptions, xml: &mut XmlWriter) {
    for chunk in &text.chunks {
        if let TextFlow::Path(text_path) = &chunk.text_flow {
            write_text_path_definition(text_path, opt, xml);
        }
    }
}

fn write_text_path_definition(text_path: &TextPath, opt: &WriteOptions, xml: &mut XmlWriter) {
    /* WHY: 参照定義は描画境界を必要とせず、境界計算が溢れても有限な座標を保持する。 */
    xml.start_svg_element(EId::Path);
    xml.write_id_attribute(text_path.id(), opt);
    xml.write_svg_attribute(AId::Fill, "none");
    xml.write_svg_attribute(AId::Stroke, "none");
    write_path_data(text_path.path(), opt, xml);
    xml.end_element();
}
