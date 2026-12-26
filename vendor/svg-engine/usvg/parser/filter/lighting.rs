/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::converter::SvgColorExt;
use super::super::svgtree::{AId, EId, SvgNode};
use super::input::resolve_input;
use crate::svg_engine::usvg::Color;
use crate::svg_engine::usvg::filter::{
    DiffuseLighting, DistantLight, Kind, LightSource, PointLight, Primitive, SpecularLighting,
    SpotLight,
};
use std::str::FromStr;
use strict_num::PositiveF32;

const MAX_SPECULAR_EXPONENT: f32 = 128.0;

pub(super) fn convert_diffuse_lighting(fe: SvgNode, primitives: &[Primitive]) -> Option<Kind> {
    let light_source = convert_light_source(fe)?;
    Some(Kind::DiffuseLighting(DiffuseLighting {
        input: resolve_input(fe, AId::In, primitives),
        surface_scale: fe.attribute(AId::SurfaceScale).unwrap_or(1.0),
        diffuse_constant: fe.attribute(AId::DiffuseConstant).unwrap_or(1.0),
        lighting_color: convert_lighting_color(fe),
        light_source,
    }))
}

pub(super) fn convert_specular_lighting(fe: SvgNode, primitives: &[Primitive]) -> Option<Kind> {
    let light_source = convert_light_source(fe)?;

    let specular_exponent = fe.attribute(AId::SpecularExponent).unwrap_or(1.0);
    if !(1.0..=MAX_SPECULAR_EXPONENT).contains(&specular_exponent) {
        /* WHY: 指数が範囲外の場合はプリミティブ全体を無視する。 */
        return None;
    }

    let specular_exponent =
        crate::svg_engine::usvg::f32_bound(1.0, specular_exponent, MAX_SPECULAR_EXPONENT);

    Some(Kind::SpecularLighting(SpecularLighting {
        input: resolve_input(fe, AId::In, primitives),
        surface_scale: fe.attribute(AId::SurfaceScale).unwrap_or(1.0),
        specular_constant: fe.attribute(AId::SpecularConstant).unwrap_or(1.0),
        specular_exponent,
        lighting_color: convert_lighting_color(fe),
        light_source,
    }))
}

#[inline(never)]
fn convert_lighting_color(node: SvgNode) -> Color {
    /* WHY: 照明色はアルファを反映しない。 */
    match node.attribute(AId::LightingColor) {
        Some("currentColor") => {
            node.find_attribute(AId::Color)
                /* WHY: currentColor が未指定の場合の既定色は黒。 */
                .unwrap_or(svgtypes::Color::black())
                .split_alpha()
                .0
        }
        Some(value) => {
            let Ok(color) = svgtypes::Color::from_str(value) else {
                log::warn!("Failed to parse lighting-color value: '{}'.", value);
                return Color::white();
            };
            color.split_alpha().0
        }
        _ => Color::white(),
    }
}

#[inline(never)]
pub(super) fn convert_light_source(parent: SvgNode) -> Option<LightSource> {
    parent.children().find_map(|child| match child.tag_name() {
        Some(EId::FeDistantLight) => Some(LightSource::DistantLight(DistantLight {
            azimuth: child.attribute(AId::Azimuth).unwrap_or(0.0),
            elevation: child.attribute(AId::Elevation).unwrap_or(0.0),
        })),
        Some(EId::FePointLight) => Some(LightSource::PointLight(PointLight {
            x: child.attribute(AId::X).unwrap_or(0.0),
            y: child.attribute(AId::Y).unwrap_or(0.0),
            z: child.attribute(AId::Z).unwrap_or(0.0),
        })),
        Some(EId::FeSpotLight) => Some(convert_spot_light(child)),
        _ => None,
    })
}

fn convert_spot_light(child: SvgNode) -> LightSource {
    let specular_exponent = child.attribute(AId::SpecularExponent).unwrap_or(1.0);
    let specular_exponent =
        PositiveF32::new(specular_exponent).unwrap_or_else(|| PositiveF32::new(1.0).unwrap());
    LightSource::SpotLight(SpotLight {
        x: child.attribute(AId::X).unwrap_or(0.0),
        y: child.attribute(AId::Y).unwrap_or(0.0),
        z: child.attribute(AId::Z).unwrap_or(0.0),
        points_at_x: child.attribute(AId::PointsAtX).unwrap_or(0.0),
        points_at_y: child.attribute(AId::PointsAtY).unwrap_or(0.0),
        points_at_z: child.attribute(AId::PointsAtZ).unwrap_or(0.0),
        specular_exponent,
        limiting_cone_angle: child.attribute(AId::LimitingConeAngle),
    })
}
