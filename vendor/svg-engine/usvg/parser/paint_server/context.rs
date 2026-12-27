/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use crate::svg_engine::usvg::parser::converter::Cache;
use crate::svg_engine::usvg::{
    BaseGradient, LinearGradient, Paint, Pattern, RadialGradient, Transform,
};
use std::sync::Arc;

pub(super) fn process_context_paint(
    paint: &mut Paint,
    context_transform: Transform,
    path_transform: Transform,
    cache: &mut Cache,
) -> Option<()> {
    /* WHY: 参照先パスの変換を逆向きに適用し、文脈側の塗りが同じ位置に残るようにする。 */
    let rev_transform = context_transform
        .invert()?
        .pre_concat(path_transform)
        .invert()?;

    match paint {
        Paint::Color(_) => {}
        Paint::LinearGradient(lg) => *paint = context_linear_gradient(lg, rev_transform, cache),
        Paint::RadialGradient(rg) => *paint = context_radial_gradient(rg, rev_transform, cache),
        Paint::Pattern(pat) => *paint = context_pattern(pat, rev_transform, cache),
    }

    Some(())
}

fn context_linear_gradient(
    lg: &LinearGradient,
    rev_transform: Transform,
    cache: &mut Cache,
) -> Paint {
    let transform = lg.transform.post_concat(rev_transform);
    Paint::LinearGradient(Arc::new(LinearGradient {
        x1: lg.x1,
        y1: lg.y1,
        x2: lg.x2,
        y2: lg.y2,
        base: BaseGradient {
            id: cache.gen_linear_gradient_id(),
            units: lg.units,
            transform,
            spread_method: lg.spread_method,
            stops: lg.stops.clone(),
        },
    }))
}

fn context_radial_gradient(
    rg: &RadialGradient,
    rev_transform: Transform,
    cache: &mut Cache,
) -> Paint {
    let transform = rg.transform.post_concat(rev_transform);
    Paint::RadialGradient(Arc::new(RadialGradient {
        cx: rg.cx,
        cy: rg.cy,
        r: rg.r,
        fx: rg.fx,
        fy: rg.fy,
        fr: rg.fr,
        base: BaseGradient {
            id: cache.gen_radial_gradient_id(),
            units: rg.units,
            transform,
            spread_method: rg.spread_method,
            stops: rg.stops.clone(),
        },
    }))
}

fn context_pattern(pat: &Pattern, rev_transform: Transform, cache: &mut Cache) -> Paint {
    let transform = pat.transform.post_concat(rev_transform);
    Paint::Pattern(Arc::new(Pattern {
        id: cache.gen_pattern_id(),
        units: pat.units,
        content_units: pat.content_units,
        transform,
        rect: pat.rect,
        view_box: pat.view_box,
        root: pat.root.clone(),
    }))
}
