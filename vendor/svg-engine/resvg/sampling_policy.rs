use super::ImageRendering;

const MINIFICATION_THRESHOLD: f32 = 0.5;

pub(super) fn filter_quality(rendering_mode: ImageRendering) -> tiny_skia::FilterQuality {
    match rendering_mode {
        ImageRendering::OptimizeQuality | ImageRendering::HighQuality => {
            tiny_skia::FilterQuality::Bicubic
        }
        ImageRendering::OptimizeSpeed | ImageRendering::CrispEdges | ImageRendering::Pixelated => {
            tiny_skia::FilterQuality::Nearest
        }
        ImageRendering::Smooth => tiny_skia::FilterQuality::Bilinear,
    }
}

pub(super) fn uses_skia_minification(transform: tiny_skia::Transform, rendering_mode: ImageRendering) -> bool {
    if !matches!(
        rendering_mode,
        ImageRendering::OptimizeQuality | ImageRendering::HighQuality
    ) {
        return false;
    }
    let (scale_x, scale_y) = transform.get_scale();
    scale_x < MINIFICATION_THRESHOLD || scale_y < MINIFICATION_THRESHOLD
}

pub(super) fn cache_size(
    mut width: u32,
    mut height: u32,
    target_width: u32,
    target_height: u32,
) -> (u32, u32) {
    loop {
        let next_width = width.div_ceil(2);
        let next_height = height.div_ceil(2);
        if next_width < target_width
            || next_height < target_height
            || (next_width == width && next_height == height)
        {
            break;
        }
        (width, height) = (next_width, next_height);
    }
    (width, height)
}
