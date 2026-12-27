/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::elements::write_elements;
use super::path::write_path;
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{BlendMode, Group, Node, Opacity};
use xmlwriter::XmlWriter;

pub(super) fn write_group_element(
    g: &Group,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    if is_clip_path {
        /* WHY: clipPath ではグループを出力せず、子のパスへクリップ指定を引き継ぐ。 */

        write_clipped_group_children(g, is_clip_path, opt, xml);
        return;
    }

    xml.start_svg_element(EId::G);
    write_group_attributes(g, opt, xml);
    write_elements(g, false, opt, xml);
    xml.end_element();
}

fn write_clipped_group_children(
    g: &Group,
    is_clip_path: bool,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    for child in &g.children {
        match child {
            Node::Group(child_group) => write_group_element(child_group, is_clip_path, opt, xml),
            Node::Path(child_path) => {
                let clip_id = g.clip_path.as_ref().map(|cp| cp.id().to_string());
                write_path(
                    child_path,
                    is_clip_path,
                    g.transform,
                    clip_id.as_deref(),
                    opt,
                    xml,
                );
            }
            _ => {}
        }
    }
}

fn write_group_attributes(g: &Group, opt: &WriteOptions, xml: &mut XmlWriter) {
    if !g.id.is_empty() {
        xml.write_id_attribute(&g.id, opt);
    };

    if let Some(ref clip) = g.clip_path {
        xml.write_func_iri(AId::ClipPath, clip.id(), opt);
    }

    if let Some(ref mask) = g.mask {
        xml.write_func_iri(AId::Mask, mask.id(), opt);
    }

    write_group_filters(g, opt, xml);

    if g.opacity != Opacity::ONE {
        xml.write_svg_attribute(AId::Opacity, &g.opacity.get());
    }

    xml.write_transform(AId::Transform, g.transform, opt);

    write_group_blending(g, xml);
}

fn write_group_blending(g: &Group, xml: &mut XmlWriter) {
    if g.blend_mode != BlendMode::Normal || g.isolate {
        /* WHY: mix-blend-mode と isolation は style 属性で指定する必要がある。 */

        let isolation = if g.isolate { "isolate" } else { "auto" };
        xml.write_attribute_fmt(
            AId::Style.to_str(),
            format_args!("mix-blend-mode:{};isolation:{}", g.blend_mode, isolation),
        );
    }
}

fn write_group_filters(g: &Group, opt: &WriteOptions, xml: &mut XmlWriter) {
    if !g.filters.is_empty() {
        let prefix = opt.id_prefix.as_deref().unwrap_or_default();
        let ids: Vec<_> = g
            .filters
            .iter()
            .map(|filter| format!("url(#{}{})", prefix, filter.id()))
            .collect();
        xml.write_svg_attribute(AId::Filter, &ids.join(" "));
    }
}
