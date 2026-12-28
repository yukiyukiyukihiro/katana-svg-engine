/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::ImageRefMut;
use super::line::{BlurLine, BlurLineSpec};
use std::cmp;

pub(super) fn seed(line: &mut BlurLine, spec: &BlurLineSpec, backbuf: &ImageRefMut) {
    for j in 0..cmp::min(spec.radius, spec.length) {
        let bb = backbuf.data[line.target + j * spec.step];
        line.red += bb.r as isize;
        line.green += bb.g as isize;
        line.blue += bb.b as isize;
        line.alpha += bb.a as isize;
    }
    if spec.radius > spec.length {
        line.red += spec.radius_prev * (line.last.r as isize);
        line.green += spec.radius_prev * (line.last.g as isize);
        line.blue += spec.radius_prev * (line.last.b as isize);
        line.alpha += spec.radius_prev * (line.last.a as isize);
    }
}

pub(super) fn leading(
    line: &mut BlurLine,
    spec: &BlurLineSpec,
    backbuf: &ImageRefMut,
    frontbuf: &mut ImageRefMut,
) {
    for _ in 0..cmp::min(spec.length, spec.radius + 1) {
        let bb = if line.right > line.last_index {
            line.last
        } else {
            backbuf.data[line.right]
        };
        line.right += spec.step;
        line.write(bb, line.first, spec, frontbuf);
    }
}

pub(super) fn middle(
    line: &mut BlurLine,
    spec: &BlurLineSpec,
    backbuf: &ImageRefMut,
    frontbuf: &mut ImageRefMut,
) {
    for _ in (spec.radius + 1)..(spec.length - spec.radius) {
        let bb1 = backbuf.data[line.right];
        line.right += spec.step;
        let bb2 = backbuf.data[line.left];
        line.left += spec.step;
        /* WHY: 窓に入る画素と出る画素が等しければ、合計も丸め後の色も変わらない。 */
        if bb1 == bb2 {
            frontbuf.data[line.target] = frontbuf.data[line.target - spec.step];
            line.target += spec.step;
        } else {
            line.write(bb1, bb2, spec, frontbuf);
        }
    }
}

pub(super) fn trailing(
    line: &mut BlurLine,
    spec: &BlurLineSpec,
    backbuf: &ImageRefMut,
    frontbuf: &mut ImageRefMut,
) {
    for _ in 0..cmp::min(spec.length - spec.radius - 1, spec.radius) {
        let bb = backbuf.data[line.left];
        line.left += spec.step;
        line.write(line.last, bb, spec, frontbuf);
    }
}
