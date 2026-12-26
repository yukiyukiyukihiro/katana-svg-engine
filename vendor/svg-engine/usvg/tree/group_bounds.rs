/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{BBox, Group, Node, NonZeroRect, Rect};

impl Group {
    pub(crate) fn calculate_object_bbox(&mut self) -> Option<NonZeroRect> {
        let mut bbox = BBox::default();
        for child in &self.children {
            let mut c_bbox = child.bounding_box();
            if let Node::Group(group) = child {
                if let Some(r) = c_bbox.transform(group.transform) {
                    c_bbox = r;
                }
            }

            bbox = bbox.expand(c_bbox);
        }

        bbox.to_non_zero_rect()
    }

    pub(crate) fn calculate_bounding_boxes(&mut self) -> Option<()> {
        let mut bounds = GroupBounds::default();
        for child in &self.children {
            bounds.expand(child);
        }

        /* WHY: `bbox` can be None for empty groups, but `layer_bounding_box` still needs calculation. */
        if let Some(bbox) = bounds.bbox.to_rect() {
            self.bounding_box = bbox;
            self.abs_bounding_box = bounds.abs_bbox.to_rect()?;
            self.stroke_bounding_box = bounds.stroke_bbox.to_rect()?;
            self.abs_stroke_bounding_box = bounds.abs_stroke_bbox.to_rect()?;
        }

        self.calculate_layer_bounding_box(bounds.layer_bbox)?;
        self.abs_layer_bounding_box = self.layer_bounding_box.transform(self.abs_transform)?;

        Some(())
    }

    fn calculate_layer_bounding_box(&mut self, layer_bbox: BBox) -> Option<()> {
        /* WHY: Filter bbox has a higher priority than layers bbox. */
        if let Some(filter_bbox) = self.filters_bounding_box() {
            self.layer_bounding_box = filter_bbox;
        } else {
            let mut layer_bbox = layer_bbox.to_non_zero_rect()?;
            /* WHY: Clip-path外は不可視で、filterはclip前に全領域へ適用するため除外し、
             * glyph outlineを含むstroke bounding boxでclipを計算する。 */
            if let Some(clip) = &self.clip_path {
                let clip_bbox = clip.root.stroke_bounding_box.transform(clip.transform)?;
                layer_bbox = layer_bbox
                    .to_rect()
                    .intersect(&clip_bbox)?
                    .to_non_zero_rect()?;
            }
            self.layer_bounding_box = layer_bbox;
        }

        Some(())
    }
}

#[derive(Default)]
struct GroupBounds {
    bbox: BBox,
    abs_bbox: BBox,
    stroke_bbox: BBox,
    abs_stroke_bbox: BBox,
    layer_bbox: BBox,
}

impl GroupBounds {
    fn expand(&mut self, child: &Node) {
        self.bbox = self
            .bbox
            .expand(group_transformed_bbox(child, child.bounding_box()));
        self.abs_bbox = self.abs_bbox.expand(child.abs_bounding_box());
        self.stroke_bbox = self
            .stroke_bbox
            .expand(group_transformed_bbox(child, child.stroke_bounding_box()));
        self.abs_stroke_bbox = self.abs_stroke_bbox.expand(child.abs_stroke_bounding_box());
        if let Node::Group(group) = child {
            if let Some(r) = group.layer_bounding_box.transform(group.transform) {
                self.layer_bbox = self.layer_bbox.expand(r);
            }
        } else {
            self.layer_bbox = self.layer_bbox.expand(child.stroke_bounding_box());
        }
    }
}

fn group_transformed_bbox(child: &Node, bbox: Rect) -> Rect {
    if let Node::Group(group) = child {
        if let Some(transformed) = bbox.transform(group.transform) {
            return transformed;
        }
    }
    bbox
}
