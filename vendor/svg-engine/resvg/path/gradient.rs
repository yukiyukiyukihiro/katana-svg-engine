/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

pub(super) fn convert_linear_gradient(
    gradient: &crate::svg_engine::usvg::LinearGradient,
    opacity: crate::svg_engine::usvg::Opacity,
) -> Option<tiny_skia::Shader<'_>> {
    let (mode, points) = convert_base_gradient(gradient, opacity)?;
    let shader = tiny_skia::LinearGradient::new(
        (gradient.x1(), gradient.y1()).into(),
        (gradient.x2(), gradient.y2()).into(),
        points,
        mode,
        gradient.transform(),
    )?;
    Some(shader)
}

pub(super) fn convert_radial_gradient(
    gradient: &crate::svg_engine::usvg::RadialGradient,
    opacity: crate::svg_engine::usvg::Opacity,
) -> Option<tiny_skia::Shader<'_>> {
    let (mode, points) = convert_base_gradient(gradient, opacity)?;
    let shader = tiny_skia::RadialGradient::new(
        (gradient.fx(), gradient.fy()).into(),
        gradient.fr().get(),
        (gradient.cx(), gradient.cy()).into(),
        gradient.r().get(),
        points,
        mode,
        gradient.transform(),
    )?;
    Some(shader)
}

fn convert_base_gradient(
    gradient: &crate::svg_engine::usvg::BaseGradient,
    opacity: crate::svg_engine::usvg::Opacity,
) -> Option<(tiny_skia::SpreadMode, Vec<tiny_skia::GradientStop>)> {
    let mode = match gradient.spread_method() {
        crate::svg_engine::usvg::SpreadMethod::Pad => tiny_skia::SpreadMode::Pad,
        crate::svg_engine::usvg::SpreadMethod::Reflect => tiny_skia::SpreadMode::Reflect,
        crate::svg_engine::usvg::SpreadMethod::Repeat => tiny_skia::SpreadMode::Repeat,
    };

    let mut points = Vec::with_capacity(gradient.stops().len());
    for stop in gradient.stops() {
        let alpha = stop.opacity() * opacity;
        let color = tiny_skia::Color::from_rgba8(
            stop.color().red,
            stop.color().green,
            stop.color().blue,
            alpha.to_u8(),
        );
        points.push(tiny_skia::GradientStop::new(stop.offset().get(), color));
    }

    Some((mode, points))
}
