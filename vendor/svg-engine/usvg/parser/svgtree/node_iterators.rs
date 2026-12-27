/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::collections::HashSet;

use super::{Document, NodeId, SvgNode};

/// An iterator over ancestor nodes.
#[derive(Clone, Debug)]
pub struct Ancestors<'a, 'input: 'a>(pub(super) Option<SvgNode<'a, 'input>>);

impl<'a, 'input: 'a> Iterator for Ancestors<'a, 'input> {
    type Item = SvgNode<'a, 'input>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.0.take();
        self.0 = node.as_ref().and_then(SvgNode::parent);
        node
    }
}

#[derive(Clone, Debug)]
pub struct Children<'a, 'input: 'a> {
    pub(super) front: Option<SvgNode<'a, 'input>>,
    pub(super) back: Option<SvgNode<'a, 'input>>,
}

impl<'a, 'input: 'a> Iterator for Children<'a, 'input> {
    type Item = SvgNode<'a, 'input>;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.front.take();
        if self.front == self.back {
            self.back = None;
        } else {
            self.front = node.as_ref().and_then(SvgNode::next_sibling);
        }
        node
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Edge<'a, 'input: 'a> {
    Open(SvgNode<'a, 'input>),
    Close(SvgNode<'a, 'input>),
}

#[derive(Clone, Debug)]
pub(super) struct Traverse<'a, 'input: 'a> {
    pub(super) root: SvgNode<'a, 'input>,
    pub(super) edge: Option<Edge<'a, 'input>>,
}

impl<'a, 'input: 'a> Iterator for Traverse<'a, 'input> {
    type Item = Edge<'a, 'input>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.edge {
            Some(Edge::Open(node)) => {
                self.edge = Some(match node.first_child() {
                    Some(first_child) => Edge::Open(first_child),
                    None => Edge::Close(node),
                });
            }
            Some(Edge::Close(node)) => {
                if node == self.root {
                    self.edge = None;
                } else if let Some(next_sibling) = node.next_sibling() {
                    self.edge = Some(Edge::Open(next_sibling));
                } else {
                    self.edge = node.parent().map(Edge::Close);
                }
            }
            None => {
                self.edge = Some(Edge::Open(self.root));
            }
        }

        self.edge
    }
}

/// An iterator over this node and its descendants.
#[derive(Clone, Debug)]
pub struct Descendants<'a, 'input: 'a>(pub(super) Traverse<'a, 'input>);

impl<'a, 'input: 'a> Iterator for Descendants<'a, 'input> {
    type Item = SvgNode<'a, 'input>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        for edge in &mut self.0 {
            if let Edge::Open(node) = edge {
                return Some(node);
            }
        }

        None
    }
}

/// An iterator over `xlink:href` references.
#[derive(Clone, Debug)]
pub struct HrefIter<'a, 'input: 'a> {
    pub(super) doc: &'a Document<'input>,
    pub(super) origin: NodeId,
    pub(super) curr: NodeId,
    pub(super) is_first: bool,
    pub(super) is_finished: bool,
    pub(super) visited_inline: [Option<NodeId>; INLINE_HREF_VISITED_COUNT],
    pub(super) visited_inline_len: usize,
    pub(super) visited_overflow: Option<HashSet<NodeId>>,
}

/* WHY: 普通の短い参照で確保せず、長い参照だけ標準集合へ移す。 */
pub(super) const INLINE_HREF_VISITED_COUNT: usize = 4;

impl HrefIter<'_, '_> {
    fn has_visited(&self, id: NodeId) -> bool {
        if let Some(visited) = &self.visited_overflow {
            return visited.contains(&id);
        }
        self.visited_inline[..self.visited_inline_len].contains(&Some(id))
    }

    fn remember(&mut self, id: NodeId) {
        if let Some(visited) = &mut self.visited_overflow {
            visited.insert(id);
        } else if self.visited_inline_len < INLINE_HREF_VISITED_COUNT {
            self.visited_inline[self.visited_inline_len] = Some(id);
            self.visited_inline_len += 1;
        } else {
            let mut visited = HashSet::with_capacity(INLINE_HREF_VISITED_COUNT + 1);
            visited.extend(self.visited_inline.iter().flatten().copied());
            visited.insert(id);
            self.visited_overflow = Some(visited);
        }
    }
}

impl<'a, 'input: 'a> Iterator for HrefIter<'a, 'input> {
    type Item = SvgNode<'a, 'input>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_finished {
            return None;
        }

        if self.is_first {
            self.is_first = false;
            return Some(self.doc.get(self.curr));
        }

        if let Some(link) = self.doc.get(self.curr).node_attribute(super::AId::Href) {
            let id = link.id();
            if id == self.curr || id == self.origin || self.has_visited(id) {
                log::warn!(
                    "Element '#{}' cannot reference itself or form a cycle via 'xlink:href'.",
                    self.doc.get(self.origin).element_id()
                );
                self.is_finished = true;
                return None;
            }

            self.remember(id);
            self.curr = id;
            Some(self.doc.get(self.curr))
        } else {
            None
        }
    }
}
