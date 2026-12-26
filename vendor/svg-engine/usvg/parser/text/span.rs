/* Copyright 2019 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::svgtree::{AId, SvgNode};
use super::super::{converter, style, units};
use super::convert_font;
use super::decoration::{convert_baseline_shift, resolve_decoration};
use crate::svg_engine::usvg::{
    DominantBaseline, Font, FontOpticalSizing, NonZeroPositiveF32, PaintOrder, TextSpan, Units,
    Visibility,
};

struct TextSpanProperties {
    font_size: NonZeroPositiveF32,
    font: Font,
    paint_order: PaintOrder,
    dominant_baseline: DominantBaseline,
    apply_kerning: bool,
    font_optical_sizing: FontOpticalSizing,
    text_length: Option<f32>,
    visibility: Visibility,
}

pub(super) fn resolve_text_span(
    parent: SvgNode,
    state: &converter::State,
    cache: &mut converter::Cache,
) -> Option<TextSpan> {
    let properties = resolve_text_span_properties(parent, state)?;
    Some(TextSpan {
        start: 0,
        end: 0,
        fill: style::resolve_fill(parent, true, state, cache),
        stroke: style::resolve_stroke(parent, true, state, cache),
        paint_order: properties.paint_order,
        font: properties.font,
        font_size: properties.font_size,
        small_caps: parent.find_attribute::<&str>(AId::FontVariant) == Some("small-caps"),
        apply_kerning: properties.apply_kerning,
        font_optical_sizing: properties.font_optical_sizing,
        decoration: resolve_decoration(parent, state, cache),
        visible: properties.visibility == Visibility::Visible,
        dominant_baseline: properties.dominant_baseline,
        alignment_baseline: parent
            .find_attribute(AId::AlignmentBaseline)
            .unwrap_or_default(),
        baseline_shift: convert_baseline_shift(parent, state),
        letter_spacing: parent.resolve_length(AId::LetterSpacing, state, 0.0),
        word_spacing: parent.resolve_length(AId::WordSpacing, state, 0.0),
        text_length: properties.text_length,
        length_adjust: parent.find_attribute(AId::LengthAdjust).unwrap_or_default(),
    })
}

fn resolve_text_span_properties(
    parent: SvgNode,
    state: &converter::State,
) -> Option<TextSpanProperties> {
    /* WHY: 非正のサイズは文字スパンのフォントサイズとして扱えない。 */
    let font_size = units::resolve_font_size(parent, state);
    let font_size = NonZeroPositiveF32::new(font_size)?;

    let font = convert_font(parent, state);

    let raw_paint_order: svgtypes::PaintOrder =
        parent.find_attribute(AId::PaintOrder).unwrap_or_default();
    let paint_order = converter::svg_paint_order_to_usvg(raw_paint_order);

    let dominant_baseline = resolve_dominant_baseline(parent);
    let apply_kerning = resolve_kerning(parent, state);

    let font_optical_sizing = resolve_optical_sizing(parent);

    let text_length = resolve_text_length(parent, state);

    let visibility: Visibility = parent.find_attribute(AId::Visibility).unwrap_or_default();

    Some(TextSpanProperties {
        font_size,
        font,
        paint_order,
        dominant_baseline,
        apply_kerning,
        font_optical_sizing,
        text_length,
        visibility,
    })
}

fn resolve_optical_sizing(parent: SvgNode) -> FontOpticalSizing {
    match parent.find_attribute::<&str>(AId::FontOpticalSizing) {
        Some("none") => FontOpticalSizing::None,
        _ => FontOpticalSizing::Auto,
    }
}

fn resolve_dominant_baseline(parent: SvgNode) -> DominantBaseline {
    let mut baseline = parent
        .find_attribute(AId::DominantBaseline)
        .unwrap_or_default();
    if baseline == DominantBaseline::NoChange {
        baseline = parent
            .parent_element()
            .unwrap()
            .find_attribute(AId::DominantBaseline)
            .unwrap_or_default();
    }
    baseline
}

fn resolve_kerning(parent: SvgNode, state: &converter::State) -> bool {
    if parent.resolve_length(AId::Kerning, state, -1.0) == 0.0 {
        false
    } else {
        parent.find_attribute::<&str>(AId::FontKerning) != Some("none")
    }
}

fn resolve_text_length(parent: SvgNode, state: &converter::State) -> Option<f32> {
    let mut length = parent.try_convert_length(AId::TextLength, Units::UserSpaceOnUse, state);
    if let Some(n) = length {
        if n < 0.0 {
            length = None;
        }
    }
    length
}
