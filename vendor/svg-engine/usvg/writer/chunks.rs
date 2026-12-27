/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::paint::{write_fill, write_stroke};
use super::spans::write_span;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{TextAnchor, TextChunk, TextDecorationStyle, TextFlow, TextSpan};
use xmlwriter::XmlWriter;

pub(super) fn write_text_chunk(
    chunk: &TextChunk,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    start_text_path(chunk, opt, xml);

    xml.start_svg_element(EId::Tspan);

    if let Some(x) = chunk.x {
        xml.write_svg_attribute(AId::X, &x);
    }

    if let Some(y) = chunk.y {
        xml.write_svg_attribute(AId::Y, &y);
    }

    match chunk.anchor {
        TextAnchor::Start => {}
        TextAnchor::Middle => xml.write_svg_attribute(AId::TextAnchor, "middle"),
        TextAnchor::End => xml.write_svg_attribute(AId::TextAnchor, "end"),
    }
    for span in &chunk.spans {
        write_decorated_span(chunk, span, is_clip_path, opt, xml);
    }
    xml.end_element();

    /* WHY: textPath の開始タグを出力したときだけ閉じる。 */
    if matches!(&chunk.text_flow, TextFlow::Path(_)) {
        xml.end_element();
    }
}

fn start_text_path(chunk: &TextChunk, opt: &WriteOptions, xml: &mut XmlWriter) {
    if let TextFlow::Path(text_path) = &chunk.text_flow {
        xml.start_svg_element(EId::TextPath);
        let prefix = opt.id_prefix.as_deref().unwrap_or_default();
        xml.write_attribute_fmt("xlink:href", format_args!("#{}{}", prefix, text_path.id()));
        if text_path.start_offset != 0.0 {
            xml.write_svg_attribute(AId::StartOffset, &text_path.start_offset);
        }
    }
}

fn write_decorated_span(
    chunk: &TextChunk,
    span: &TextSpan,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    let decorations: Vec<_> = [
        ("underline", &span.decoration.underline),
        ("line-through", &span.decoration.line_through),
        ("overline", &span.decoration.overline),
    ]
    .iter()
    .filter_map(|&(key, option_value)| option_value.as_ref().map(|value| (key, value)))
    .collect();

    /* WHY: 装飾色が本文へ影響しないよう装飾を先に出力し、文字サイズに依存するベースラインは後に出力する。 */

    write_decoration_starts(&decorations, opt, xml);

    write_span(is_clip_path, opt, xml, chunk, span);

    /* WHY: 装飾のために開いた tspan を同数閉じる。 */
    for _ in &decorations {
        xml.end_element();
    }
}

fn write_decoration_starts(
    decorations: &[(&str, &TextDecorationStyle)],
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    for (deco_name, deco) in decorations {
        xml.start_svg_element(EId::Tspan);
        xml.write_svg_attribute(AId::TextDecoration, deco_name);
        write_fill(&deco.fill, false, opt, xml);
        write_stroke(&deco.stroke, opt, xml);
    }
}
