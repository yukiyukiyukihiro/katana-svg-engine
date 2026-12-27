/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::filter_attrs::FilterAttributes;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::filter;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use xmlwriter::XmlWriter;

pub(super) fn write_filter_drop_shadow(
    shadow: &filter::DropShadow,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeDropShadow);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &shadow.input);
    xml.write_attribute_fmt(
        AId::StdDeviation.to_str(),
        format_args!("{} {}", shadow.std_dev_x.get(), shadow.std_dev_y.get()),
    );
    xml.write_svg_attribute(AId::Dx, &shadow.dx);
    xml.write_svg_attribute(AId::Dy, &shadow.dy);
    xml.write_color(AId::FloodColor, shadow.color);
    xml.write_svg_attribute(AId::FloodOpacity, &shadow.opacity.get());
    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}

pub(super) fn write_filter_gaussian_blur(
    blur: &filter::GaussianBlur,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeGaussianBlur);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &blur.input);
    xml.write_attribute_fmt(
        AId::StdDeviation.to_str(),
        format_args!("{} {}", blur.std_dev_x.get(), blur.std_dev_y.get()),
    );
    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}

pub(super) fn write_filter_offset(
    offset: &filter::Offset,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeOffset);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &offset.input);
    xml.write_svg_attribute(AId::Dx, &offset.dx);
    xml.write_svg_attribute(AId::Dy, &offset.dy);
    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}

pub(super) fn write_filter_blend(
    blend: &filter::Blend,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeBlend);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &blend.input1);
    xml.write_filter_input(AId::In2, &blend.input2);
    xml.write_svg_attribute(AId::Mode, &blend.mode.to_string());
    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}

pub(super) fn write_filter_flood(
    flood: &filter::Flood,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeFlood);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_color(AId::FloodColor, flood.color);
    xml.write_svg_attribute(AId::FloodOpacity, &flood.opacity.get());
    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}
