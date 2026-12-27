/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::color::{
    write_filter_color_matrix, write_filter_component_transfer, write_filter_convolve_matrix,
};
use super::composition::{
    write_filter_composite, write_filter_image, write_filter_merge, write_filter_tile,
};
use super::effects::{
    write_filter_blend, write_filter_drop_shadow, write_filter_flood, write_filter_gaussian_blur,
    write_filter_offset,
};
use super::elements::write_element;
use super::geometry::{
    write_filter_displacement_map, write_filter_morphology, write_filter_turbulence,
};
use super::light::{write_filter_diffuse_lighting, write_filter_specular_lighting};
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{Tree, Units, filter};
use xmlwriter::XmlWriter;

pub(super) fn write_filters(tree: &Tree, opt: &WriteOptions, xml: &mut XmlWriter) {
    let mut written_fe_image_nodes: Vec<String> = Vec::new();
    for filter in tree.filters() {
        write_filter_images(filter, &mut written_fe_image_nodes, opt, xml);

        xml.start_svg_element(EId::Filter);
        xml.write_id_attribute(filter.id(), opt);
        xml.write_rect_attrs(filter.rect);
        xml.write_units(
            AId::FilterUnits,
            Units::UserSpaceOnUse,
            Units::ObjectBoundingBox,
        );

        for fe in &filter.primitives {
            write_filter_primitive(fe, filter, opt, xml);
        }

        xml.end_element();
    }
}

fn write_filter_images(
    filter: &filter::Filter,
    written: &mut Vec<String>,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    for fe in &filter.primitives {
        if let filter::Kind::Image(ref img) = fe.kind {
            let child = img.first_child();
            if !written.iter().any(|id| id == child.id()) {
                write_element(child, false, opt, xml);
                written.push(child.id().to_string());
            }
        }
    }
}

fn write_filter_primitive(
    fe: &filter::Primitive,
    filter: &filter::Filter,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    match fe.kind {
        filter::Kind::DropShadow(_)
        | filter::Kind::GaussianBlur(_)
        | filter::Kind::Offset(_)
        | filter::Kind::Blend(_)
        | filter::Kind::Flood(_)
        | filter::Kind::Composite(_) => write_basic_filter_primitive(fe, filter, xml),
        filter::Kind::Merge(_)
        | filter::Kind::Tile(_)
        | filter::Kind::Image(_)
        | filter::Kind::ComponentTransfer(_)
        | filter::Kind::ColorMatrix(_)
        | filter::Kind::ConvolveMatrix(_) => write_geometry_filter_primitive(fe, filter, opt, xml),
        filter::Kind::Morphology(_)
        | filter::Kind::DisplacementMap(_)
        | filter::Kind::Turbulence(_)
        | filter::Kind::DiffuseLighting(_)
        | filter::Kind::SpecularLighting(_) => write_effect_filter_primitive(fe, filter, xml),
    }
}

pub(super) fn write_basic_filter_primitive(
    fe: &filter::Primitive,
    filter: &filter::Filter,
    xml: &mut XmlWriter,
) {
    match fe.kind {
        filter::Kind::DropShadow(ref shadow) => write_filter_drop_shadow(shadow, filter, fe, xml),
        filter::Kind::GaussianBlur(ref blur) => write_filter_gaussian_blur(blur, filter, fe, xml),
        filter::Kind::Offset(ref offset) => write_filter_offset(offset, filter, fe, xml),
        filter::Kind::Blend(ref blend) => write_filter_blend(blend, filter, fe, xml),
        filter::Kind::Flood(ref flood) => write_filter_flood(flood, filter, fe, xml),
        filter::Kind::Composite(ref composite) => {
            write_filter_composite(composite, filter, fe, xml)
        }
        _ => unreachable!(),
    }
}

pub(super) fn write_geometry_filter_primitive(
    fe: &filter::Primitive,
    filter: &filter::Filter,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    match fe.kind {
        filter::Kind::Merge(ref merge) => write_filter_merge(merge, filter, fe, xml),
        filter::Kind::Tile(ref tile) => write_filter_tile(tile, filter, fe, xml),
        filter::Kind::Image(ref img) => write_filter_image(img, filter, fe, opt, xml),
        filter::Kind::ComponentTransfer(ref transfer) => {
            write_filter_component_transfer(transfer, filter, fe, xml)
        }
        filter::Kind::ColorMatrix(ref matrix) => write_filter_color_matrix(matrix, filter, fe, xml),
        filter::Kind::ConvolveMatrix(ref matrix) => {
            write_filter_convolve_matrix(matrix, filter, fe, xml)
        }
        _ => unreachable!(),
    }
}

pub(super) fn write_effect_filter_primitive(
    fe: &filter::Primitive,
    filter: &filter::Filter,
    xml: &mut XmlWriter,
) {
    match fe.kind {
        filter::Kind::Morphology(ref morphology) => {
            write_filter_morphology(morphology, filter, fe, xml)
        }
        filter::Kind::DisplacementMap(ref map) => {
            write_filter_displacement_map(map, filter, fe, xml)
        }
        filter::Kind::Turbulence(ref turbulence) => {
            write_filter_turbulence(turbulence, filter, fe, xml)
        }
        filter::Kind::DiffuseLighting(ref light) => {
            write_filter_diffuse_lighting(light, filter, fe, xml)
        }
        filter::Kind::SpecularLighting(ref light) => {
            write_filter_specular_lighting(light, filter, fe, xml)
        }
        _ => unreachable!(),
    }
}
