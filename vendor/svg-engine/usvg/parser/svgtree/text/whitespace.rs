/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{AId, Document, NodeId, NodeKind};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum XmlSpace {
    Default,
    Preserve,
}

pub(super) fn get_xmlspace(doc: &Document, node_id: NodeId, default: XmlSpace) -> XmlSpace {
    match doc.get(node_id).attribute(AId::Space) {
        Some("preserve") => XmlSpace::Preserve,
        Some(_) => XmlSpace::Default,
        _ => default,
    }
}

pub(super) trait StrTrim {
    fn remove_first_space(&mut self);
    fn remove_last_space(&mut self);
}

impl StrTrim for String {
    fn remove_first_space(&mut self) {
        debug_assert_eq!(self.chars().next().unwrap(), ' ');
        self.drain(0..1);
    }

    fn remove_last_space(&mut self) {
        debug_assert_eq!(self.chars().next_back().unwrap(), ' ');
        self.pop();
    }
}

pub(super) enum TextEdge {
    First,
    Last,
}

pub(super) fn trim_node_edge(doc: &mut Document, id: NodeId, edge: TextEdge) {
    if let NodeKind::Text(ref mut text) = doc.nodes[id.get_usize()].kind {
        match edge {
            TextEdge::First => text.remove_first_space(),
            TextEdge::Last => text.remove_last_space(),
        }
    }
}

pub(super) fn trim_text(text: &str, space: XmlSpace) -> String {
    let mut s = String::with_capacity(text.len());

    let mut prev = '0';
    for c in text.chars() {
        /* WHY: XMLの改行・復帰・tabはSVG仕様に従いspaceへ変換する。 */
        let c = match c {
            '\r' | '\n' | '\t' => ' ',
            _ => c,
        };

        /* WHY: xml:spaceの既定値では連続spaceを1つへ縮約する。 */
        if space == XmlSpace::Default && c == ' ' && c == prev {
            continue;
        }

        prev = c;

        s.push(c);
    }

    s
}
