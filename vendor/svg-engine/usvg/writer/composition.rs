/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::filter_attrs::FilterAttributes;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::filter;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use xmlwriter::XmlWriter;

pub(super) fn write_filter_composite(
    composite: &filter::Composite,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeComposite);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &composite.input1);
    xml.write_filter_input(AId::In2, &composite.input2);
    xml.write_svg_attribute(
        AId::Operator,
        match composite.operator {
            filter::CompositeOperator::Over => "over",
            filter::CompositeOperator::In => "in",
            filter::CompositeOperator::Out => "out",
            filter::CompositeOperator::Atop => "atop",
            filter::CompositeOperator::Xor => "xor",
            filter::CompositeOperator::Lighter => "lighter",
            filter::CompositeOperator::Arithmetic { .. } => "arithmetic",
        },
    );

    if let filter::CompositeOperator::Arithmetic { k1, k2, k3, k4 } = composite.operator {
        xml.write_svg_attribute(AId::K1, &k1);
        xml.write_svg_attribute(AId::K2, &k2);
        xml.write_svg_attribute(AId::K3, &k3);
        xml.write_svg_attribute(AId::K4, &k4);
    }

    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}

pub(super) fn write_filter_merge(
    merge: &filter::Merge,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeMerge);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_svg_attribute(AId::Result, &fe.result);
    for input in &merge.inputs {
        xml.start_svg_element(EId::FeMergeNode);
        xml.write_filter_input(AId::In, input);
        xml.end_element();
    }

    xml.end_element();
}

pub(super) fn write_filter_tile(
    tile: &filter::Tile,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeTile);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &tile.input);
    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}

pub(super) fn write_filter_image(
    img: &filter::Image,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeImage);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    let child = img.first_child();
    let prefix = opt.id_prefix.as_deref().unwrap_or_default();
    xml.write_attribute_fmt("xlink:href", format_args!("#{}{}", prefix, child.id()));

    xml.write_svg_attribute(AId::Result, &fe.result);
    xml.end_element();
}
