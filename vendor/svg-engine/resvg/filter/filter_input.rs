/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{Error, FilterResult, Image, ImageRef, ImageRefMut, IntRect};
use rgb::FromSlice;
use std::rc::Rc;

pub(super) fn get_input(
    input: &crate::svg_engine::usvg::filter::Input,
    region: IntRect,
    source: &tiny_skia::Pixmap,
    results: &[FilterResult],
) -> Result<Image, Error> {
    match input {
        crate::svg_engine::usvg::filter::Input::SourceGraphic => {
            let image = source.clone();

            Ok(Image {
                image: Rc::new(image),
                region,
                color_space: crate::svg_engine::usvg::filter::ColorInterpolation::SRGB,
            })
        }
        crate::svg_engine::usvg::filter::Input::SourceAlpha => Ok(source_alpha(source, region)),
        crate::svg_engine::usvg::filter::Input::Reference(name) => {
            if let Some(v) = results.iter().rev().find(|v| v.name == *name) {
                Ok(v.image.clone())
            } else {
                /* Technically unreachable. */
                log::warn!("Unknown filter primitive reference '{}'.", name);
                get_input(
                    &crate::svg_engine::usvg::filter::Input::SourceGraphic,
                    region,
                    source,
                    results,
                )
            }
        }
    }
}

fn source_alpha(source: &tiny_skia::Pixmap, region: IntRect) -> Image {
    let mut image = source.clone();
    /* Set RGB to black. Keep alpha as is. */
    for p in image.data_mut().as_rgba_mut() {
        p.r = 0;
        p.g = 0;
        p.b = 0;
    }
    Image {
        image: Rc::new(image),
        region,
        color_space: crate::svg_engine::usvg::filter::ColorInterpolation::SRGB,
    }
}

pub(super) trait PixmapToImageRef<'a> {
    fn as_image_ref(&'a self) -> ImageRef<'a>;
    fn as_image_ref_mut(&'a mut self) -> ImageRefMut<'a>;
}

impl<'a> PixmapToImageRef<'a> for tiny_skia::Pixmap {
    fn as_image_ref(&'a self) -> ImageRef<'a> {
        ImageRef::new(self.width(), self.height(), self.data().as_rgba())
    }

    fn as_image_ref_mut(&'a mut self) -> ImageRefMut<'a> {
        ImageRefMut::new(self.width(), self.height(), self.data_mut().as_rgba_mut())
    }
}
