/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::pattern_units::pattern_to_user_coordinates;
use crate::svg_engine::usvg::parser::OptionLog;
use crate::svg_engine::usvg::parser::converter::Cache;
use crate::svg_engine::usvg::{
    BaseGradient, LinearGradient, NonZeroRect, Paint, Pattern, RadialGradient, Rect, Transform,
    Units,
};
use std::sync::Arc;

pub(super) enum BoundingBoxPaint<'a> {
    Linear(&'a mut Arc<LinearGradient>),
    Radial(&'a mut Arc<RadialGradient>),
    Pattern(&'a mut Arc<Pattern>),
}

impl<'a> BoundingBoxPaint<'a> {
    pub(super) fn from_paint(paint: &'a mut Paint) -> Option<Self> {
        let uses_box_units = paint.units() == Units::ObjectBoundingBox;
        match paint {
            Paint::LinearGradient(gradient) if uses_box_units => Some(Self::Linear(gradient)),
            Paint::RadialGradient(gradient) if uses_box_units => Some(Self::Radial(gradient)),
            Paint::Pattern(pattern)
                if uses_box_units || pattern.content_units == Units::ObjectBoundingBox =>
            {
                Some(Self::Pattern(pattern))
            }
            _ => None,
        }
    }

    pub(super) fn to_user_coordinates(self, bbox: Rect, cache: &mut Cache) -> Option<()> {
        let name = if matches!(self, Self::Pattern(_)) {
            "Pattern"
        } else {
            "Gradient"
        };
        let bbox = bbox
            .to_non_zero_rect()
            .log_none(|| log::warn!("{} on zero-sized shapes is not allowed.", name))?;

        /* WHY: 所有者が一つのときは元の識別子を保ち、共有データの複製を避ける。 */
        match self {
            Self::Linear(lg) => linear_to_user_coordinates(lg, bbox, cache),
            Self::Radial(rg) => radial_to_user_coordinates(rg, bbox, cache),
            Self::Pattern(patt) => pattern_to_user_coordinates(patt, bbox, cache),
        }

        Some(())
    }
}

fn linear_to_user_coordinates(lg: &mut Arc<LinearGradient>, bbox: NonZeroRect, cache: &mut Cache) {
    let transform = lg.transform.post_concat(Transform::from_bbox(bbox));
    if let Some(lg) = Arc::get_mut(lg) {
        lg.base.transform = transform;
        lg.base.units = Units::UserSpaceOnUse;
    } else {
        *lg = Arc::new(LinearGradient {
            x1: lg.x1,
            y1: lg.y1,
            x2: lg.x2,
            y2: lg.y2,
            base: BaseGradient {
                id: cache.gen_linear_gradient_id(),
                units: Units::UserSpaceOnUse,
                transform,
                spread_method: lg.spread_method,
                stops: lg.stops.clone(),
            },
        });
    }
}

fn radial_to_user_coordinates(rg: &mut Arc<RadialGradient>, bbox: NonZeroRect, cache: &mut Cache) {
    let transform = rg.transform.post_concat(Transform::from_bbox(bbox));
    if let Some(rg) = Arc::get_mut(rg) {
        rg.base.transform = transform;
        rg.base.units = Units::UserSpaceOnUse;
    } else {
        *rg = Arc::new(RadialGradient {
            cx: rg.cx,
            cy: rg.cy,
            r: rg.r,
            fx: rg.fx,
            fy: rg.fy,
            fr: rg.fr,
            base: BaseGradient {
                id: cache.gen_radial_gradient_id(),
                units: Units::UserSpaceOnUse,
                transform,
                spread_method: rg.spread_method,
                stops: rg.stops.clone(),
            },
        });
    }
}
