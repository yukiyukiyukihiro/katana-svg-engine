/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::OptionLog;
use super::{AId, NonZeroRect, SvgNode, Units, converter};
use svgtypes::{Length, LengthUnit as Unit};

const DEFAULT_ORIGIN_PERCENT: f64 = -10.0;
const DEFAULT_SIZE_PERCENT: f64 = 120.0;

pub(super) fn mask_units(node: SvgNode) -> (Units, Units) {
    (
        node.attribute(AId::MaskUnits)
            .unwrap_or(Units::ObjectBoundingBox),
        node.attribute(AId::MaskContentUnits)
            .unwrap_or(Units::UserSpaceOnUse),
    )
}

fn mask_rect(node: SvgNode, units: Units, state: &converter::State) -> Option<NonZeroRect> {
    let origin = Length::new(DEFAULT_ORIGIN_PERCENT, Unit::Percent);
    let size = Length::new(DEFAULT_SIZE_PERCENT, Unit::Percent);
    let rect = NonZeroRect::from_xywh(
        node.convert_length(AId::X, units, state, origin),
        node.convert_length(AId::Y, units, state, origin),
        node.convert_length(AId::Width, units, state, size),
        node.convert_length(AId::Height, units, state, size),
    );
    rect.log_none(|| log::warn!("Mask '{}' has an invalid size. Skipped.", node.element_id()))
}

pub(super) fn resolved_mask_rect(
    node: SvgNode,
    units: Units,
    state: &converter::State,
    object_bbox: Option<NonZeroRect>,
) -> Option<(NonZeroRect, bool)> {
    let mut rect = mask_rect(node, units, state)?;
    let mut mask_all = false;
    if units == Units::ObjectBoundingBox {
        if let Some(bbox) = object_bbox {
            rect = rect.bbox_transform(bbox);
        } else {
            /* WHY: 境界矩形がゼロのときは要素全体をマスクする。 */
            mask_all = true;
        }
    }
    Some((rect, mask_all))
}
