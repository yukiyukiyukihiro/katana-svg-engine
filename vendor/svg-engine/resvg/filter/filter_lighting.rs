/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{Error, Image, ImageRef, ImageRefMut, IntRect, PixmapExt, PixmapToImageRef, lighting};

pub(super) fn apply_diffuse_lighting(
    fe: &crate::svg_engine::usvg::filter::DiffuseLighting,
    region: IntRect,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    input: Image,
) -> Result<Image, Error> {
    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    let light_source = transform_light_source(fe.light_source(), region, ts);

    lighting::diffuse_lighting(
        fe,
        light_source,
        input.as_ref().as_image_ref(),
        pixmap.as_image_ref_mut(),
    );

    Ok(Image::from_image(pixmap, cs))
}

pub(super) fn apply_specular_lighting(
    fe: &crate::svg_engine::usvg::filter::SpecularLighting,
    region: IntRect,
    cs: crate::svg_engine::usvg::filter::ColorInterpolation,
    ts: crate::svg_engine::usvg::Transform,
    input: Image,
) -> Result<Image, Error> {
    let mut pixmap = tiny_skia::Pixmap::try_create(region.width(), region.height())?;

    let light_source = transform_light_source(fe.light_source(), region, ts);

    lighting::specular_lighting(
        fe,
        light_source,
        input.as_ref().as_image_ref(),
        pixmap.as_image_ref_mut(),
    );

    Ok(Image::from_image(pixmap, cs))
}

/* TODO: do not modify LightSource */
fn transform_light_source(
    mut source: crate::svg_engine::usvg::filter::LightSource,
    region: IntRect,
    ts: crate::svg_engine::usvg::Transform,
) -> crate::svg_engine::usvg::filter::LightSource {
    use crate::svg_engine::usvg::filter::LightSource;
    use std::f32::consts::SQRT_2;

    match &mut source {
        LightSource::DistantLight(..) => {}
        LightSource::PointLight(light) => {
            let mut point = tiny_skia::Point::from_xy(light.x, light.y);
            ts.map_point(&mut point);
            light.x = point.x - region.x() as f32;
            light.y = point.y - region.y() as f32;
            light.z = light.z * (ts.sx * ts.sx + ts.sy * ts.sy).sqrt() / SQRT_2;
        }
        LightSource::SpotLight(light) => {
            transform_spot_light(light, region, ts);
        }
    }

    source
}

fn transform_spot_light(
    light: &mut crate::svg_engine::usvg::filter::SpotLight,
    region: IntRect,
    ts: crate::svg_engine::usvg::Transform,
) {
    let sz = (ts.sx * ts.sx + ts.sy * ts.sy).sqrt() / std::f32::consts::SQRT_2;
    let mut point = tiny_skia::Point::from_xy(light.x, light.y);
    ts.map_point(&mut point);
    light.x = point.x - region.x() as f32;
    light.y = point.y - region.y() as f32;
    light.z *= sz;
    let mut point = tiny_skia::Point::from_xy(light.points_at_x, light.points_at_y);
    ts.map_point(&mut point);
    light.points_at_x = point.x - region.x() as f32;
    light.points_at_y = point.y - region.y() as f32;
    light.points_at_z *= sz;
}
