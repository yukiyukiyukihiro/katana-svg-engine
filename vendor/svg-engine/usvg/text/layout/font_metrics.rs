/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ResolvedFont;
use fontdb::ID;
use skrifa::MetadataProvider;
use skrifa::raw::TableProvider;
use std::num::NonZeroU16;

const FALLBACK_X_HEIGHT_RATIO: f32 = 0.45;
const UNDERLINE_THICKNESS_DIVISOR: u16 = 12;
const UNDERLINE_OFFSET_DIVISOR: i16 = 9;
const SUBSCRIPT_DIVISOR: f32 = 0.2;
const SUPERSCRIPT_DIVISOR: f32 = 0.4;
pub(super) const UNITS_PER_EM_RANGE: std::ops::RangeInclusive<u16> = 16..=16384;

pub(super) fn resolved_font_from_metrics(
    font: &skrifa::FontRef<'_>,
    metrics: &skrifa::metrics::Metrics,
    coords: &[skrifa::instance::NormalizedCoord],
    id: ID,
) -> Option<ResolvedFont> {
    let (units_per_em, has_optical_sizing_axis) = resolved_font_identity(font, metrics)?;
    let ascent = metrics.ascent;
    let descent = metrics.descent;

    let x_height = resolved_x_height(metrics)?;

    let line_through = metrics.strikeout;
    let line_through_position = match line_through {
        Some(metrics) => metrics.offset.round() as i16,
        None => x_height.get() as i16 / 2,
    };

    let (underline_position, underline_thickness) = resolved_underline(metrics, units_per_em);
    let (subscript_offset, superscript_offset) =
        resolved_script_offsets(font, coords, units_per_em);

    Some(ResolvedFont {
        id,
        units_per_em,
        has_optical_sizing_axis,
        ascent: ascent.round() as i16,
        descent: descent.round() as i16,
        x_height,
        underline_position,
        underline_thickness,
        line_through_position,
        subscript_offset,
        superscript_offset,
    })
}

fn resolved_font_identity(
    font: &skrifa::FontRef<'_>,
    metrics: &skrifa::metrics::Metrics,
) -> Option<(NonZeroU16, bool)> {
    /* WHY: ttf-parserと同じunitsPerEm範囲を維持する。 */
    let units_per_em = NonZeroU16::new(metrics.units_per_em)
        .filter(|value| UNITS_PER_EM_RANGE.contains(&value.get()))?;
    /* WHY: opszの有無は同じfaceで既に取得したSkrifa metadataから保持する。 */
    let has_optical_sizing_axis = font
        .axes()
        .get_by_tag(crate::svg_engine::usvg::text::OPSZ)
        .is_some();

    Some((units_per_em, has_optical_sizing_axis))
}

fn resolved_x_height(metrics: &skrifa::metrics::Metrics) -> Option<NonZeroU16> {
    let x_height = metrics
        .x_height
        .filter(|x| *x > 0.0)
        .and_then(|x| u16::try_from(x.round() as i32).ok())
        .and_then(NonZeroU16::new);
    match x_height {
        Some(height) => Some(height),
        None => u16::try_from(
            ((metrics.ascent - metrics.descent) * FALLBACK_X_HEIGHT_RATIO).round() as i32,
        )
        .ok()
        .and_then(NonZeroU16::new),
    }
}

fn resolved_underline(
    metrics: &skrifa::metrics::Metrics,
    units_per_em: NonZeroU16,
) -> (i16, NonZeroU16) {
    let default_thickness =
        || NonZeroU16::new(units_per_em.get() / UNDERLINE_THICKNESS_DIVISOR).unwrap();
    match metrics.underline {
        Some(metrics) => {
            let thickness = u16::try_from(metrics.thickness.round() as i32)
                .ok()
                .and_then(NonZeroU16::new)
                .unwrap_or_else(default_thickness);
            (metrics.offset.round() as i16, thickness)
        }
        None => (
            -(units_per_em.get() as i16) / UNDERLINE_OFFSET_DIVISOR,
            default_thickness(),
        ),
    }
}

fn resolved_script_offsets(
    font: &skrifa::FontRef<'_>,
    coords: &[skrifa::instance::NormalizedCoord],
    units_per_em: NonZeroU16,
) -> (i16, i16) {
    let (mut subscript_offset, mut superscript_offset) = match font.os2() {
        Ok(os2) => (os2.y_subscript_y_offset(), os2.y_superscript_y_offset()),
        Err(_) => (
            (units_per_em.get() as f32 / SUBSCRIPT_DIVISOR).round() as i16,
            (units_per_em.get() as f32 / SUPERSCRIPT_DIVISOR).round() as i16,
        ),
    };
    if let (Ok(mvar), true) = (font.mvar(), !coords.is_empty()) {
        use skrifa::raw::tables::mvar::tags::*;
        let metric_delta = |tag| mvar.metric_delta(tag, coords).unwrap_or_default().to_f32();
        subscript_offset += metric_delta(SBYO).round() as i16;
        superscript_offset += metric_delta(SPYO).round() as i16;
    }
    (subscript_offset, superscript_offset)
}
