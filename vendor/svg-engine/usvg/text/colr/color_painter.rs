/* Copyright 2024 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::transform::skrifa_to_tsp_transform;
use super::GlyphPainter;
use super::geometry::{clip_intersection, map_rect};
use skrifa::color::{Brush, Transform};

impl<'a> skrifa::color::ColorPainter for GlyphPainter<'a> {
    fn push_transform(&mut self, transform: Transform) {
        self.transforms_stack.push(self.transform);
        self.transform = self.transform * transform;
    }

    fn pop_transform(&mut self) {
        if let Some(ts) = self.transforms_stack.pop() {
            self.transform = ts;
        }
    }

    fn fill_glyph(
        &mut self,
        glyph_id: skrifa::GlyphId,
        brush_transform: Option<Transform>,
        brush: Brush<'_>,
    ) {
        /* WHY: 輪郭を直接塗ることで不要なクリップを避け、従来の出力を維持する。 */

        self.outline_glyph(glyph_id);

        if let Some(brush_transform) = brush_transform {
            self.push_transform(brush_transform);
            self.paint_brush(brush);
            self.pop_transform();
        } else {
            self.paint_brush(brush);
        }
    }

    fn push_clip_glyph(&mut self, glyph_id: skrifa::GlyphId) {
        let bounds = self.outline_glyph(glyph_id);

        /* WHY: 輪郭取得の失敗時も pop_clip と対になるグループを開く。空のパスは描画領域を空にする。 */

        let path = self.path_buf.clone();
        self.clip_with_path(&path);

        let root_bounds =
            bounds.and_then(|b| map_rect(b, skrifa_to_tsp_transform(self.outline_transform)));
        self.clip_stack.push(root_bounds);
    }

    fn push_clip_box(&mut self, clip_box: skrifa::raw::types::BoundingBox<f32>) {
        let x_min = clip_box.x_min;
        let x_max = clip_box.x_max;
        let y_min = clip_box.y_min;
        let y_max = clip_box.y_max;

        let clip_path = format!(
            "M {} {} L {} {} L {} {} L {} {} Z",
            x_min, y_min, x_max, y_min, x_max, y_max, x_min, y_max
        );

        /* WHY: クリップ矩形の位置には現在の変換が適用される。 */
        self.outline_transform = self.transform;
        self.clip_with_path(&clip_path);

        let bounds = tiny_skia_path::Rect::from_ltrb(x_min, y_min, x_max, y_max)
            .and_then(|b| map_rect(b, skrifa_to_tsp_transform(self.outline_transform)));
        self.clip_stack.push(bounds);
    }

    fn pop_clip(&mut self) {
        self.svg.end_element();
        self.clip_stack.pop();
    }

    fn fill(&mut self, brush: Brush<'_>) {
        /* WHY: 有効なクリップ領域の共通部分を覆う矩形を塗り、各クリップで形状を切り出す。 */

        if self.clip_stack.is_empty() {
            log::warn!("Unclipped COLR fills are not supported.");
            return;
        }

        let Some(region) = clip_intersection(&self.clip_stack) else {
            return;
        };

        self.write_clip_region(region);

        /* WHY: 矩形はルート座標系で定義済みなので変換を重ねない。 */
        self.outline_transform = Transform::default();

        self.paint_brush(brush);
    }

    fn push_layer(&mut self, composite_mode: skrifa::color::CompositeMode) {
        let composite_mode = svg_composite_mode(composite_mode);

        self.svg.start_element("g");
        self.svg.write_attribute_fmt(
            "style",
            format_args!("mix-blend-mode: {}; isolation: isolate", composite_mode),
        );
    }

    fn pop_layer(&mut self) {
        self.svg.end_element();
    }
}

fn svg_composite_mode(composite_mode: skrifa::color::CompositeMode) -> &'static str {
    use skrifa::color::CompositeMode;
    /* WHY: SVG に対応する合成モードだけを変換する。 */
    match composite_mode {
        CompositeMode::SrcOver => "normal",
        CompositeMode::Screen => "screen",
        CompositeMode::Overlay => "overlay",
        CompositeMode::Darken => "darken",
        CompositeMode::Lighten => "lighten",
        CompositeMode::ColorDodge => "color-dodge",
        CompositeMode::ColorBurn => "color-burn",
        CompositeMode::HardLight => "hard-light",
        CompositeMode::SoftLight => "soft-light",
        CompositeMode::Difference => "difference",
        CompositeMode::Exclusion => "exclusion",
        CompositeMode::Multiply => "multiply",
        CompositeMode::HslHue => "hue",
        CompositeMode::HslSaturation => "saturation",
        CompositeMode::HslColor => "color",
        CompositeMode::HslLuminosity => "luminosity",
        _ => {
            /* WHY: 未対応の合成モードは従来どおり通常合成で出力する。 */

            "normal"
        }
    }
}
