use super::super::super::HtmlGlyphRasterizer;
use resvg::usvg::fontdb::{Database, ID, Weight};
use skia_safe::{Font, FontHinting, FontMgr, Paint, Typeface};
use skrifa::{FontRef, MetadataProvider, prelude::Size};

#[path = "svg_rasterize_html_glyph_font_baseline_tests.rs"]
mod font_baseline_tests;

const FAMILIES: [&str; 2] = ["Helvetica", "Trebuchet MS"];
const WEIGHTS: [Weight; 2] = [Weight::NORMAL, Weight::BOLD];
const SIZES: [f32; 4] = [12.0, 14.0, 16.0, 18.0];
const METRIC_COUNT: usize = 7;
const METRIC_TOLERANCE: f32 = 0.0001;
const USVG_X_HEIGHT_RATIO: f32 = 0.45;
const HALF_METRIC: f32 = 0.5;
const METRIC_SET_COUNT: usize = 3;

#[derive(Clone, Copy)]
struct MetricSet {
    size: f32,
    values: [f32; METRIC_COUNT],
    x_glyph_height: Option<f32>,
}

fn skia_metrics(typeface: &Typeface, size: f32) -> MetricSet {
    let font = diagnostic_font(typeface, size);
    let (_, metrics) = font.metrics();
    let mut paint = Paint::default();
    paint.set_argb(super::super::OPAQUE_ALPHA, 0, 0, 0);
    let x_height = font.measure_str("x", Some(&paint)).1.height();
    let values = metric_values(
        -metrics.ascent,
        -metrics.descent,
        metrics.x_height,
        metrics.cap_height,
    );
    MetricSet {
        size,
        values,
        x_glyph_height: Some(x_height),
    }
}

fn metric_values(ascent: f32, descent: f32, x_height: f32, cap_height: f32) -> [f32; METRIC_COUNT] {
    [
        ascent,
        descent,
        x_height,
        cap_height,
        ascent * HALF_METRIC,
        x_height * HALF_METRIC,
        (ascent + descent) * HALF_METRIC,
    ]
}

fn diagnostic_font(typeface: &Typeface, size: f32) -> Font {
    let mut font = Font::new(typeface.clone(), size);
    font.set_subpixel(true)
        .set_linear_metrics(true)
        .set_baseline_snap(true)
        .set_hinting(FontHinting::Normal)
        .set_edging(skia_safe::font::Edging::SubpixelAntiAlias);
    font
}

fn scaled_skrifa(metrics: MetricSet, size: f32) -> MetricSet {
    let scale = size / metrics.size;
    MetricSet {
        size,
        values: metrics.values.map(|value| value * scale),
        x_glyph_height: metrics.x_glyph_height.map(|value| value * scale),
    }
}

fn assert_finite(sets: [MetricSet; METRIC_SET_COUNT]) -> Result<(), String> {
    if sets.iter().flat_map(|set| set.values).all(f32::is_finite)
        && sets.iter().all(|set| {
            set.x_glyph_height
                .map(|value| value.is_finite())
                .unwrap_or(true)
        })
    {
        Ok(())
    } else {
        Err("font metrics contained a non-finite value".to_string())
    }
}

fn assert_metric_close(cached: MetricSet, system: MetricSet) -> Result<(), String> {
    if cached
        .values
        .iter()
        .zip(system.values)
        .all(|(file, coretext)| (file - coretext).abs() <= METRIC_TOLERANCE)
        && match (cached.x_glyph_height, system.x_glyph_height) {
            (Some(file), Some(coretext)) => (file - coretext).abs() <= METRIC_TOLERANCE,
            _ => true,
        }
    {
        Ok(())
    } else {
        Err("cached and CoreText metrics differ beyond tolerance".to_string())
    }
}

#[path = "svg_rasterize_html_glyph_font_metrics_baseline_tests.rs"]
mod baseline_tests;
