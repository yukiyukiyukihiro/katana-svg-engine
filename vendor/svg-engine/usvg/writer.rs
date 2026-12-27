/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod chunks;
mod color;
mod composition;
mod defaults;
mod definitions;
mod effects;
mod elements;
mod filter_attrs;
mod filters;
mod geometry;
mod groups;
mod layout;
mod light;
mod links;
mod numbers;
mod options;
mod paint;
mod path;
mod spans;
mod text;
mod text_path;
mod xml;

use crate::svg_engine::usvg::Tree;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use definitions::write_defs;
use elements::write_elements;
#[cfg(test)]
use filters::{
    write_basic_filter_primitive, write_effect_filter_primitive, write_geometry_filter_primitive,
};
use links::has_xlink;
pub use options::WriteOptions;
use text_path::has_text_paths;
use xml::XmlWriterExt;
use xmlwriter::XmlWriter;

impl Tree {
    /// Writes `usvg::Tree` back to SVG.
    pub fn to_string(&self, opt: &WriteOptions) -> String {
        convert(self, opt)
    }
}

fn convert(tree: &Tree, opt: &WriteOptions) -> String {
    let mut xml = XmlWriter::new(xmlwriter::Options {
        use_single_quote: opt.use_single_quote,
        indent: opt.indent,
        attributes_indent: opt.attributes_indent,
    });

    xml.start_svg_element(EId::Svg);
    xml.write_svg_attribute(AId::Width, &tree.size.width());
    xml.write_svg_attribute(AId::Height, &tree.size.height());
    xml.write_attribute("xmlns", "http://www.w3.org/2000/svg");
    if has_xlink(&tree.root) {
        xml.write_attribute("xmlns:xlink", "http://www.w3.org/1999/xlink");
    }

    let has_text_paths = has_text_paths(&tree.root);
    if tree.has_defs_nodes() || has_text_paths {
        write_defs(tree, opt, &mut xml, has_text_paths);
    }

    write_elements(&tree.root, false, opt, &mut xml);

    xml.end_document()
}

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../src/svg_engine_writer_dispatch_boundary_tests.rs"
);
