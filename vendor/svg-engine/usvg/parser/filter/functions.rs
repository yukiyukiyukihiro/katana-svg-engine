/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::converter;
use super::super::converter::SvgColorExt;
use super::super::svgtree::{AId, SvgNode};
use super::color_matrix::{
    convert_grayscale_function, convert_hue_rotate_function, convert_saturate_function,
    convert_sepia_function,
};
use super::transfer::{
    convert_brightness_function, convert_contrast_function, convert_invert_function,
    convert_opacity_function,
};
use crate::svg_engine::usvg::filter::{DropShadow, GaussianBlur, Input, Kind};
use strict_num::PositiveF32;
use svgtypes::Length;

pub(super) enum FilterOperation<'a> {
    Url(&'a str),
    Primitive(Kind),
}

pub(super) fn convert_filter_function<'a>(
    node: SvgNode,
    state: &converter::State,
    func: svgtypes::FilterValue<'a>,
) -> FilterOperation<'a> {
    let kind = match func {
        svgtypes::FilterValue::Blur(std_dev) => convert_blur_function(node, std_dev, state),
        svgtypes::FilterValue::DropShadow {
            color,
            dx,
            dy,
            std_dev,
        } => convert_drop_shadow_function(node, color, dx, dy, std_dev, state),
        svgtypes::FilterValue::Brightness(amount) => convert_brightness_function(amount),
        svgtypes::FilterValue::Contrast(amount) => convert_contrast_function(amount),
        svgtypes::FilterValue::Grayscale(amount) => convert_grayscale_function(amount),
        svgtypes::FilterValue::HueRotate(angle) => convert_hue_rotate_function(angle),
        svgtypes::FilterValue::Invert(amount) => convert_invert_function(amount),
        svgtypes::FilterValue::Opacity(amount) => convert_opacity_function(amount),
        svgtypes::FilterValue::Sepia(amount) => convert_sepia_function(amount),
        svgtypes::FilterValue::Saturate(amount) => convert_saturate_function(amount),
        svgtypes::FilterValue::Url(url) => return FilterOperation::Url(url),
    };
    FilterOperation::Primitive(kind)
}

#[inline(never)]
fn convert_blur_function(node: SvgNode, std_dev: Length, state: &converter::State) -> Kind {
    let std_dev = PositiveF32::new(super::super::units::convert_user_length(
        std_dev,
        node,
        AId::Dx,
        state,
    ))
    .unwrap_or(PositiveF32::ZERO);
    Kind::GaussianBlur(GaussianBlur {
        input: Input::SourceGraphic,
        std_dev_x: std_dev,
        std_dev_y: std_dev,
    })
}

#[inline(never)]
fn convert_drop_shadow_function(
    node: SvgNode,
    color: Option<svgtypes::Color>,
    dx: Length,
    dy: Length,
    std_dev: Length,
    state: &converter::State,
) -> Kind {
    let std_dev = PositiveF32::new(super::super::units::convert_user_length(
        std_dev,
        node,
        AId::Dx,
        state,
    ))
    .unwrap_or(PositiveF32::ZERO);

    let (color, opacity) = color
        .unwrap_or_else(|| {
            node.find_attribute(AId::Color)
                .unwrap_or_else(svgtypes::Color::black)
        })
        .split_alpha();

    Kind::DropShadow(DropShadow {
        input: Input::SourceGraphic,
        dx: super::super::units::convert_user_length(dx, node, AId::Dx, state),
        dy: super::super::units::convert_user_length(dy, node, AId::Dy, state),
        std_dev_x: std_dev,
        std_dev_y: std_dev,
        color,
        opacity,
    })
}
