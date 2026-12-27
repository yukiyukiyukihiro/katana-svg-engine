/* Copyright 2022 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::cmp::Ordering;
use std::sync::Arc;

use skrifa::MetadataProvider;
use skrifa::bitmap::{BitmapData, BitmapFormat, BitmapGlyph, BitmapStrikes};
use skrifa::prelude::LocationRef;
use skrifa::raw::TableProvider as _;
use skrifa::raw::types::BoundingBox;
use svgtypes::Color;
use tiny_skia_path::{Size, Transform};
use xmlwriter::XmlWriter;

use super::BitmapImage;
use crate::svg_engine::usvg::GlyphId;
use crate::svg_engine::usvg::parser::OptionLog;
use crate::svg_engine::usvg::text::colr::GlyphPainter;
use crate::svg_engine::usvg::*;

const COLR_PATH_CAPACITY: usize = 256;
const OPAQUE_ALPHA: u8 = 255;

pub(super) fn raster_glyph(font: &skrifa::FontRef<'_>, glyph_id: GlyphId) -> Option<BitmapImage> {
    let bitmap_strikes = font.bitmap_strikes();
    /* WHY: 最大の画像を選ぶため、スケールを指定しない。 */
    let size = skrifa::prelude::Size::unscaled();
    let location = LocationRef::default();
    let image = bitmap_strikes.glyph_for_size(size, glyph_id.into())?;
    match &image.data {
        BitmapData::Png(data) => png_bitmap_image(
            font,
            glyph_id,
            &image,
            data,
            &bitmap_strikes,
            size,
            location,
        ),
        BitmapData::Bgra(_) | BitmapData::Mask(_) => None,
    }
}

fn png_bitmap_image(
    font: &skrifa::FontRef<'_>,
    glyph_id: GlyphId,
    image: &BitmapGlyph<'_>,
    data: &[u8],
    strikes: &BitmapStrikes<'_>,
    size: skrifa::prelude::Size,
    location: LocationRef<'_>,
) -> Option<BitmapImage> {
    let metrics = font.glyph_metrics(size, location);
    let bounding_box = metrics.bounds(glyph_id.into()).map(|bbox| BoundingBox {
        x_min: bbox.x_min as i16,
        y_min: bbox.y_min as i16,
        x_max: bbox.x_max as i16,
        y_max: bbox.y_max as i16,
    });
    Some(BitmapImage {
        image: png_glyph_image(image, data)?,
        x: image.inner_bearing_x as i16,
        y: image.inner_bearing_y as i16,
        pixels_per_em: image.ppem_x as u16,
        glyph_bbox: bounding_box,
        is_sbix: strikes.format() == Some(BitmapFormat::Sbix),
    })
}

pub(super) fn png_glyph_image(image: &BitmapGlyph<'_>, data: &[u8]) -> Option<Image> {
    let size = Size::from_wh(image.width as f32, image.height as f32)?;
    Some(Image {
        id: String::new(),
        visible: true,
        size,
        rendering_mode: ImageRendering::OptimizeQuality,
        is_bitmap_glyph: true,
        kind: ImageKind::PNG(Arc::new(data.to_vec())),
        abs_transform: Transform::default(),
        abs_bounding_box: size.to_non_zero_rect(0.0, 0.0),
    })
}

pub(super) fn svg_glyph(font: &skrifa::FontRef<'_>, glyph_id: GlyphId) -> Option<Node> {
    let svg_table = font.svg().ok()?;
    let document_list = svg_table.svg_document_list().ok()?;
    let records = document_list.document_records();
    /* WHY: glyph_dataと同じ探索で文書バイトとglyph範囲を一致させる。 */
    let index = records
        .binary_search_by(|record| {
            if record.start_glyph_id.get().to_u32() > glyph_id.0 {
                Ordering::Greater
            } else if record.end_glyph_id.get().to_u32() < glyph_id.0 {
                Ordering::Less
            } else {
                Ordering::Equal
            }
        })
        .ok()?;
    let doc_record = &records[index];
    let start = doc_record.svg_doc_offset();
    let end = start.checked_add(doc_record.svg_doc_length())?;
    let image_data = document_list
        .offset_data()
        .as_bytes()
        .get(start as usize..end as usize)?;
    let tree = Tree::from_data(image_data, &Options::default()).ok()?;
    svg_document_glyph(
        tree,
        glyph_id,
        doc_record.start_glyph_id == doc_record.end_glyph_id,
    )
}

pub(super) fn svg_document_glyph(
    tree: Tree,
    glyph_id: GlyphId,
    single_glyph: bool,
) -> Option<Node> {
    if single_glyph {
        Some(Node::Group(Box::new(tree.root)))
    } else {
        tree.node_by_id(&format!("glyph{}", glyph_id.0))
            .log_none(|| log::warn!("Failed to find SVG glyph node for glyph {}", glyph_id.0))
            .cloned()
    }
}

pub(super) fn colr_glyph(
    font: &skrifa::FontRef<'_>,
    glyph_id: GlyphId,
    variations: &[FontVariation],
) -> Option<Tree> {
    let location = font.axes().location(
        variations
            .iter()
            .map(|variation| (skrifa::Tag::from_be_bytes(variation.tag), variation.value)),
    );
    let mut svg = colr_svg_writer();
    let mut path_buf = String::with_capacity(COLR_PATH_CAPACITY);
    svg.start_element("g");
    let paint_result = {
        let mut painter =
            new_glyph_painter(font, LocationRef::from(&location), &mut svg, &mut path_buf);
        font.color_glyphs()
            .get(glyph_id.into())?
            .paint(&location, &mut painter)
    };
    finish_colr_glyph(svg, paint_result)
}

pub(super) fn finish_colr_glyph(
    mut svg: XmlWriter,
    paint_result: Result<(), skrifa::color::PaintError>,
) -> Option<Tree> {
    paint_result.ok()?;
    svg.end_element();
    Tree::from_data(svg.end_document().as_bytes(), &Options::default()).ok()
}

pub(super) fn colr_svg_writer() -> XmlWriter {
    let mut svg = XmlWriter::new(xmlwriter::Options::default());
    svg.start_element("svg");
    svg.write_attribute("xmlns", "http://www.w3.org/2000/svg");
    svg.write_attribute("xmlns:xlink", "http://www.w3.org/1999/xlink");
    svg
}

fn new_glyph_painter<'a>(
    font: &'a skrifa::FontRef<'a>,
    location: LocationRef<'a>,
    svg: &'a mut XmlWriter,
    path_buf: &'a mut String,
) -> GlyphPainter<'a> {
    GlyphPainter {
        font,
        location,
        svg,
        path_buf,
        gradient_index: 1,
        clip_path_index: 1,
        foreground_color: Color::new_rgba(0, 0, 0, OPAQUE_ALPHA),
        transform: skrifa::color::Transform::default(),
        outline_transform: skrifa::color::Transform::default(),
        transforms_stack: vec![skrifa::color::Transform::default()],
        clip_stack: Vec::new(),
    }
}
