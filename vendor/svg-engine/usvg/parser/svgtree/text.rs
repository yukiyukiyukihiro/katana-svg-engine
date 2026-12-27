/* Copyright 2021 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

#![allow(clippy::comparison_chain)]

mod parser;
mod whitespace;
mod whitespace_pairs;

#[cfg(test)]
use super::{Document, NodeKind};
use whitespace::{TextEdge, XmlSpace, get_xmlspace, trim_node_edge, trim_text};
use whitespace_pairs::trim_text_nodes;

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../../src/svg_engine_svgtree_text_edge_tests.rs"
);

pub(super) use parser::parse_svg_text_element;
