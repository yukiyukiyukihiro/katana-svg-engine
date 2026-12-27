/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::layout::{write_alignment_baseline, write_dominant_baseline, write_span_layout};
use super::paint::{write_fill, write_stroke};
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{BaselineShift, FontStretch, FontStyle, TextChunk, TextSpan};
use svgtypes::{FontFamily, parse_font_families};
use xmlwriter::XmlWriter;

/// Write all of the tspan attributes except for decorations.
pub(super) fn write_span(
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
    chunk: &TextChunk,
    span: &TextSpan,
) {
    xml.start_svg_element(EId::Tspan);

    write_span_font(span, opt, xml);
    write_span_layout(span, xml);

    write_dominant_baseline(span, xml);
    write_alignment_baseline(span, xml);

    write_fill(&span.fill, is_clip_path, opt, xml);
    write_stroke(&span.stroke, opt, xml);
    write_span_content(chunk, span, xml);
    xml.end_element();
}

fn write_span_content(chunk: &TextChunk, span: &TextSpan, xml: &mut XmlWriter) {
    for baseline_shift in &span.baseline_shift {
        xml.start_svg_element(EId::Tspan);
        match baseline_shift {
            BaselineShift::Baseline => {}
            BaselineShift::Number(num) => xml.write_svg_attribute(AId::BaselineShift, num),
            BaselineShift::Subscript => xml.write_svg_attribute(AId::BaselineShift, "sub"),
            BaselineShift::Superscript => xml.write_svg_attribute(AId::BaselineShift, "super"),
        }
    }

    let cur_text = &chunk.text[span.start..span.end];

    xml.write_text(&cur_text.replace('&', "&amp;"));

    /* WHY: ベースラインの移動用に開いた tspan を同数閉じる。 */
    for _ in &span.baseline_shift {
        xml.end_element();
    }
}

fn write_span_font(span: &TextSpan, opt: &WriteOptions, xml: &mut XmlWriter) {
    const NORMAL_FONT_WEIGHT: u16 = 400;
    write_span_families(span, opt, xml);

    match span.font.style {
        FontStyle::Normal => {}
        FontStyle::Italic => xml.write_svg_attribute(AId::FontStyle, "italic"),
        FontStyle::Oblique => xml.write_svg_attribute(AId::FontStyle, "oblique"),
    }

    if span.font.weight != NORMAL_FONT_WEIGHT {
        xml.write_svg_attribute(AId::FontWeight, &span.font.weight);
    }

    write_span_stretch(span, xml);
}

fn write_span_families(span: &TextSpan, opt: &WriteOptions, xml: &mut XmlWriter) {
    /* WHY: SVG パーサーは空の font-family を既定のフォント名で補う。 */
    let families = span
        .font
        .families
        .iter()
        .map(|family| font_family_to_string(family, opt))
        .collect::<Vec<_>>()
        .join(", ");
    xml.write_svg_attribute(AId::FontFamily, &families);
}

fn font_family_to_string(font_family: &FontFamily, opt: &WriteOptions) -> String {
    match font_family {
        FontFamily::Monospace => "monospace".to_string(),
        FontFamily::Serif => "serif".to_string(),
        FontFamily::SansSerif => "sans-serif".to_string(),
        FontFamily::Cursive => "cursive".to_string(),
        FontFamily::Fantasy => "fantasy".to_string(),
        FontFamily::Named(s) => {
            /* WHY: 必要な場合だけフォント名を引用符で囲む。 */
            match parse_font_families(s) {
                Ok(_) => s.clone(),
                Err(_) => {
                    if opt.use_single_quote {
                        format!("\"{}\"", s)
                    } else {
                        format!("'{}'", s)
                    }
                }
            }
        }
    }
}

fn write_span_stretch(span: &TextSpan, xml: &mut XmlWriter) {
    let name = match span.font.stretch {
        FontStretch::Condensed => "condensed",
        FontStretch::ExtraCondensed => "extra-condensed",
        FontStretch::UltraCondensed => "ultra-condensed",
        FontStretch::SemiCondensed => "semi-condensed",
        FontStretch::Expanded => "expanded",
        FontStretch::SemiExpanded => "semi-expanded",
        FontStretch::ExtraExpanded => "extra-expanded",
        FontStretch::UltraExpanded => "ultra-expanded",
        FontStretch::Normal => return,
    };
    xml.write_svg_attribute(AId::FontStretch, name);
}
