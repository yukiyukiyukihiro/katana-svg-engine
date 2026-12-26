/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::groups::write_group_element;
use super::path::write_path;
use super::text::write_text_element;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{Group, Image, ImageRendering, Node, Transform};
use xmlwriter::XmlWriter;

pub(super) fn write_elements(
    parent: &Group,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    for n in &parent.children {
        write_element(n, is_clip_path, opt, xml);
    }
}

fn write_image_element(img: &Image, opt: &WriteOptions, xml: &mut XmlWriter) {
    xml.start_svg_element(EId::Image);
    if !img.id.is_empty() {
        xml.write_id_attribute(&img.id, opt);
    }
    xml.write_svg_attribute(AId::Width, &img.size().width());
    xml.write_svg_attribute(AId::Height, &img.size().height());
    xml.write_visibility(img.visible);
    write_image_rendering(img.rendering_mode, xml);
    xml.write_image_data(&img.kind);
    xml.end_element();
}

fn write_image_rendering(mode: ImageRendering, xml: &mut XmlWriter) {
    match mode {
        ImageRendering::OptimizeQuality => {}
        ImageRendering::OptimizeSpeed => {
            xml.write_svg_attribute(AId::ImageRendering, "optimizeSpeed");
        }
        ImageRendering::Smooth => {
            xml.write_attribute(AId::Style.to_str(), "image-rendering:smooth");
        }
        ImageRendering::HighQuality => {
            xml.write_attribute(AId::Style.to_str(), "image-rendering:high-quality");
        }
        ImageRendering::CrispEdges => {
            xml.write_attribute(AId::Style.to_str(), "image-rendering:crisp-edges");
        }
        ImageRendering::Pixelated => {
            xml.write_attribute(AId::Style.to_str(), "image-rendering:pixelated");
        }
    }
}

pub(super) fn write_element(
    node: &Node,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    match node {
        Node::Path(p) => {
            write_path(p, is_clip_path, Transform::default(), None, opt, xml);
        }
        Node::Image(img) => write_image_element(img, opt, xml),
        Node::Group(g) => {
            write_group_element(g, is_clip_path, opt, xml);
        }
        Node::Text(text) => write_text_element(text, is_clip_path, opt, xml),
    }
}
