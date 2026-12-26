/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

mod geometry;
mod source;
mod surface;

use super::{ImageRef, ImageRefMut, ZERO_TOLERANCE_ULPS};
use crate::svg_engine::usvg::filter::{DiffuseLighting, LightSource, SpecularLighting};
use crate::svg_engine::usvg::{ApproxEqUlps, ApproxZeroUlps, Color};
use geometry::{Normal, Vector3};
use source::{initial_light_vector, light_color, lighting_pixel, update_light_vector};
use surface::apply_normals;

const NORMAL_KERNEL_SIZE: u32 = 3;

/// Renders a diffuse lighting.
///
/// - `src` pixels can have any alpha method, since only the alpha channel is used.
/// - `dest` will have an **unpremultiplied alpha**.
///
/// Does nothing when `src` is less than 3x3.
///
/// `src` and `dest` dimensions must match.
pub(super) fn diffuse_lighting(
    fe: &DiffuseLighting,
    light_source: LightSource,
    src: ImageRef,
    dest: ImageRefMut,
) {
    debug_assert!(src.width == dest.width && src.height == dest.height);

    let light_factor = |normal: Normal, light_vector: Vector3| {
        let k = if normal.normal.approx_zero() {
            light_vector.z
        } else {
            let normal = normal.scaled(fe.surface_scale());

            normal.dot(&light_vector) / normal.length()
        };

        fe.diffuse_constant() * k
    };

    apply(
        light_source,
        fe.surface_scale(),
        fe.lighting_color(),
        &light_factor,
        calc_diffuse_alpha,
        src,
        dest,
    );
}

/// Renders a specular lighting.
///
/// - `src` pixels can have any alpha method, since only the alpha channel is used.
/// - `dest` will have a **premultiplied alpha**.
///
/// Does nothing when `src` is less than 3x3.
///
/// `src` and `dest` dimensions must match.
pub(super) fn specular_lighting(
    fe: &SpecularLighting,
    light_source: LightSource,
    src: ImageRef,
    dest: ImageRefMut,
) {
    debug_assert!(src.width == dest.width && src.height == dest.height);

    let light_factor =
        |normal: Normal, light_vector: Vector3| specular_factor(fe, normal, light_vector);

    apply(
        light_source,
        fe.surface_scale(),
        fe.lighting_color(),
        &light_factor,
        calc_specular_alpha,
        src,
        dest,
    );
}

fn specular_factor(fe: &SpecularLighting, normal: Normal, light_vector: Vector3) -> f32 {
    let h = light_vector + Vector3::new(0.0, 0.0, 1.0);
    let h_length = h.length();

    if h_length.approx_zero_ulps(ZERO_TOLERANCE_ULPS) {
        return 0.0;
    }

    let k = if normal.normal.approx_zero() {
        let n_dot_h = h.z / h_length;
        specular_power(fe, n_dot_h)
    } else {
        let normal = normal.scaled(fe.surface_scale());

        let n_dot_h = normal.dot(&h) / normal.length() / h_length;
        specular_power(fe, n_dot_h)
    };

    fe.specular_constant() * k
}

fn specular_power(fe: &SpecularLighting, n_dot_h: f32) -> f32 {
    if fe
        .specular_exponent()
        .approx_eq_ulps(&1.0, ZERO_TOLERANCE_ULPS)
    {
        n_dot_h
    } else {
        n_dot_h.powf(fe.specular_exponent())
    }
}

fn apply(
    light_source: LightSource,
    surface_scale: f32,
    lighting_color: Color,
    light_factor: &dyn Fn(Normal, Vector3) -> f32,
    calc_alpha: fn(u8, u8, u8) -> u8,
    src: ImageRef,
    mut dest: ImageRefMut,
) {
    if src.width < NORMAL_KERNEL_SIZE || src.height < NORMAL_KERNEL_SIZE {
        return;
    }

    let mut light_vector = initial_light_vector(light_source);

    let mut calc = |nx, ny, normal: Normal| {
        update_light_vector(light_source, nx, ny, src, surface_scale, &mut light_vector);

        let light_color = light_color(&light_source, lighting_color, light_vector);
        let factor = light_factor(normal, light_vector);

        let pixel = lighting_pixel(light_color, factor, calc_alpha);
        *dest.pixel_at_mut(nx, ny) = pixel;
    };

    apply_normals(src, &mut calc);
}

fn calc_diffuse_alpha(_: u8, _: u8, _: u8) -> u8 {
    u8::MAX
}

fn calc_specular_alpha(r: u8, g: u8, b: u8) -> u8 {
    use core::cmp::max;
    max(max(r, g), b)
}
