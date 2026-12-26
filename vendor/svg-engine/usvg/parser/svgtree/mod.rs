/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

#[rustfmt::skip]
mod names;
mod parse;
mod text;

mod attribute_inheritance;
mod attribute_presentation;
mod document;
mod element_kinds;
mod from_value_basic;
mod from_value_blend;
mod from_value_paint;
mod node_attributes;
mod node_identity;
mod node_iterators;
mod node_model;
mod node_relationships;

pub use document::Document;
pub use names::{AId, EId};
pub use node_iterators::{Ancestors, Children, Descendants, HrefIter};
use node_iterators::{INLINE_HREF_VISITED_COUNT, Traverse};
use node_model::NodeData;
pub use node_model::{Attribute, SvgNode};
pub(crate) use node_model::{NodeId, ShortRange};

pub(crate) enum NodeKind {
    Root,
    Element {
        tag_name: EId,
        attributes: ShortRange,
    },
    Text(String),
}

/// A trait for parsing attribute values.
/* TODO: is there a way yo make it less ugly? Too many lifetimes. */
pub trait FromValue<'a, 'input: 'a>: Sized {
    /// Parses attribute values.
    ///
    /// When `None` is returned, the attribute value will be logged as a parsing failure.
    fn parse(node: SvgNode<'a, 'input>, aid: AId, value: &'a str) -> Option<Self>;
}

#[cfg(test)]
use crate::svg_engine::usvg::{ImageRendering, Opacity, ShapeRendering, TextRendering, Visibility};

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!("../../../../../src/svg_engine_svgtree_model_tests.rs");
