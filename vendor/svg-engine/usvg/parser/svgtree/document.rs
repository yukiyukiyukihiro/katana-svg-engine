/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::collections::HashMap;

use super::{NodeData, NodeId, SvgNode};

/// An SVG tree container.
///
/// Contains only element and text nodes.
/// Text nodes are present only inside the `text` element.
pub struct Document<'input> {
    pub(super) nodes: Vec<NodeData>,
    pub(super) attrs: Vec<super::Attribute<'input>>,
    pub(super) links: HashMap<String, NodeId>,
}

impl<'input> Document<'input> {
    /// Returns the root node.
    #[inline]
    pub fn root<'a>(&'a self) -> SvgNode<'a, 'input> {
        SvgNode {
            id: NodeId::new(0),
            d: &self.nodes[0],
            doc: self,
        }
    }

    /// Returns the root element.
    #[inline]
    pub fn root_element<'a>(&'a self) -> SvgNode<'a, 'input> {
        /* `unwrap` is safe, because `Document` is guarantee to have at least one element. */
        self.root().first_element_child().unwrap()
    }

    /// Returns an iterator over document's descendant nodes.
    ///
    /// Shorthand for `doc.root().descendants()`.
    #[inline]
    pub fn descendants<'a>(&'a self) -> super::Descendants<'a, 'input> {
        self.root().descendants()
    }

    /// Returns an element by ID.
    ///
    /// Unlike the [`Descendants`] iterator, this is just a HashMap lookup.
    /// Meaning it's way faster.
    #[inline]
    pub fn element_by_id<'a>(&'a self, id: &str) -> Option<SvgNode<'a, 'input>> {
        let node_id = self.links.get(id)?;
        Some(self.get(*node_id))
    }

    #[inline]
    pub(super) fn get<'a>(&'a self, id: NodeId) -> SvgNode<'a, 'input> {
        SvgNode {
            id,
            d: &self.nodes[id.get_usize()],
            doc: self,
        }
    }
}

macro_rules! writeln_indented {
    ($depth:expr, $f:expr, $fmt:expr) => {
        for _ in 0..$depth { write!($f, "    ")?; }
        writeln!($f, $fmt)?;
    };
    ($depth:expr, $f:expr, $fmt:expr, $($arg:tt)*) => {
        for _ in 0..$depth { write!($f, "    ")?; }
        writeln!($f, $fmt, $($arg)*)?;
    };
}

fn print_children(
    parent: SvgNode,
    depth: usize,
    f: &mut std::fmt::Formatter,
) -> Result<(), std::fmt::Error> {
    for child in parent.children() {
        if child.is_element() {
            writeln_indented!(depth, f, "Element {{");
            writeln_indented!(depth, f, "    tag_name: {:?}", child.tag_name());

            print_attributes(child, depth, f)?;
            if child.has_children() {
                writeln_indented!(depth, f, "    children: [");
                print_children(child, depth + 2, f)?;
                writeln_indented!(depth, f, "    ]");
            }

            writeln_indented!(depth, f, "}}");
        } else {
            writeln_indented!(depth, f, "{:?}", child);
        }
    }

    Ok(())
}

impl std::fmt::Debug for Document<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        if !self.root().has_children() {
            return write!(f, "Document []");
        }

        writeln!(f, "Document [")?;
        print_children(self.root(), 1, f)?;
        writeln!(f, "]")?;

        Ok(())
    }
}

fn print_attributes(child: SvgNode, depth: usize, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    if !child.attributes().is_empty() {
        writeln_indented!(depth + 1, f, "attributes: [");
        for attr in child.attributes() {
            writeln_indented!(depth + 2, f, "{:?}", attr);
        }
        writeln_indented!(depth + 1, f, "]");
    }

    Ok(())
}
