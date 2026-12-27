/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::filter_attrs::FilterAttributes;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::filter;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use xmlwriter::XmlWriter;

pub(super) fn write_filter_diffuse_lighting(
    light: &filter::DiffuseLighting,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeDiffuseLighting);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &light.input);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_svg_attribute(AId::SurfaceScale, &light.surface_scale);
    xml.write_svg_attribute(AId::DiffuseConstant, &light.diffuse_constant);
    xml.write_color(AId::LightingColor, light.lighting_color);
    write_light_source(&light.light_source, xml);

    xml.end_element();
}

pub(super) fn write_filter_specular_lighting(
    light: &filter::SpecularLighting,
    filter: &filter::Filter,
    fe: &filter::Primitive,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::FeSpecularLighting);
    xml.write_filter_primitive_attrs(filter.rect(), fe);
    xml.write_filter_input(AId::In, &light.input);
    xml.write_svg_attribute(AId::Result, &fe.result);

    xml.write_svg_attribute(AId::SurfaceScale, &light.surface_scale);
    xml.write_svg_attribute(AId::SpecularConstant, &light.specular_constant);
    xml.write_svg_attribute(AId::SpecularExponent, &light.specular_exponent);
    xml.write_color(AId::LightingColor, light.lighting_color);
    write_light_source(&light.light_source, xml);

    xml.end_element();
}

fn write_light_source(light: &filter::LightSource, xml: &mut XmlWriter) {
    match light {
        filter::LightSource::DistantLight(light) => {
            xml.start_svg_element(EId::FeDistantLight);
            xml.write_svg_attribute(AId::Azimuth, &light.azimuth);
            xml.write_svg_attribute(AId::Elevation, &light.elevation);
        }
        filter::LightSource::PointLight(light) => {
            xml.start_svg_element(EId::FePointLight);
            xml.write_svg_attribute(AId::X, &light.x);
            xml.write_svg_attribute(AId::Y, &light.y);
            xml.write_svg_attribute(AId::Z, &light.z);
        }
        filter::LightSource::SpotLight(light) => {
            xml.start_svg_element(EId::FeSpotLight);
            xml.write_svg_attribute(AId::X, &light.x);
            xml.write_svg_attribute(AId::Y, &light.y);
            xml.write_svg_attribute(AId::Z, &light.z);
            xml.write_svg_attribute(AId::PointsAtX, &light.points_at_x);
            xml.write_svg_attribute(AId::PointsAtY, &light.points_at_y);
            xml.write_svg_attribute(AId::PointsAtZ, &light.points_at_z);
            xml.write_svg_attribute(AId::SpecularExponent, &light.specular_exponent);
            if let Some(n) = light.limiting_cone_angle {
                xml.write_svg_attribute(AId::LimitingConeAngle, &n);
            }
        }
    }

    xml.end_element();
}
