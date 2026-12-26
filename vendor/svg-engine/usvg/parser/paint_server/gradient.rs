/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::reference::{find_gradient_with_stops, resolve_attr};
use super::stops::convert_stops;
use super::{ServerOrColor, convert_units, resolve_number};
use crate::svg_engine::usvg::parser::converter;
use crate::svg_engine::usvg::parser::svgtree::{AId, SvgNode};
use crate::svg_engine::usvg::tree::IsValidLength;
use crate::svg_engine::usvg::{
    BaseGradient, LinearGradient, NonEmptyString, Paint, RadialGradient, SpreadMethod, Stop, Units,
};
use std::sync::Arc;
use strict_num::PositiveF32;
use svgtypes::{Length, LengthUnit as Unit};

const RADIAL_DEFAULT_PERCENT: f64 = 50.0;

#[inline(never)]
pub(super) fn convert_linear(node: SvgNode, state: &converter::State) -> Option<ServerOrColor> {
    let id = NonEmptyString::new(node.element_id().to_string())?;

    let stops = convert_stops(find_gradient_with_stops(node)?);
    if let [stop] = stops.as_slice() {
        return Some(stop_to_color(stop));
    }

    let units = convert_units(node, AId::GradientUnits, Units::ObjectBoundingBox);
    let transform =
        resolve_attr(node, AId::GradientTransform).resolve_transform(AId::GradientTransform, state);

    let (x1, y1, x2, y2) = linear_gradient_coordinates(node, units, state);
    let gradient = LinearGradient {
        x1,
        y1,
        x2,
        y2,
        base: BaseGradient {
            id,
            units,
            transform,
            spread_method: convert_spread_method(node),
            stops,
        },
    };

    Some(ServerOrColor::Server(Paint::LinearGradient(Arc::new(
        gradient,
    ))))
}

fn linear_gradient_coordinates(
    node: SvgNode,
    units: Units,
    state: &converter::State,
) -> (f32, f32, f32, f32) {
    let x1 = resolve_number(node, AId::X1, units, state, Length::zero());
    let y1 = resolve_number(node, AId::Y1, units, state, Length::zero());
    let x2 = resolve_number(
        node,
        AId::X2,
        units,
        state,
        Length::new(100.0, Unit::Percent),
    );
    let y2 = resolve_number(node, AId::Y2, units, state, Length::zero());
    (x1, y1, x2, y2)
}

#[inline(never)]
pub(super) fn convert_radial(node: SvgNode, state: &converter::State) -> Option<ServerOrColor> {
    let id = NonEmptyString::new(node.element_id().to_string())?;

    let stops = convert_stops(find_gradient_with_stops(node)?);
    if let [stop] = stops.as_slice() {
        return Some(stop_to_color(stop));
    }

    let units = convert_units(node, AId::GradientUnits, Units::ObjectBoundingBox);
    let r = resolve_number(
        node,
        AId::R,
        units,
        state,
        Length::new(RADIAL_DEFAULT_PERCENT, Unit::Percent),
    );
    let fr = resolve_number(node, AId::Fr, units, state, Length::zero());

    /* WHY: 半径ゼロのグラデーションは最後の停止色で塗る。 */
    if !r.is_valid_length() {
        let stop = stops.last().unwrap();
        return Some(ServerOrColor::Color {
            color: stop.color,
            opacity: stop.opacity,
        });
    }

    Some(make_radial_gradient(node, state, id, stops, units, r, fr))
}

fn make_radial_gradient(
    node: SvgNode,
    state: &converter::State,
    id: NonEmptyString,
    stops: Vec<Stop>,
    units: Units,
    r: f32,
    fr: f32,
) -> ServerOrColor {
    let spread_method = convert_spread_method(node);
    let (cx, cy, fx, fy) = radial_gradient_coordinates(node, units, state);
    let transform =
        resolve_attr(node, AId::GradientTransform).resolve_transform(AId::GradientTransform, state);

    let gradient = RadialGradient {
        cx,
        cy,
        r: PositiveF32::new(r).unwrap(),
        fx,
        fy,
        fr: PositiveF32::new(fr).unwrap_or(PositiveF32::ZERO),
        base: BaseGradient {
            id,
            units,
            transform,
            spread_method,
            stops,
        },
    };

    ServerOrColor::Server(Paint::RadialGradient(Arc::new(gradient)))
}

fn radial_gradient_coordinates(
    node: SvgNode,
    units: Units,
    state: &converter::State,
) -> (f32, f32, f32, f32) {
    let cx = resolve_number(
        node,
        AId::Cx,
        units,
        state,
        Length::new(RADIAL_DEFAULT_PERCENT, Unit::Percent),
    );
    let cy = resolve_number(
        node,
        AId::Cy,
        units,
        state,
        Length::new(RADIAL_DEFAULT_PERCENT, Unit::Percent),
    );
    let fx = resolve_number(node, AId::Fx, units, state, Length::new_number(cx as f64));
    let fy = resolve_number(node, AId::Fy, units, state, Length::new_number(cy as f64));
    (cx, cy, fx, fy)
}

fn convert_spread_method(node: SvgNode) -> SpreadMethod {
    let node = resolve_attr(node, AId::SpreadMethod);
    node.attribute(AId::SpreadMethod).unwrap_or_default()
}

fn stop_to_color(stop: &Stop) -> ServerOrColor {
    ServerOrColor::Color {
        color: stop.color,
        opacity: stop.opacity,
    }
}
