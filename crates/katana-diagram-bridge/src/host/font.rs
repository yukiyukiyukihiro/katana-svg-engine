use katana_svg_engine::markdown::svg_rasterize::{
    SvgRasterizeOps, SvgTextFragmentLayout, SvgTextRunMetrics,
};
pub const MAX_FRAGMENT_COUNT: u32 = 4096;
const MIN_FONT_WEIGHT: f64 = 1.0;
const MAX_FONT_WEIGHT: f64 = 1000.0;
const CSS_LAYOUT_SUBPIXEL_SCALE: f64 = 64.0;

fn measure_font_text(
    request: &FontMeasureRequest,
    text: &str,
) -> Result<f32, katana_svg_engine::markdown::svg_rasterize::SvgRasterizeError> {
    katana_svg_engine::markdown::svg_rasterize::SvgRasterizeOps::measure_html_text(
        text,
        &request.family,
        request.size,
        request.weight,
        request.italic,
        0.0,
        None,
    )
}

pub struct FontMeasureRequest {
    pub text: String,
    pub family: String,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
}

impl FontMeasureRequest {
    pub fn font_size(original: f64, allow_zero: bool) -> Option<f32> {
        let size = original as f32;
        /* WHY: 正数の丸めによるゼロは、明示したサイズ0と区別する。 */
        (size.is_finite() && (size > 0.0 || (allow_zero && original == 0.0))).then_some(size)
    }

    pub fn font_weight(value: f64) -> Option<u16> {
        (MIN_FONT_WEIGHT..=MAX_FONT_WEIGHT)
            .contains(&value)
            .then_some(value as u16)
    }

    pub fn css_width(&self) -> Option<f64> {
        let width = measure_text(self, &self.text)?;
        Some((width * CSS_LAYOUT_SUBPIXEL_SCALE).ceil() / CSS_LAYOUT_SUBPIXEL_SCALE)
    }
    pub fn canvas_width(&self, segments: Option<&[String]>) -> Option<f64> {
        if let Some(parts) = segments
            && (parts.len() > self.text.chars().count()
                || parts.iter().any(String::is_empty)
                || parts.concat() != self.text)
        {
            return None;
        }
        measure_width(self, segments.unwrap_or_default())
    }
    pub fn svg_metrics(&self) -> Result<SvgTextRunMetrics, &'static str> {
        SvgRasterizeOps::measure_svg_text_metrics(
            &self.text,
            &self.family,
            self.size,
            self.weight,
            self.italic,
        )
        .map_err(|_| "SVG font metric measurement failed")
    }
    pub fn x_height(&self) -> Result<Option<f32>, &'static str> {
        SvgRasterizeOps::measure_svg_font_x_height(
            &self.family,
            self.size,
            self.weight,
            self.italic,
        )
        .map_err(|_| "SVG font x-height measurement failed")
    }
    pub fn fragment_layout(
        &self,
        fragments: &[String],
    ) -> Result<Option<SvgTextFragmentLayout>, &'static str> {
        if fragments.len() > MAX_FRAGMENT_COUNT as usize {
            return Ok(None);
        }
        SvgRasterizeOps::measure_svg_fragment_layout(
            fragments,
            &self.family,
            self.size,
            self.weight,
            self.italic,
        )
        .map_err(|_| "SVG fragment layout measurement failed")
    }

    pub fn metric_properties(
        metrics: SvgTextRunMetrics,
    ) -> impl Iterator<Item = (&'static str, f64)> {
        [
            ("advance", f64::from(metrics.advance)),
            ("ascent", f64::from(metrics.ascent)),
            ("descent", f64::from(metrics.descent)),
        ]
        .into_iter()
        .chain(metrics.ink_bounds.into_iter().flat_map(|bounds| {
            ["inkLeft", "inkTop", "inkRight", "inkBottom"]
                .into_iter()
                .zip(bounds)
        }))
        .chain(
            metrics
                .layout_ascent
                .map(|v| ("layoutAscent", f64::from(v))),
        )
    }
}
fn measure_width(request: &FontMeasureRequest, segments: &[String]) -> Option<f64> {
    let width = if segments.is_empty() {
        measure_text(request, &request.text)
    } else {
        segments.iter().try_fold(0.0_f64, |total, segment| {
            Some(total + measure_text(request, segment)?)
        })
    }?;
    (width.is_finite() && width >= 0.0).then_some(width)
}

fn measure_text(request: &FontMeasureRequest, text: &str) -> Option<f64> {
    let width = measure_font_text(request, text).ok()?;
    let width = f64::from(width);
    (width.is_finite() && width >= 0.0).then_some(width)
}
