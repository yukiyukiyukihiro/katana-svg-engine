/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::{
    AlignmentBaseline, DominantBaseline, LengthAdjust, PaintOrder, TextSpan,
};
use xmlwriter::XmlWriter;

pub(super) fn write_span_layout(span: &TextSpan, xml: &mut XmlWriter) {
    xml.write_svg_attribute(AId::FontSize, &span.font_size);

    xml.write_visibility(span.visible);
    write_span_spacing(span, xml);

    if span.small_caps {
        xml.write_svg_attribute(AId::FontVariant, "small-caps");
    }

    if span.paint_order == PaintOrder::StrokeAndFill {
        xml.write_svg_attribute(AId::PaintOrder, "stroke fill");
    }

    if !span.apply_kerning {
        xml.write_attribute("style", "font-kerning:none");
    }
}

fn write_span_spacing(span: &TextSpan, xml: &mut XmlWriter) {
    if span.letter_spacing != 0.0 {
        xml.write_svg_attribute(AId::LetterSpacing, &span.letter_spacing);
    }

    if span.word_spacing != 0.0 {
        xml.write_svg_attribute(AId::WordSpacing, &span.word_spacing);
    }

    if let Some(text_length) = span.text_length {
        xml.write_svg_attribute(AId::TextLength, &text_length);
    }

    if span.length_adjust == LengthAdjust::SpacingAndGlyphs {
        xml.write_svg_attribute(AId::LengthAdjust, "spacingAndGlyphs");
    }
}

pub(super) fn write_dominant_baseline(span: &TextSpan, xml: &mut XmlWriter) {
    let name = match span.dominant_baseline {
        DominantBaseline::UseScript => "use-script",
        DominantBaseline::NoChange => "no-change",
        DominantBaseline::ResetSize => "reset-size",
        DominantBaseline::TextBeforeEdge => "text-before-edge",
        DominantBaseline::Middle => "middle",
        DominantBaseline::Central => "central",
        DominantBaseline::TextAfterEdge => "text-after-edge",
        DominantBaseline::Ideographic => "ideographic",
        DominantBaseline::Alphabetic => "alphabetic",
        DominantBaseline::Hanging => "hanging",
        DominantBaseline::Mathematical => "mathematical",
        DominantBaseline::Auto => return,
    };
    xml.write_svg_attribute(AId::DominantBaseline, name);
}

pub(super) fn write_alignment_baseline(span: &TextSpan, xml: &mut XmlWriter) {
    let name = match span.alignment_baseline {
        AlignmentBaseline::Baseline => "baseline",
        AlignmentBaseline::BeforeEdge => "before-edge",
        AlignmentBaseline::TextBeforeEdge => "text-before-edge",
        AlignmentBaseline::Middle => "middle",
        AlignmentBaseline::Central => "central",
        AlignmentBaseline::AfterEdge => "after-edge",
        AlignmentBaseline::TextAfterEdge => "text-after-edge",
        AlignmentBaseline::Ideographic => "ideographic",
        AlignmentBaseline::Alphabetic => "alphabetic",
        AlignmentBaseline::Hanging => "hanging",
        AlignmentBaseline::Mathematical => "mathematical",
        AlignmentBaseline::Auto => return,
    };
    xml.write_svg_attribute(AId::AlignmentBaseline, name);
}
