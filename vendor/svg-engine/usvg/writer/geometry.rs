/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::filter_attrs::FilterAttributes;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::filter;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use xmlwriter::XmlWriter;

pub(super) fn write_filter_morphology(
    morphology: &filter::Morphology,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeMorphology);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &morphology.input);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_svg_attribute(
        AId::Operator,
        match morphology.operator {
            filter::MorphologyOperator::Erode => "erode",
            filter::MorphologyOperator::Dilate => "dilate",
        },
    );
    xml.write_attribute_fmt(
        AId::Radius.to_str(),
        format_args!(
            "{} {}",
            morphology.radius_x.get(),
            morphology.radius_y.get()
        ),
    );

    xml.end_element();
}

pub(super) fn write_filter_displacement_map(
    map: &filter::DisplacementMap,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeDisplacementMap);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &map.input1);
    xml.write_filter_input(AId::In2, &map.input2);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_svg_attribute(AId::Scale, &map.scale);

    let mut write_channel = |c, aid| {
        xml.write_svg_attribute(
            aid,
            match c {
                filter::ColorChannel::R => "R",
                filter::ColorChannel::G => "G",
                filter::ColorChannel::B => "B",
                filter::ColorChannel::A => "A",
            },
        );
    };
    write_channel(map.x_channel_selector, AId::XChannelSelector);
    write_channel(map.y_channel_selector, AId::YChannelSelector);

    xml.end_element();
}

pub(super) fn write_filter_turbulence(
    turbulence: &filter::Turbulence,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeTurbulence);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_attribute_fmt(
        AId::BaseFrequency.to_str(),
        format_args!(
            "{} {}",
            turbulence.base_frequency_x.get(),
            turbulence.base_frequency_y.get()
        ),
    );
    xml.write_svg_attribute(AId::NumOctaves, &turbulence.num_octaves);
    xml.write_svg_attribute(AId::Seed, &turbulence.seed);
    write_turbulence_options(turbulence, xml);

    xml.end_element();
}

fn write_turbulence_options(turbulence: &filter::Turbulence, xml: &mut XmlWriter) {
    xml.write_svg_attribute(
        AId::StitchTiles,
        match turbulence.stitch_tiles {
            true => "stitch",
            false => "noStitch",
        },
    );
    xml.write_svg_attribute(
        AId::Type,
        match turbulence.kind {
            filter::TurbulenceKind::FractalNoise => "fractalNoise",
            filter::TurbulenceKind::Turbulence => "turbulence",
        },
    );
}
