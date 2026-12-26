/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::chunks::write_text_chunk;
use super::groups::write_group_element;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{Text, TextRendering, WritingMode};
use xmlwriter::XmlWriter;

pub(super) fn write_text_element(
    text: &Text,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    if opt.preserve_text {
        write_preserved_text(text, is_clip_path, opt, xml);
    } else {
        write_group_element(text.flattened(), is_clip_path, opt, xml);
    }
}

fn write_preserved_text(text: &Text, is_clip_path: bool, opt: &WriteOptions, xml: &mut XmlWriter) {
    xml.start_svg_element(EId::Text);
    write_text_attributes(text, opt, xml);
    xml.set_preserve_whitespaces(true);
    for chunk in &text.chunks {
        write_text_chunk(chunk, is_clip_path, opt, xml);
    }
    xml.end_element();
    xml.set_preserve_whitespaces(false);
}

fn write_text_attributes(text: &Text, opt: &WriteOptions, xml: &mut XmlWriter) {
    if !text.id.is_empty() {
        xml.write_id_attribute(&text.id, opt);
    }

    xml.write_attribute("xml:space", "preserve");

    write_text_modes(text, xml);

    if text.rotate.iter().any(|r| *r != 0.0) {
        xml.write_numbers(AId::Rotate, &text.rotate);
    }

    if text.dx.iter().any(|dx| *dx != 0.0) {
        xml.write_numbers(AId::Dx, &text.dx);
    }

    if text.dy.iter().any(|dy| *dy != 0.0) {
        xml.write_numbers(AId::Dy, &text.dy);
    }
}

fn write_text_modes(text: &Text, xml: &mut XmlWriter) {
    match text.writing_mode {
        WritingMode::LeftToRight => {}
        WritingMode::TopToBottom => xml.write_svg_attribute(AId::WritingMode, "tb"),
    }

    match text.rendering_mode {
        TextRendering::OptimizeSpeed => {
            xml.write_svg_attribute(AId::TextRendering, "optimizeSpeed");
        }
        TextRendering::GeometricPrecision => {
            xml.write_svg_attribute(AId::TextRendering, "geometricPrecision");
        }
        TextRendering::OptimizeLegibility => {}
    }
}
