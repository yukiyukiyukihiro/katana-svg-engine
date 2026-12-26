/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::filter_attrs::FilterAttributes;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::filter;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use xmlwriter::XmlWriter;

pub(super) fn write_filter_component_transfer(
    transfer: &filter::ComponentTransfer,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeComponentTransfer);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &transfer.input);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_filter_transfer_function(EId::FeFuncR, &transfer.func_r);
    xml.write_filter_transfer_function(EId::FeFuncG, &transfer.func_g);
    xml.write_filter_transfer_function(EId::FeFuncB, &transfer.func_b);
    xml.write_filter_transfer_function(EId::FeFuncA, &transfer.func_a);

    xml.end_element();
}

pub(super) fn write_filter_color_matrix(
    matrix: &filter::ColorMatrix,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeColorMatrix);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &matrix.input);
    xml.write_svg_attribute(AId::Result, &fe.result);

    match matrix.kind {
        filter::ColorMatrixKind::Matrix(ref values) => {
            xml.write_svg_attribute(AId::Type, "matrix");
            xml.write_numbers(AId::Values, values);
        }
        filter::ColorMatrixKind::Saturate(value) => {
            xml.write_svg_attribute(AId::Type, "saturate");
            xml.write_svg_attribute(AId::Values, &value.get());
        }
        filter::ColorMatrixKind::HueRotate(angle) => {
            xml.write_svg_attribute(AId::Type, "hueRotate");
            xml.write_svg_attribute(AId::Values, &angle);
        }
        filter::ColorMatrixKind::LuminanceToAlpha => {
            xml.write_svg_attribute(AId::Type, "luminanceToAlpha");
        }
    }

    xml.end_element();
}

pub(super) fn write_filter_convolve_matrix(
    matrix: &filter::ConvolveMatrix,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeConvolveMatrix);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &matrix.input);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_attribute_fmt(
        AId::Order.to_str(),
        format_args!("{} {}", matrix.matrix.columns, matrix.matrix.rows),
    );
    xml.write_numbers(AId::KernelMatrix, &matrix.matrix.data);
    xml.write_svg_attribute(AId::Divisor, &matrix.divisor.get());
    xml.write_svg_attribute(AId::Bias, &matrix.bias);
    xml.write_svg_attribute(AId::TargetX, &matrix.matrix.target_x);
    xml.write_svg_attribute(AId::TargetY, &matrix.matrix.target_y);
    write_convolve_edge_and_alpha(matrix, xml);

    xml.end_element();
}

fn write_convolve_edge_and_alpha(matrix: &filter::ConvolveMatrix, xml: &mut XmlWriter) {
    xml.write_svg_attribute(
        AId::EdgeMode,
        match matrix.edge_mode {
            filter::EdgeMode::None => "none",
            filter::EdgeMode::Duplicate => "duplicate",
            filter::EdgeMode::Wrap => "wrap",
        },
    );
    xml.write_svg_attribute(
        AId::PreserveAlpha,
        if matrix.preserve_alpha {
            "true"
        } else {
            "false"
        },
    );
}
