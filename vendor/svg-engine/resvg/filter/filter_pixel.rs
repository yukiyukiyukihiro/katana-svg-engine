/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

pub(super) const RGB_CHANNELS: usize = 3;
pub(super) const RGBA_CHANNELS: usize = 4;
pub(super) const HALF_CHANNEL_STEP: f32 = 0.5;

use super::Error;
use super::filter_color_tables::{from_linear_rgb, into_linear_rgb};
use rgb::{FromSlice, RGBA8};
use tiny_skia::IntRect;

/// An image reference.
///
/// Image pixels should be stored in RGBA order.
///
/// Some filters will require premultiplied channels, some not.
/// See specific filter documentation for details.
#[derive(Clone, Copy)]
pub struct ImageRef<'a> {
    pub(super) data: &'a [RGBA8],
    pub(super) width: u32,
    pub(super) height: u32,
}

impl<'a> ImageRef<'a> {
    /// Creates a new image reference.
    ///
    /// Doesn't clone the provided data.
    #[inline]
    pub fn new(width: u32, height: u32, data: &'a [RGBA8]) -> Self {
        ImageRef {
            data,
            width,
            height,
        }
    }

    #[inline]
    pub(super) fn alpha_at(&self, x: u32, y: u32) -> i16 {
        self.data[(self.width * y + x) as usize].a as i16
    }
}

/// A mutable `ImageRef` variant.
pub struct ImageRefMut<'a> {
    pub(super) data: &'a mut [RGBA8],
    pub(super) width: u32,
    pub(super) height: u32,
}

impl<'a> ImageRefMut<'a> {
    /// Creates a new mutable image reference.
    ///
    /// Doesn't clone the provided data.
    #[inline]
    pub fn new(width: u32, height: u32, data: &'a mut [RGBA8]) -> Self {
        ImageRefMut {
            data,
            width,
            height,
        }
    }

    #[inline]
    pub(super) fn pixel_at(&self, x: u32, y: u32) -> RGBA8 {
        self.data[(self.width * y + x) as usize]
    }

    #[inline]
    pub(super) fn pixel_at_mut(&mut self, x: u32, y: u32) -> &mut RGBA8 {
        &mut self.data[(self.width * y + x) as usize]
    }
}

pub(super) trait PixmapExt: Sized {
    fn try_create(width: u32, height: u32) -> Result<tiny_skia::Pixmap, Error>;
    fn copy_region(&self, region: IntRect) -> Result<tiny_skia::Pixmap, Error>;
    fn clear(&mut self);
    fn into_srgb(&mut self);
    fn into_linear_rgb(&mut self);
}

impl PixmapExt for tiny_skia::Pixmap {
    fn try_create(width: u32, height: u32) -> Result<tiny_skia::Pixmap, Error> {
        tiny_skia::Pixmap::new(width, height).ok_or(Error::InvalidRegion)
    }

    fn copy_region(&self, region: IntRect) -> Result<tiny_skia::Pixmap, Error> {
        let rect = IntRect::from_xywh(region.x(), region.y(), region.width(), region.height())
            .ok_or(Error::InvalidRegion)?;
        self.clone_rect(rect).ok_or(Error::InvalidRegion)
    }

    fn clear(&mut self) {
        self.fill(tiny_skia::Color::TRANSPARENT);
    }

    fn into_srgb(&mut self) {
        demultiply_alpha(self.data_mut().as_rgba_mut());
        from_linear_rgb(self.data_mut().as_rgba_mut());
        multiply_alpha(self.data_mut().as_rgba_mut());
    }

    fn into_linear_rgb(&mut self) {
        demultiply_alpha(self.data_mut().as_rgba_mut());
        into_linear_rgb(self.data_mut().as_rgba_mut());
        multiply_alpha(self.data_mut().as_rgba_mut());
    }
}

/// Multiplies provided pixels alpha.
pub(super) fn multiply_alpha(data: &mut [RGBA8]) {
    for p in data {
        let a = p.a as f32 / f32::from(u8::MAX);
        p.b = (p.b as f32 * a + HALF_CHANNEL_STEP) as u8;
        p.g = (p.g as f32 * a + HALF_CHANNEL_STEP) as u8;
        p.r = (p.r as f32 * a + HALF_CHANNEL_STEP) as u8;
    }
}

/// Demultiplies provided pixels alpha.
pub(super) fn demultiply_alpha(data: &mut [RGBA8]) {
    for p in data {
        let a = p.a as f32 / f32::from(u8::MAX);
        p.b = (p.b as f32 / a + HALF_CHANNEL_STEP) as u8;
        p.g = (p.g as f32 / a + HALF_CHANNEL_STEP) as u8;
        p.r = (p.r as f32 / a + HALF_CHANNEL_STEP) as u8;
    }
}

/* TODO: https://github.com/rust-lang/rust/issues/44095 */
#[inline]
pub(super) fn f32_bound(min: f32, val: f32, max: f32) -> f32 {
    debug_assert!(min.is_finite());
    debug_assert!(max.is_finite());

    if val > max {
        max
    } else if val >= min {
        val
    } else {
        /* Catches `val < min` as well as a NaN `val`. */
        min
    }
}
