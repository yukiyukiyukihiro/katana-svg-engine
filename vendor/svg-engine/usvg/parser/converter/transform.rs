/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

const CENTER_PERCENT: f64 = 50.0;

use super::{
    AId, EId, Length, PaintOrder, State, SvgNode, Transform, TransformOrigin, Unit, Units,
    convert_length,
};

pub(in crate::svg_engine::usvg::parser) fn svg_paint_order_to_usvg(
    order: svgtypes::PaintOrder,
) -> PaintOrder {
    match (order.order[0], order.order[1]) {
        (svgtypes::PaintOrderKind::Stroke, _) => PaintOrder::StrokeAndFill,
        (svgtypes::PaintOrderKind::Markers, svgtypes::PaintOrderKind::Stroke) => {
            PaintOrder::StrokeAndFill
        }
        _ => PaintOrder::FillAndStroke,
    }
}

impl SvgNode<'_, '_> {
    pub(crate) fn resolve_transform(&self, transform_aid: AId, state: &State) -> Transform {
        let mut transform: Transform = self.attribute(transform_aid).unwrap_or_default();
        let transform_origin = self
            .attribute::<TransformOrigin>(AId::TransformOrigin)
            .or_else(|| default_transform_origin(*self));

        if let Some(transform_origin) = transform_origin {
            transform = apply_transform_origin(*self, state, transform, transform_origin);
        }

        transform
    }
}

fn default_transform_origin(node: SvgNode) -> Option<TransformOrigin> {
    if node.tag_name() == Some(EId::Svg) && node.parent_element().is_none() {
        Some(TransformOrigin::new(
            Length::new(CENTER_PERCENT, Unit::Percent),
            Length::new(CENTER_PERCENT, Unit::Percent),
            Length::zero(),
        ))
    } else {
        None
    }
}

fn apply_transform_origin(
    node: SvgNode,
    state: &State,
    transform: Transform,
    origin: TransformOrigin,
) -> Transform {
    let dx = convert_length(
        origin.x_offset,
        node,
        AId::Width,
        Units::UserSpaceOnUse,
        state,
    );
    let dy = convert_length(
        origin.y_offset,
        node,
        AId::Height,
        Units::UserSpaceOnUse,
        state,
    );
    Transform::default()
        .pre_translate(dx, dy)
        .pre_concat(transform)
        .pre_translate(-dx, -dy)
}
