use super::{ImageRendering, cache_size, render_raster, render_with_skia_sampling, scaled_raster};

const SOURCE_SIDE: u32 = 16;
const TARGET_SIDE: u32 = 4;
const REDUCTION: f32 = TARGET_SIDE as f32 / SOURCE_SIDE as f32;
const CHANNELS: usize = 4;
const WHITE_INTERVAL: usize = 3;
const OPAQUE: u8 = u8::MAX;

#[test]
fn anisotropic_shrink_keeps_original_when_other_axis_cannot_shrink() -> Result<(), String> {
    let source = tiny_skia::Pixmap::new(100, 20).ok_or("source allocation failed")?;
    let transform = tiny_skia::Transform::from_scale(0.1, 1.0);
    let (image, scale_x, scale_y) = scaled_raster(&source, transform).ok_or("scaling failed")?;
    assert_eq!((image.width(), image.height()), (100, 20));
    assert_eq!((scale_x, scale_y), (1.0, 1.0));
    Ok(())
}

#[test]
fn bitmap_glyph_uses_bicubic_while_authored_image_uses_skia() -> Result<(), String> {
    let source = sampling_test_source()?;
    let glyph = sampling_test_render(&source, true)?;
    let image = sampling_test_render(&source, false)?;
    let mut skia =
        tiny_skia::Pixmap::new(TARGET_SIDE, TARGET_SIDE).ok_or("skia allocation failed")?;
    assert!(render_with_skia_sampling(
        &source,
        tiny_skia::Transform::from_scale(REDUCTION, REDUCTION),
        ImageRendering::OptimizeQuality,
        &mut skia.as_mut()
    ));
    assert_eq!(image.data(), skia.data());
    assert_ne!(glyph.data(), skia.data());
    Ok(())
}

fn sampling_test_source() -> Result<tiny_skia::Pixmap, String> {
    let mut source =
        tiny_skia::Pixmap::new(SOURCE_SIDE, SOURCE_SIDE).ok_or("source allocation failed")?;
    for (index, pixel) in source
        .data_mut()
        .as_chunks_mut::<CHANNELS>()
        .0
        .iter_mut()
        .enumerate()
    {
        *pixel = if index % WHITE_INTERVAL == 0 {
            [OPAQUE; CHANNELS]
        } else {
            [0, 0, 0, OPAQUE]
        };
    }
    Ok(source)
}

fn sampling_test_render(
    source: &tiny_skia::Pixmap,
    glyph: bool,
) -> Result<tiny_skia::Pixmap, String> {
    let mut image =
        tiny_skia::Pixmap::new(TARGET_SIDE, TARGET_SIDE).ok_or("image allocation failed")?;
    render_raster(
        source,
        tiny_skia::Transform::from_scale(REDUCTION, REDUCTION),
        ImageRendering::OptimizeQuality,
        glyph,
        &mut image.as_mut(),
    )
    .ok_or("image render failed")?;
    Ok(image)
}

#[test]
fn cache_level_remains_at_least_as_large_as_both_target_axes() {
    assert_eq!(cache_size(101, 51, 20, 10), (26, 13));
    assert_eq!(cache_size(101, 51, 20, 30), (101, 51));
    assert_eq!(cache_size(101, 51, 1, 1), (1, 1));
}

#[test]
fn explicit_nearest_modes_are_not_replaced() -> Result<(), String> {
    let source = tiny_skia::Pixmap::new(100, 20).ok_or("source allocation failed")?;
    let mut target = tiny_skia::Pixmap::new(100, 20).ok_or("target allocation failed")?;
    let transform = tiny_skia::Transform::from_scale(0.1, 0.25);
    assert!(!render_with_skia_sampling(
        &source,
        transform,
        ImageRendering::CrispEdges,
        &mut target.as_mut(),
    ));
    Ok(())
}

#[test]
fn general_transform_and_transparent_alpha_are_supported() -> Result<(), String> {
    let mut source =
        tiny_skia::Pixmap::new(SOURCE_SIDE, SOURCE_SIDE).ok_or("source allocation failed")?;
    let pixels = source.data_mut().as_chunks_mut::<CHANNELS>().0;
    for pixel in pixels.iter_mut().take(8 * 16) {
        pixel.copy_from_slice(&[0, 0, 0, 0]);
    }
    for pixel in pixels.iter_mut().skip(8 * 16) {
        pixel.copy_from_slice(&[0, 0, 255, 255]);
    }
    let mut target = tiny_skia::Pixmap::new(32, 32).ok_or("target allocation failed")?;
    let transform = tiny_skia::Transform::from_row(0.2, 0.1, -0.1, 0.2, 0.2, 2.0);
    assert!(render_with_skia_sampling(
        &source,
        transform,
        ImageRendering::OptimizeQuality,
        &mut target.as_mut(),
    ));
    let pixels = target.data().as_chunks::<CHANNELS>().0;
    assert!(pixels.iter().any(|pixel| pixel[3] == 0));
    assert!(pixels.iter().any(|pixel| pixel[3] > 0));
    assert!(
        pixels
            .iter()
            .all(|pixel| pixel[0] == 0 && pixel[2] == pixel[3])
    );
    Ok(())
}
