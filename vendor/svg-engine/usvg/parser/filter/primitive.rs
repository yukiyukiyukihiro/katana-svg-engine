/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{EId, SvgNode};
use super::children::FilterChildContext;
use super::color::{convert_blend, convert_color_matrix, convert_component_transfer};
use super::composite::{convert_composite, convert_convolve_matrix};
use super::effects::{
    convert_displacement_map, convert_drop_shadow, convert_flood, convert_gaussian_blur,
};
use super::image::convert_image;
use super::input::create_dummy_primitive;
use super::lighting::{convert_diffuse_lighting, convert_specular_lighting};
use super::spatial::{
    convert_merge, convert_morphology, convert_offset, convert_tile, convert_turbulence,
};
use crate::svg_engine::usvg::NonZeroRect;
use crate::svg_engine::usvg::filter::{Kind, Primitive};

pub(super) fn convert_filter_child(
    child: SvgNode,
    tag_name: EId,
    filter_subregion: NonZeroRect,
    context: &mut FilterChildContext,
    primitives: &[Primitive],
) -> Option<Kind> {
    Some(match tag_name {
        EId::FeDropShadow => convert_drop_shadow(child, context.scale, primitives),
        EId::FeGaussianBlur => convert_gaussian_blur(child, context.scale, primitives),
        EId::FeOffset => convert_offset(child, context.scale, primitives),
        EId::FeBlend => convert_blend(child, primitives),
        EId::FeFlood => convert_flood(child),
        EId::FeComposite => convert_composite(child, primitives),
        EId::FeMerge => convert_merge(child, primitives),
        EId::FeTile => convert_tile(child, primitives),
        EId::FeImage => convert_image(child, filter_subregion, context.state, context.cache),
        EId::FeComponentTransfer => convert_component_transfer(child, primitives),
        EId::FeColorMatrix => convert_color_matrix(child, primitives),
        EId::FeConvolveMatrix => {
            convert_convolve_matrix(child, primitives).unwrap_or_else(create_dummy_primitive)
        }
        EId::FeMorphology => convert_morphology(child, context.scale, primitives),
        EId::FeDisplacementMap => convert_displacement_map(child, context.scale, primitives),
        EId::FeTurbulence => convert_turbulence(child),
        EId::FeDiffuseLighting | EId::FeSpecularLighting => {
            convert_lighting_child(child, tag_name, primitives)
        }
        tag_name => {
            log::warn!("'{}' is not a valid filter primitive. Skipped.", tag_name);
            return None;
        }
    })
}

pub(super) fn convert_lighting_child(
    child: SvgNode,
    tag_name: EId,
    primitives: &[Primitive],
) -> Kind {
    match tag_name {
        EId::FeDiffuseLighting => convert_diffuse_lighting(child, primitives),
        EId::FeSpecularLighting => convert_specular_lighting(child, primitives),
        _ => None,
    }
    .unwrap_or_else(create_dummy_primitive)
}
