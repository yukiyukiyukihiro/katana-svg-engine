/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::WriteOptions;
use super::numbers::write_num;
use super::paint::{write_fill, write_stroke};
use super::xml::XmlWriterExt;
use crate::svg_engine::usvg::parser::AId;
use crate::svg_engine::usvg::parser::EId;
use crate::svg_engine::usvg::{PaintOrder, Path, ShapeRendering, Transform};
use xmlwriter::XmlWriter;

pub(super) fn write_path(
    path: &Path,
    is_clip_path: bool,
    path_transform: Transform,
    clip_path: Option<&str>,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    xml.start_svg_element(EId::Path);
    if !path.id.is_empty() {
        xml.write_id_attribute(&path.id, opt);
    }

    write_fill(&path.fill, is_clip_path, opt, xml);
    write_stroke(&path.stroke, opt, xml);

    xml.write_visibility(path.visible);

    if path.paint_order == PaintOrder::StrokeAndFill {
        xml.write_svg_attribute(AId::PaintOrder, "stroke");
    }

    write_shape_rendering(path.rendering_mode, xml);

    if let Some(id) = clip_path {
        xml.write_func_iri(AId::ClipPath, id, opt);
    }

    xml.write_transform(AId::Transform, path_transform, opt);

    write_path_data(&path.data, opt, xml);
    xml.end_element();
}

pub(super) fn write_path_data(
    data: &tiny_skia_path::Path,
    opt: &WriteOptions,
    xml: &mut XmlWriter,
) {
    xml.write_attribute_raw("d", |buf| {
        for seg in data.segments() {
            write_path_segment(seg, buf, opt.coordinates_precision);
        }

        buf.pop();
    });
}

fn write_shape_rendering(rendering_mode: ShapeRendering, xml: &mut XmlWriter) {
    match rendering_mode {
        ShapeRendering::OptimizeSpeed => {
            xml.write_svg_attribute(AId::ShapeRendering, "optimizeSpeed");
        }
        ShapeRendering::CrispEdges => xml.write_svg_attribute(AId::ShapeRendering, "crispEdges"),
        ShapeRendering::GeometricPrecision => {}
    }
}

fn write_path_segment(segment: tiny_skia_path::PathSegment, buf: &mut Vec<u8>, precision: u8) {
    use tiny_skia_path::PathSegment;
    match segment {
        PathSegment::MoveTo(p) => {
            buf.extend_from_slice(b"M ");
            write_path_point(p, buf, precision);
        }
        PathSegment::LineTo(p) => {
            buf.extend_from_slice(b"L ");
            write_path_point(p, buf, precision);
        }
        PathSegment::QuadTo(p1, p) => {
            buf.extend_from_slice(b"Q ");
            write_path_point(p1, buf, precision);
            write_path_point(p, buf, precision);
        }
        PathSegment::CubicTo(p1, p2, p) => {
            buf.extend_from_slice(b"C ");
            write_path_point(p1, buf, precision);
            write_path_point(p2, buf, precision);
            write_path_point(p, buf, precision);
        }
        PathSegment::Close => buf.extend_from_slice(b"Z "),
    }
}

fn write_path_point(point: tiny_skia_path::Point, buf: &mut Vec<u8>, precision: u8) {
    write_num(point.x, buf, precision);
    buf.push(b' ');
    write_num(point.y, buf, precision);
    buf.push(b' ');
}
