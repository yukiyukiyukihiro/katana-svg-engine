/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{Error, PixmapExt};
use std::rc::Rc;
use tiny_skia::IntRect;

#[derive(Clone)]
pub(super) struct Image {
    /// Filter primitive result.
    ///
    /// All images have the same size which is equal to the current filter region.
    pub(super) image: Rc<tiny_skia::Pixmap>,

    /// Image's region that has actual data.
    ///
    /// Region is in global coordinates and not in `image` one.
    ///
    /// Image's content outside this region will be transparent/cleared.
    ///
    /// Currently used only for `feTile`.
    pub(super) region: IntRect,

    /// The current color space.
    pub(super) color_space: crate::svg_engine::usvg::filter::ColorInterpolation,
}

impl Image {
    pub(super) fn from_image(
        image: tiny_skia::Pixmap,
        color_space: crate::svg_engine::usvg::filter::ColorInterpolation,
    ) -> Self {
        let (w, h) = (image.width(), image.height());
        Image {
            image: Rc::new(image),
            region: IntRect::from_xywh(0, 0, w, h).unwrap(),
            color_space,
        }
    }

    pub(super) fn into_color_space(
        self,
        color_space: crate::svg_engine::usvg::filter::ColorInterpolation,
    ) -> Result<Self, Error> {
        if color_space != self.color_space {
            let region = self.region;

            let mut image = self.take()?;

            match color_space {
                crate::svg_engine::usvg::filter::ColorInterpolation::SRGB => image.into_srgb(),
                crate::svg_engine::usvg::filter::ColorInterpolation::LinearRGB => {
                    image.into_linear_rgb()
                }
            }

            Ok(Image {
                image: Rc::new(image),
                region,
                color_space,
            })
        } else {
            Ok(self)
        }
    }

    pub(super) fn take(self) -> Result<tiny_skia::Pixmap, Error> {
        match Rc::try_unwrap(self.image) {
            Ok(v) => Ok(v),
            Err(v) => Ok((*v).clone()),
        }
    }

    pub(super) fn width(&self) -> u32 {
        self.image.width()
    }

    pub(super) fn height(&self) -> u32 {
        self.image.height()
    }

    pub(super) fn as_ref(&self) -> &tiny_skia::Pixmap {
        &self.image
    }
}

pub(super) struct FilterResult {
    pub(super) name: String,
    pub(super) image: Image,
}
