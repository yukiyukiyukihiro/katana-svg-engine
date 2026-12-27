/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

/* An IIR blur.

Based on http://www.getreuer.info/home/gaussianiir

Licensed under 'Simplified BSD License'.

Implements the fast Gaussian convolution algorithm of Alvarez and Mazorra,
where the Gaussian is approximated by a cascade of first-order infinite
impulsive response (IIR) filters.  Boundaries are handled with half-sample
symmetric extension.

Gaussian convolution is approached as approximating the heat equation and
each timestep is performed with an efficient recursive computation.  Using
more steps yields a more accurate approximation of the Gaussian.  A
reasonable default value for `numsteps` is 4.

Reference:
Alvarez, Mazorra, "Signal and Image Restoration using Shock Filters and
Anisotropic Diffusion," SIAM J. on Numerical Analysis, vol. 31, no. 2,
pp. 590-605, 1994. */

/* WHY: 移植元で指摘されていた右端と下端の二重処理の可能性は、今回の分離では変更しない。 */

use super::ImageRefMut;

const FILTER_STEPS: usize = 4;
use super::filter_pixel::RGBA_CHANNELS;
const CHANNEL_MAX: f64 = 255.0;

struct BlurData {
    width: usize,
    height: usize,
    sigma_x: f64,
    sigma_y: f64,
    steps: usize,
}

/// Applies an IIR blur.
///
/// Input image pixels should have a **premultiplied alpha**.
///
/// A negative or zero `sigma_x`/`sigma_y` will disable the blur along that axis.
///
/// # Allocations
///
/// This method will allocate a 2x `src` buffer.
pub(super) fn apply(sigma_x: f64, sigma_y: f64, src: ImageRefMut) {
    let buf_size = (src.width * src.height) as usize;
    let mut buf = vec![0.0; buf_size];
    let buf = &mut buf;

    let d = BlurData {
        width: src.width as usize,
        height: src.height as usize,
        sigma_x,
        sigma_y,
        steps: FILTER_STEPS,
    };

    let data = bytemuck::cast_slice_mut(src.data);
    for channel in 0..RGBA_CHANNELS {
        gaussian_channel(data, &d, channel, buf);
    }
}

fn gaussian_channel(data: &mut [u8], d: &BlurData, channel: usize, buf: &mut [f64]) {
    for i in 0..data.len() / RGBA_CHANNELS {
        buf[i] = data[i * RGBA_CHANNELS + channel] as f64 / CHANNEL_MAX;
    }

    gaussianiir2d(d, buf);

    for i in 0..data.len() / RGBA_CHANNELS {
        data[i * RGBA_CHANNELS + channel] = (buf[i] * CHANNEL_MAX) as u8;
    }
}

fn gaussianiir2d(d: &BlurData, buf: &mut [f64]) {
    let (lambda_x, dnu_x) = filter_rows(d, buf);
    let (lambda_y, dnu_y) = filter_columns(d, buf);
    let post_scale =
        ((dnu_x * dnu_y).sqrt() / (lambda_x * lambda_y).sqrt()).powi(2 * d.steps as i32);
    buf.iter_mut().for_each(|v| *v *= post_scale);
}

fn filter_rows(d: &BlurData, buf: &mut [f64]) -> (f64, f64) {
    if d.sigma_x > 0.0 {
        let (lambda, dnu) = gen_coefficients(d.sigma_x, d.steps);
        for y in 0..d.height {
            filter_line(buf, d.width * y, d.width, 1, d.steps, dnu);
        }
        (lambda, dnu)
    } else {
        (1.0, 1.0)
    }
}

fn filter_columns(d: &BlurData, buf: &mut [f64]) -> (f64, f64) {
    if d.sigma_y > 0.0 {
        let (lambda, dnu) = gen_coefficients(d.sigma_y, d.steps);
        for x in 0..d.width {
            filter_line(buf, x, d.height, d.width, d.steps, dnu);
        }
        (lambda, dnu)
    } else {
        (1.0, 1.0)
    }
}

fn filter_line(
    buf: &mut [f64],
    start: usize,
    length: usize,
    stride: usize,
    steps: usize,
    dnu: f64,
) {
    /* WHY: 更新直後の隣接画素を使うため、各反復で順方向から逆方向の順に走査する。 */
    for _ in 0..steps {
        for i in 1..length {
            let idx = start + i * stride;
            buf[idx] += dnu * buf[idx - stride];
        }
        for i in (1..length).rev() {
            let idx = start + i * stride;
            buf[idx - stride] += dnu * buf[idx];
        }
    }
}

fn gen_coefficients(sigma: f64, steps: usize) -> (f64, f64) {
    const DISCRIMINANT_SCALE: f64 = 4.0;
    let lambda = (sigma * sigma) / (2.0 * steps as f64);
    let dnu = (1.0 + 2.0 * lambda - (1.0 + DISCRIMINANT_SCALE * lambda).sqrt()) / (2.0 * lambda);
    (lambda, dnu)
}
