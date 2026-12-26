use super::PreparedSpan;
use skia_safe::Point as SkiaPoint;

pub(super) fn apply_run_origin_snap(
    span: &PreparedSpan,
    positions: &mut [SkiaPoint],
    raster_scale: f32,
) {
    let Some(origin) = positions.first() else {
        return;
    };
    let Some(device_scale) = run_origin_device_scale(span, raster_scale) else {
        return;
    };
    let x_delta = run_origin_axis_delta(origin.x, device_scale).unwrap_or(0.0);
    let y_delta = run_origin_axis_delta(origin.y, device_scale).unwrap_or(0.0);
    for position in positions {
        position.x += x_delta;
        position.y += y_delta;
    }
}

fn run_origin_device_scale(span: &PreparedSpan, raster_scale: f32) -> Option<f32> {
    let alignment = span.x_alignment?;
    if alignment.layout.is_some() {
        return None;
    }
    let css_scale = alignment.origin_snap_css_scale?;
    let device_scale = raster_scale / css_scale;
    if !device_scale.is_finite() || device_scale <= 0.0 {
        return None;
    }
    Some(device_scale)
}

fn run_origin_axis_delta(origin: f32, device_scale: f32) -> Option<f32> {
    if !origin.is_finite() {
        return None;
    }
    let css_origin = origin / device_scale;
    let snapped_origin = super::super::anchor::trunc_layout_unit(css_origin)?;
    Some((snapped_origin - css_origin) * device_scale)
}
