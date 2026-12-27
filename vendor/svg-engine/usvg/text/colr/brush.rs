/* Copyright 2024 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::GlyphPainter;
use skrifa::{MetadataProvider, color::Brush};
use std::fmt::Write as _;
use svgtypes::Color;

impl GlyphPainter<'_> {
    /// Paints `path_buf` (positioned by the outline transform) with the given brush.
    pub(super) fn paint_brush(&mut self, brush: Brush<'_>) {
        match brush {
            Brush::Solid {
                palette_index,
                alpha,
            } => self.paint_palette_color(palette_index, alpha),
            Brush::LinearGradient {
                p0,
                p1,
                color_stops,
                extend,
            } => self.paint_linear_gradient(p0, p1, color_stops, extend),
            Brush::RadialGradient {
                c0,
                r0,
                c1,
                r1,
                color_stops,
                extend,
            } => self.paint_radial_gradient(c0, r0, c1, r1, color_stops, extend),

            Brush::SweepGradient {
                c0,
                start_angle,
                end_angle,
                color_stops,
                extend,
            } => self.paint_sweep_gradient(c0, start_angle, end_angle, color_stops, extend),
        }
    }

    fn paint_palette_color(&mut self, palette_index: u16, alpha: f32) {
        let color = self.palette_index_to_color(palette_index, alpha);
        self.paint_solid(color);
    }

    pub(super) fn write_clip_region(&mut self, region: tiny_skia_path::Rect) {
        self.path_buf.clear();
        write!(
            self.path_buf,
            "M {} {} L {} {} L {} {} L {} {} Z",
            region.left(),
            region.top(),
            region.right(),
            region.top(),
            region.right(),
            region.bottom(),
            region.left(),
            region.bottom()
        )
        .unwrap();
    }

    pub(super) fn palette_index_to_color(&self, palette_index: u16, alpha: f32) -> Color {
        let lookup = || -> Option<Color> {
            /* WHY: パレットごとのオフセットはライブラリが解決するため、先頭のパレットを指定する。 */

            let palettes = self.font.color_palettes();
            let palette = palettes.get(0)?;
            let color = palette.colors().get(palette_index as usize)?;
            Some(Color {
                red: color.red,
                blue: color.blue,
                green: color.green,
                alpha: color.alpha,
            })
        };

        let mut color = if palette_index == u16::MAX {
            self.foreground_color
        } else {
            lookup().unwrap_or(self.foreground_color)
        };

        /* WHY: パレット由来のアルファと指定されたアルファを組み合わせる。 */
        color.alpha = ((color.alpha as f32) * alpha) as u8;

        color
    }
}
