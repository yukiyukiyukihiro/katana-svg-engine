/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::num::NonZeroU32;

use super::{AId, NodeKind};

#[derive(Clone, Copy, Debug)]
pub(crate) struct ShortRange {
    pub(super) start: u32,
    pub(super) end: u32,
}

impl ShortRange {
    #[inline]
    pub(super) fn new(start: u32, end: u32) -> Self {
        ShortRange { start, end }
    }

    #[inline]
    pub(super) fn to_urange(self) -> std::ops::Range<usize> {
        self.start as usize..self.end as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct NodeId(NonZeroU32);

impl NodeId {
    #[inline]
    pub(super) fn new(id: u32) -> Self {
        debug_assert!(id < u32::MAX);

        /* We are using `NonZeroU32` to reduce overhead of `Option<NodeId>`. */
        NodeId(NonZeroU32::new(id + 1).unwrap())
    }

    #[inline]
    pub(super) fn get(self) -> u32 {
        self.0.get() - 1
    }

    #[inline]
    pub(super) fn get_usize(self) -> usize {
        self.get() as usize
    }
}

impl From<usize> for NodeId {
    #[inline]
    fn from(id: usize) -> Self {
        /* We already checked that `id` is limited by u32::MAX. */
        debug_assert!(id <= u32::MAX as usize);
        NodeId::new(id as u32)
    }
}

pub(super) struct NodeData {
    pub(super) parent: Option<NodeId>,
    pub(super) next_sibling: Option<NodeId>,
    pub(super) children: Option<(NodeId, NodeId)>,
    pub(super) kind: NodeKind,
}

/// An attribute.
#[derive(Clone)]
pub struct Attribute<'input> {
    /// Attribute's name.
    pub name: AId,
    /// Attribute's value.
    pub value: roxmltree::StringStorage<'input>,
    /// Attribute's importance
    pub important: bool,
}

impl std::fmt::Debug for Attribute<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(
            f,
            "Attribute {{ name: {:?}, value: {}, important: {} }}",
            self.name, self.value, self.important
        )
    }
}

/// An SVG node.
#[derive(Clone, Copy)]
pub struct SvgNode<'a, 'input: 'a> {
    pub(super) id: NodeId,
    pub(super) doc: &'a super::Document<'input>,
    pub(super) d: &'a NodeData,
}

impl Eq for SvgNode<'_, '_> {}

impl PartialEq for SvgNode<'_, '_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && std::ptr::eq(self.doc, other.doc) && std::ptr::eq(self.d, other.d)
    }
}
