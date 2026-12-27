use crate::svg_engine::usvg::ImageRendering;
use skia_safe::{AlphaType, ColorType, Image, ImageInfo, M44, Matrix, SamplingOptions};

#[path = "sampling_policy.rs"]
mod sampling_policy;
use sampling_policy::{cache_size, filter_quality, uses_skia_minification};

pub(super) fn render_raster(
    raster: &tiny_skia::Pixmap,
    transform: tiny_skia::Transform,
    rendering_mode: ImageRendering,
    is_bitmap_glyph: bool,
    pixmap: &mut tiny_skia::PixmapMut,
) -> Option<()> {
    if !is_bitmap_glyph && render_with_skia_sampling(raster, transform, rendering_mode, pixmap) {
        return Some(());
    }
    let rect = tiny_skia::Size::from_wh(raster.width() as f32, raster.height() as f32)?
        .to_rect(0.0, 0.0)?;
    let pattern = tiny_skia::Pattern::new(
        raster.as_ref(),
        tiny_skia::SpreadMode::Pad,
        filter_quality(rendering_mode),
        1.0,
        tiny_skia::Transform::default(),
    );
    let mut paint = tiny_skia::Paint::default();
    paint.shader = pattern;
    pixmap.fill_rect(rect, &paint, transform, None);
    Some(())
}

fn render_with_skia_sampling(
    raster: &tiny_skia::Pixmap,
    transform: tiny_skia::Transform,
    rendering_mode: ImageRendering,
    destination: &mut tiny_skia::PixmapMut,
) -> bool {
    if !uses_skia_minification(transform, rendering_mode) {
        return false;
    }
    render_scaled_image(
        transform,
        destination,
        scaled_raster(raster, transform),
    )
}

fn render_scaled_image(
    transform: tiny_skia::Transform,
    destination: &mut tiny_skia::PixmapMut,
    scaled: Option<(Image, f32, f32)>,
) -> bool {
    let Some((image, scale_x, scale_y)) = scaled else {
        return false;
    };
    paint_scaled_image(&image, transform, scale_x, scale_y, destination).is_some()
}

fn scaled_raster(
    raster: &tiny_skia::Pixmap,
    transform: tiny_skia::Transform,
) -> Option<(Image, f32, f32)> {
    let info = premultiplied_info(raster.width(), raster.height());
    let original = skia_safe::images::raster_from_data(
        &info,
        skia_safe::Data::new_copy(raster.data()),
        info.min_row_bytes(),
    )?;
    let (sx, sy) = transform.get_scale();
    let target_width = ((raster.width() as f32 * sx).round() as u32).max(1);
    let target_height = ((raster.height() as f32 * sy).round() as u32).max(1);
    let (width, height) = cache_size(raster.width(), raster.height(), target_width, target_height);
    if width == raster.width() && height == raster.height() {
        return Some((original, 1.0, 1.0));
    }
    let image = resample_image(&original, width, height)?;
    Some((
        image,
        raster.width() as f32 / width as f32,
        raster.height() as f32 / height as f32,
    ))
}

fn resample_image(original: &Image, width: u32, height: u32) -> Option<Image> {
    let target_info = premultiplied_info(width, height);
    let mut pixels = vec![0; target_info.compute_byte_size(target_info.min_row_bytes())];
    let scale_succeeded = {
        let mut target =
            skia_safe::Pixmap::new(&target_info, &mut pixels, target_info.min_row_bytes())?;
        let sampling = SamplingOptions::new(
            skia_safe::FilterMode::Linear,
            skia_safe::MipmapMode::Nearest,
        );
        original.peek_pixels()?.scale_pixels(&mut target, sampling)
    };
    finish_resample(target_info, pixels, scale_succeeded)
}

fn finish_resample(
    target_info: ImageInfo,
    pixels: Vec<u8>,
    scale_succeeded: bool,
) -> Option<Image> {
    if !scale_succeeded {
        return None;
    }
    skia_safe::images::raster_from_data(
        &target_info,
        skia_safe::Data::new_copy(&pixels),
        target_info.min_row_bytes(),
    )
}

fn paint_scaled_image(
    image: &Image,
    transform: tiny_skia::Transform,
    scale_x: f32,
    scale_y: f32,
    destination: &mut tiny_skia::PixmapMut,
) -> Option<()> {
    let info = premultiplied_info(destination.width(), destination.height());
    let mut surface = skia_safe::surfaces::wrap_pixels(
        &info,
        destination.data_mut(),
        info.min_row_bytes(),
        None,
    )?;
    let matrix = Matrix::new_all(
        transform.sx * scale_x,
        transform.kx * scale_y,
        transform.tx,
        transform.ky * scale_x,
        transform.sy * scale_y,
        transform.ty,
        0.0,
        0.0,
        1.0,
    );
    let sampling = SamplingOptions::new(skia_safe::FilterMode::Linear, skia_safe::MipmapMode::None);
    let canvas = surface.canvas();
    canvas.set_matrix(&M44::from(&matrix));
    canvas.draw_image_with_sampling_options(image, (0.0, 0.0), sampling, None);
    Some(())
}

fn premultiplied_info(width: u32, height: u32) -> ImageInfo {
    ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Premul,
        None,
    )
}

#[cfg(test)]
#[path = "image_sampling_tests.rs"]
mod tests;

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!("../../../src/svg_engine_image_sampling_failure_tests.rs");
