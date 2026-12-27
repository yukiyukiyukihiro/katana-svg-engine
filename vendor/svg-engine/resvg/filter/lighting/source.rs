/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::super::{f32_bound, filter_pixel::HALF_CHANNEL_STEP};
use super::geometry::Vector3;
use super::{Color, ImageRef, LightSource};
use rgb::RGBA8;

fn scale_channel(x: u8, factor: f32) -> u8 {
    (f32_bound(0.0, x as f32 * factor, f32::from(u8::MAX)) + HALF_CHANNEL_STEP) as u8
}

pub(super) fn update_light_vector(
    source: LightSource,
    nx: u32,
    ny: u32,
    src: ImageRef,
    surface_scale: f32,
    light_vector: &mut Vector3,
) {
    match source {
        LightSource::DistantLight(_) => {}
        LightSource::PointLight(ref light) => {
            *light_vector =
                point_light_vector(light.x, light.y, light.z, nx, ny, src, surface_scale);
        }
        LightSource::SpotLight(ref light) => {
            *light_vector =
                point_light_vector(light.x, light.y, light.z, nx, ny, src, surface_scale);
        }
    }
}

pub(super) fn lighting_pixel(color: Color, factor: f32, calc_alpha: fn(u8, u8, u8) -> u8) -> RGBA8 {
    let compute = |x| scale_channel(x, factor);
    let r = compute(color.red);
    let g = compute(color.green);
    let b = compute(color.blue);
    let a = calc_alpha(r, g, b);
    RGBA8 { b, g, r, a }
}

pub(super) fn initial_light_vector(light_source: LightSource) -> Vector3 {
    /* WHY: 平行光源の向きは画素の位置に依存しないため先に求める。 */
    match light_source {
        LightSource::DistantLight(light) => {
            let azimuth = light.azimuth.to_radians();
            let elevation = light.elevation.to_radians();
            Vector3::new(
                azimuth.cos() * elevation.cos(),
                azimuth.sin() * elevation.cos(),
                elevation.sin(),
            )
        }
        _ => Vector3::new(1.0, 1.0, 1.0),
    }
}

fn point_light_vector(
    x: f32,
    y: f32,
    z: f32,
    nx: u32,
    ny: u32,
    src: ImageRef,
    surface_scale: f32,
) -> Vector3 {
    let nz = src.alpha_at(nx, ny) as f32 / f32::from(u8::MAX) * surface_scale;
    let origin = Vector3::new(x, y, z);
    let v = origin - Vector3::new(nx as f32, ny as f32, nz);
    v.normalized().unwrap_or(v)
}

pub(super) fn light_color(
    light: &LightSource,
    lighting_color: Color,
    light_vector: Vector3,
) -> Color {
    match *light {
        LightSource::DistantLight(_) | LightSource::PointLight(_) => lighting_color,
        LightSource::SpotLight(ref light) => {
            let origin = Vector3::new(light.x, light.y, light.z);
            let direction = Vector3::new(light.points_at_x, light.points_at_y, light.points_at_z);
            let direction = direction - origin;
            let direction = direction.normalized().unwrap_or(direction);
            let minus_l_dot_s = -light_vector.dot(&direction);
            if minus_l_dot_s <= 0.0 {
                return Color::black();
            }

            if let Some(limiting_cone_angle) = light.limiting_cone_angle {
                if minus_l_dot_s < limiting_cone_angle.to_radians().cos() {
                    return Color::black();
                }
            }

            let factor = minus_l_dot_s.powf(light.specular_exponent.get());
            let compute = |x| scale_channel(x, factor);

            Color::new_rgb(
                compute(lighting_color.red),
                compute(lighting_color.green),
                compute(lighting_color.blue),
            )
        }
    }
}
