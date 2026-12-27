/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{Document, NodeId, NodeKind, SvgNode};
use super::whitespace::StrTrim;
use super::{TextEdge, XmlSpace, get_xmlspace, trim_node_edge};

const TEXT_PAIR_CHAR_COUNT: usize = 4;

/// Prepares text nodes according to the spec: https://www.w3.org/TR/SVG11/text.html#WhiteSpace
///
/// This function handles:
/// - 'xml:space' processing
/// - tabs and newlines removing/replacing
/// - spaces trimming
pub(super) fn trim_text_nodes(text_elem_id: NodeId, xmlspace: XmlSpace, doc: &mut Document) {
    let mut nodes = Vec::new();
    collect_text_nodes(doc.get(text_elem_id), 0, &mut nodes);
    if nodes.len() == 1 {
        trim_single_text_node(nodes[0].0, xmlspace, doc);
    } else if nodes.len() > 1 {
        trim_text_pairs(&nodes, xmlspace, doc);
    }
}

fn trim_single_text_node(node_id: NodeId, xmlspace: XmlSpace, doc: &mut Document) {
    if xmlspace == XmlSpace::Default
        && let NodeKind::Text(ref mut text) = doc.nodes[node_id.get_usize()].kind
    {
        if text.starts_with(' ') {
            text.remove_first_space();
        }
        if text.ends_with(' ') {
            text.remove_last_space();
        }
    }
}

struct TextPair {
    first: NodeId,
    second: NodeId,
    first_depth: usize,
    second_depth: usize,
    first_space: XmlSpace,
    second_space: XmlSpace,
    chars: [Option<u8>; TEXT_PAIR_CHAR_COUNT],
    is_first: bool,
    is_last: bool,
}

fn trim_text_pairs(nodes: &[(NodeId, usize)], xmlspace: XmlSpace, doc: &mut Document) {
    let mut last_non_empty: Option<NodeId> = None;
    for i in 0..nodes.len() - 1 {
        let pair = text_pair(nodes, i, last_non_empty, xmlspace, doc);
        trim_pair_boundary(&pair, doc);
        trim_pair_edges(&pair, doc);
        trim_pair_empty_tail(&pair, doc);
        if !doc.get(pair.first).text().trim().is_empty() {
            last_non_empty = Some(pair.first);
        }
    }
}

fn text_pair(
    nodes: &[(NodeId, usize)],
    i: usize,
    last_non_empty: Option<NodeId>,
    xmlspace: XmlSpace,
    doc: &Document,
) -> TextPair {
    let (mut first, first_depth) = nodes[i];
    let (second, second_depth) = nodes[i + 1];
    if doc.get(first).text().is_empty() {
        if let Some(n) = last_non_empty {
            first = n;
        }
    }
    let first_space = get_xmlspace(doc, doc.get(first).parent().unwrap().id, xmlspace);
    let second_space = get_xmlspace(doc, doc.get(second).parent().unwrap().id, xmlspace);
    let chars = text_pair_characters(doc, first, second);
    TextPair {
        first,
        second,
        first_depth,
        second_depth,
        first_space,
        second_space,
        chars,
        is_first: i == 0,
        is_last: i == nodes.len() - 2,
    }
}

fn text_pair_characters(
    doc: &Document,
    first: NodeId,
    second: NodeId,
) -> [Option<u8>; TEXT_PAIR_CHAR_COUNT] {
    let text1 = doc.get(first).text();
    let text2 = doc.get(second).text();
    let bytes1 = text1.as_bytes();
    let bytes2 = text2.as_bytes();
    [
        bytes1.first().cloned(),
        bytes1.last().cloned(),
        bytes2.first().cloned(),
        bytes2.last().cloned(),
    ]
}

fn trim_pair_boundary(pair: &TextPair, doc: &mut Document) {
    let [_, c2, c3, _] = pair.chars;
    if pair.first_depth < pair.second_depth {
        if c3 == Some(b' ') && pair.second_space == XmlSpace::Default {
            trim_node_edge(doc, pair.second, TextEdge::First);
        }
        return;
    }
    if c2 != Some(b' ') || c2 != c3 || pair.second_space != XmlSpace::Default {
        return;
    }
    match pair.first_space {
        XmlSpace::Default => trim_node_edge(doc, pair.first, TextEdge::Last),
        XmlSpace::Preserve => trim_node_edge(doc, pair.second, TextEdge::First),
    }
}

fn trim_pair_edges(pair: &TextPair, doc: &mut Document) {
    let [c1, _, _, c4] = pair.chars;
    if pair.is_first
        && c1 == Some(b' ')
        && pair.first_space == XmlSpace::Default
        && !doc.get(pair.first).text().is_empty()
    {
        trim_node_edge(doc, pair.first, TextEdge::First);
    } else if pair.is_last
        && c4 == Some(b' ')
        && !doc.get(pair.second).text().is_empty()
        && pair.second_space == XmlSpace::Default
    {
        trim_node_edge(doc, pair.second, TextEdge::Last);
    }
}

fn trim_pair_empty_tail(pair: &TextPair, doc: &mut Document) {
    let [_, c2, _, _] = pair.chars;
    if pair.is_last
        && c2 == Some(b' ')
        && !doc.get(pair.first).text().is_empty()
        && doc.get(pair.second).text().is_empty()
        && doc.get(pair.first).text().ends_with(' ')
    {
        trim_node_edge(doc, pair.first, TextEdge::Last);
    }
}

fn collect_text_nodes(parent: SvgNode, depth: usize, nodes: &mut Vec<(NodeId, usize)>) {
    for child in parent.children() {
        if child.is_text() {
            nodes.push((child.id, depth));
        } else {
            /* WHY: 要素の子にはRoot nodeが現れないため、子孫を再帰的に収集する。 */
            collect_text_nodes(child, depth + 1, nodes);
        }
    }
}
