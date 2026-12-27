use std::sync::Arc;

use harfrust::{Font, ShaperFont};

use super::{
    FontOpticalSizing, Glyph, ResolvedFont, shape_visual_runs, shaping_features, shaping_variations,
};
use crate::svg_engine::usvg::FontVariation;

/* WHY: 短いASCIIで軸を持たない書体は、可変軸のインスタンスを作らずキャッシュ済みの書体を使う。 */
const MAX_STATIC_ASCII_RUN_BYTES: usize = 64;

pub(super) fn prefers_static_instance(
    text: &str,
    small_caps: bool,
    variable_font: impl FnOnce() -> bool,
) -> bool {
    if text.is_empty()
        || text.len() > MAX_STATIC_ASCII_RUN_BYTES
        || !text
            .bytes()
            .all(|byte| byte == b' ' || byte.is_ascii_graphic())
        || small_caps
    {
        return false;
    }
    /* WHY: 軸を持たない書体では、CSSが渡すウェイトなどの指定値は字形の可変軸に適用されない。 */
    !variable_font()
}

pub(super) fn shape(
    base: &Font,
    text: &str,
    font: &Arc<ResolvedFont>,
    small_caps: bool,
    apply_kerning: bool,
    variations: &[FontVariation],
    size: f32,
    optical_sizing: FontOpticalSizing,
) -> Option<Vec<Glyph>> {
    let direct = prefers_static_instance(text, small_caps, || !base.axes().is_empty());
    let instance = if direct {
        None
    } else {
        let axes = shaping_variations(variations, font, size, optical_sizing);
        (!axes.is_empty()).then(|| base.instance_builder().variations(axes).build())
    };
    let shaper = ShaperFont::new(instance.as_ref().unwrap_or(base));
    let features = shaping_features(small_caps, apply_kerning);
    shape_visual_runs(&shaper, text, font, size, &features)
}

#[cfg(test)]
mod tests {
    use super::{MAX_STATIC_ASCII_RUN_BYTES, prefers_static_instance};
    #[test]
    fn accepts_short_ascii_graphic_runs_and_space() {
        assert!(prefers_static_instance("AWS 2026", false, || false));
        assert!(prefers_static_instance(
            &"A".repeat(MAX_STATIC_ASCII_RUN_BYTES),
            false,
            || false,
        ));
    }

    #[test]
    fn rejects_empty_non_ascii_control_and_long_runs() {
        assert!(!prefers_static_instance("", false, || false));
        assert!(!prefers_static_instance("日本語", false, || false));
        assert!(!prefers_static_instance("A\nB", false, || false));
        assert!(!prefers_static_instance(
            &"A".repeat(MAX_STATIC_ASCII_RUN_BYTES + 1),
            false,
            || false,
        ));
    }

    #[test]
    fn rejects_small_caps_and_fonts_with_actual_variation_axes() {
        assert!(!prefers_static_instance("ASCII", true, || false));
        assert!(!prefers_static_instance("ASCII", false, || true));
    }
}
