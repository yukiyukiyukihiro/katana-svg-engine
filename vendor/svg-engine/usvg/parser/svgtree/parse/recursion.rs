/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{AId, Document, EId, NodeId, SvgNode};

pub(super) fn fix_recursive_patterns(doc: &mut Document) {
    while let Some(node_id) = find_recursive_pattern(AId::Fill, doc) {
        let idx = doc.get(node_id).attribute_id(AId::Fill).unwrap();
        doc.attrs[idx].value = roxmltree::StringStorage::Borrowed("none");
    }

    while let Some(node_id) = find_recursive_pattern(AId::Stroke, doc) {
        let idx = doc.get(node_id).attribute_id(AId::Stroke).unwrap();
        doc.attrs[idx].value = roxmltree::StringStorage::Borrowed("none");
    }
}

fn find_recursive_pattern(aid: AId, doc: &mut Document) -> Option<NodeId> {
    for pattern_node in doc
        .root()
        .descendants()
        .filter(|n| n.tag_name() == Some(EId::Pattern))
    {
        for node in pattern_node.descendants() {
            if let Some(id) = recursive_pattern_node(aid, doc, pattern_node, node) {
                return Some(id);
            }
        }
    }
    None
}

fn recursive_pattern_node(
    aid: AId,
    doc: &Document,
    pattern: SvgNode,
    node: SvgNode,
) -> Option<NodeId> {
    let svgtypes::Paint::FuncIRI(link_id, _) = node.try_attribute(aid)? else {
        return None;
    };
    if link_id == pattern.element_id() {
        return Some(node.id);
    }
    let linked_node = doc.element_by_id(link_id)?;
    linked_node.descendants().find_map(|child| {
        let paint = child.try_attribute(aid)?;
        match paint {
            svgtypes::Paint::FuncIRI(id, _) if id == pattern.element_id() => Some(child.id),
            _ => None,
        }
    })
}

pub(super) fn fix_recursive_links(eid: EId, aid: AId, doc: &mut Document) {
    while let Some(node_id) = find_recursive_link(eid, aid, doc) {
        let idx = doc.get(node_id).attribute_id(aid).unwrap();
        doc.attrs[idx].value = roxmltree::StringStorage::Borrowed("none");
    }
}

fn find_recursive_link(eid: EId, aid: AId, doc: &Document) -> Option<NodeId> {
    for node in doc
        .root()
        .descendants()
        .filter(|n| n.tag_name() == Some(eid))
    {
        for child in node.descendants() {
            let Some(link) = child.node_attribute(aid) else {
                continue;
            };
            /* WHY: 自己参照と一段先の参照を文書順に解消し、循環を残さない。 */
            if link == node {
                return Some(child.id);
            }
            if let Some(nested) = link
                .descendants()
                .find(|nested| nested.node_attribute(aid) == Some(node))
            {
                return Some(nested.id);
            }
        }
    }

    None
}

/// Detects cases like:
///
/// ```xml
/// <filter id="filter1">
///   <feImage xlink:href="#rect1"/>
/// </filter>
/// <rect id="rect1" x="36" y="36" width="120" height="120" fill="green" filter="url(#filter1)"/>
/// ```
pub(super) fn fix_recursive_fe_image(doc: &mut Document) {
    let mut ids = Vec::new();
    for fe_node in doc
        .root()
        .descendants()
        .filter(|n| n.tag_name() == Some(EId::FeImage))
    {
        let Some(link) = fe_node.node_attribute(AId::Href) else {
            continue;
        };
        let Some(filter_uri) = link.attribute::<&str>(AId::Filter) else {
            continue;
        };
        let filter_id = fe_node.parent().unwrap().element_id();
        for func in svgtypes::FilterValueListParser::from(filter_uri).flatten() {
            if matches!(func, svgtypes::FilterValue::Url(url) if url == filter_id) {
                ids.push(link.id);
            }
        }
    }

    for id in ids {
        let idx = doc.get(id).attribute_id(AId::Filter).unwrap();
        doc.attrs[idx].value = roxmltree::StringStorage::Borrowed("none");
    }
}
