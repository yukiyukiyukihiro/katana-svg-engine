/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::ImageRefMut;
use rgb::RGBA8;

const FAST_ROUND_OFFSET: f32 = 12_582_912.0;

pub(super) struct BlurLineSpec {
    pub(super) length: usize,
    pub(super) step: usize,
    pub(super) radius: usize,
    pub(super) inverse: f32,
    pub(super) radius_prev: isize,
    pub(super) radius_next: isize,
}

impl BlurLineSpec {
    pub(super) fn new(length: usize, step: usize, radius: usize) -> Self {
        let inverse = 1.0 / (radius + radius + 1) as f32;
        let radius_prev = radius as isize - length as isize;
        let radius_next = radius as isize + 1;
        Self {
            length,
            step,
            radius,
            inverse,
            radius_prev,
            radius_next,
        }
    }
}

pub(super) struct BlurLine {
    pub(super) last_index: usize,
    pub(super) target: usize,
    pub(super) left: usize,
    pub(super) right: usize,
    pub(super) first: RGBA8,
    pub(super) last: RGBA8,
    pub(super) red: isize,
    pub(super) green: isize,
    pub(super) blue: isize,
    pub(super) alpha: isize,
}

impl BlurLine {
    fn new(spec: &BlurLineSpec, first_index: usize, last_index: usize) -> Self {
        let target = first_index;
        let left = target;
        let right = target + spec.radius * spec.step;
        let first = RGBA8::default();
        let last = RGBA8::default();
        let red = spec.radius_next * (first.r as isize);
        let green = spec.radius_next * (first.g as isize);
        let blue = spec.radius_next * (first.b as isize);
        let alpha = spec.radius_next * (first.a as isize);
        Self {
            last_index,
            target,
            left,
            right,
            first,
            last,
            red,
            green,
            blue,
            alpha,
        }
    }

    #[inline]
    pub(super) fn write(
        &mut self,
        added: RGBA8,
        removed: RGBA8,
        spec: &BlurLineSpec,
        frontbuf: &mut ImageRefMut,
    ) {
        self.red += sub(added.r, removed.r);
        self.green += sub(added.g, removed.g);
        self.blue += sub(added.b, removed.b);
        self.alpha += sub(added.a, removed.a);
        frontbuf.data[self.target] = RGBA8 {
            r: round(self.red as f32 * spec.inverse) as u8,
            g: round(self.green as f32 * spec.inverse) as u8,
            b: round(self.blue as f32 * spec.inverse) as u8,
            a: round(self.alpha as f32 * spec.inverse) as u8,
        };
        self.target += spec.step;
    }
}

pub(super) fn blur_line(
    spec: &BlurLineSpec,
    start: usize,
    end: usize,
    backbuf: &ImageRefMut,
    frontbuf: &mut ImageRefMut,
) {
    let mut line = BlurLine::new(spec, start, end);
    super::edges::seed(&mut line, spec, backbuf);
    super::edges::leading(&mut line, spec, backbuf, frontbuf);
    if spec.length <= spec.radius {
        return;
    }
    super::edges::middle(&mut line, spec, backbuf, frontbuf);
    super::edges::trailing(&mut line, spec, backbuf, frontbuf);
}

/// Fast rounding for x <= 2^23.
/// This is orders of magnitude faster than built-in rounding intrinsic.
///
/// Source: https://stackoverflow.com/a/42386149/585725
#[inline]
fn round(mut x: f32) -> f32 {
    x += FAST_ROUND_OFFSET;
    x -= FAST_ROUND_OFFSET;
    x
}

#[inline]
fn sub(c1: u8, c2: u8) -> isize {
    c1 as isize - c2 as isize
}
