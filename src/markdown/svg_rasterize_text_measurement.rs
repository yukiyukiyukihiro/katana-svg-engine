use super::{HtmlTextMeasure, SvgRasterizeError, TextSpacingTrim};

pub(in super::super) fn measure_html_text(
    text: &str,
    font_family: &str,
    font_size: f32,
    font_weight: u16,
    italic: bool,
    letter_spacing: f32,
    font_feature_settings: Option<&str>,
) -> Result<f32, SvgRasterizeError> {
    measure_html_text_with_trim(
        text,
        font_family,
        font_size,
        (font_weight, italic),
        letter_spacing,
        font_feature_settings,
        TextSpacingTrim::Normal,
    )
}

fn measure_html_text_with_trim(
    text: &str,
    font_family: &str,
    font_size: f32,
    font_style: (u16, bool),
    letter_spacing: f32,
    font_feature_settings: Option<&str>,
    trim: TextSpacingTrim,
) -> Result<f32, SvgRasterizeError> {
    HtmlTextMeasure::new(
        font_family,
        font_size,
        font_style,
        letter_spacing,
        font_feature_settings,
    )
    .with_trim(trim)
    .measure(text)
}

#[cfg(any(test, feature = "test-support"))]
pub(in super::super) fn measure_html_text_with_cache_status(
    text: &str,
    font_family: &str,
    font_size: f32,
    font_weight: u16,
    italic: bool,
    letter_spacing: f32,
    font_feature_settings: Option<&str>,
) -> Result<(f32, bool), SvgRasterizeError> {
    HtmlTextMeasure {
        font_family,
        font_size,
        font_weight,
        italic,
        letter_spacing,
        font_feature_settings,
        trim: TextSpacingTrim::Normal,
    }
    .measure_with_status(text)
}
