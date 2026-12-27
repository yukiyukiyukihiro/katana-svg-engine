use crate::markdown::svg_rasterize::{HtmlFontStyle, SvgRasterizeOps as Renderer};

const MISSING_SYMBOL_SIZE: f32 = 11.34;
const REGULAR_WEIGHT: u16 = 400;
const NO_LETTER_SPACING: f32 = 0.0;
const LUCIDA_SYMBOL_WIDTH: f32 = 6.015625;
const APPLE_SYMBOL_WIDTH: f32 = 5.359375;
const WIDTH_TOLERANCE: f32 = 0.02;
const SELECTION_WIDTH_TOLERANCE: f32 = 0.01;
const JAPANESE_SAMPLE_SIZE: f32 = 16.0;
const OSAKA_SAMPLE_WIDTH: f32 = 64.0;
const LONG_SAMPLE_LENGTH: usize = 42;
const LONG_SAMPLE_SIZE: f32 = 11.76;
const LONG_SAMPLE_WIDTH: f32 = 246.96875;
const EMPTY_FACE_COUNT: usize = 0;

#[test]
fn missing_symbol_uses_native_fallback_in_both_paint_and_measurement() -> Result<(), String> {
    let size = MISSING_SYMBOL_SIZE;
    let family = "Helvetica Neue, Arial, Hiragino Kaku Gothic ProN, sans-serif";
    let sample = "▸";
    let width = |name| {
        Renderer::measure_html_text(sample, name, size, 400, false, 0.0, None)
            .map_err(|error| error.to_string())
    };
    let actual = width(family)?;
    assert!(
        (actual - width("Lucida Grande")?).abs() < SELECTION_WIDTH_TOLERANCE,
        "{actual}"
    );
    assert!(
        (actual - LUCIDA_SYMBOL_WIDTH).abs() < WIDTH_TOLERANCE,
        "{actual}"
    );
    let style = marker_style(family, size);
    let runs = Renderer::html_text_paint_runs(sample, style).ok_or("no paint runs")?;
    let run = runs.first().ok_or("no marker")?;
    assert_eq!(run.text, sample);
    assert_eq!(run.family, "Lucida Grande");
    assert_eq!(actual, width(&run.family)?);
    assert!((width("Apple Symbols")? - APPLE_SYMBOL_WIDTH).abs() < WIDTH_TOLERANCE);
    Ok(())
}

#[test]
fn japanese_initial_and_authored_families_are_distinct() {
    for (css, expected) in [
        (None, Some("Hiragino Kaku Gothic ProN, sans-serif")),
        (Some("SERIF"), Some("Hiragino Mincho ProN, serif")),
        (
            Some("sans-serif"),
            Some("Hiragino Kaku Gothic ProN, sans-serif"),
        ),
        (Some("monospace"), Some("Osaka-Mono, monospace")),
        (Some("system-ui"), None),
        (Some("A Serif"), None),
        (
            Some("Arial, serif, monospace"),
            Some("Arial, Hiragino Mincho ProN, serif, Osaka-Mono, monospace"),
        ),
        (Some("Arial"), None),
        (Some("'monospace'"), None),
        (
            Some("Times, 'serif, extra', Monospace"),
            Some("Times, 'serif, extra', Osaka-Mono, monospace"),
        ),
    ] {
        let family = Renderer::resolve_html_font_family(css, Some("JA-jp"));
        assert_eq!(family.as_deref(), expected);
    }
}

#[test]
fn other_languages_do_not_apply_japanese_defaults() {
    for lang in ["en", "zh-Hans", "ko", "jax", ""] {
        for family in [None, Some("serif"), Some("sans-serif"), Some("monospace")] {
            assert_eq!(Renderer::resolve_html_font_family(family, Some(lang)), None);
        }
    }
    let expected = super::preferred_japanese().then_some(super::GOTHIC);
    assert_eq!(
        Renderer::resolve_html_font_family(None, None).as_deref(),
        expected
    );
}

#[test]
fn absent_monospace_does_not_introduce_a_face() {
    let mut database = resvg::usvg::fontdb::Database::new();
    super::identify_monospace(&mut database);
    assert_eq!(database.faces().count(), EMPTY_FACE_COUNT);
}

fn osaka_mono_available() -> bool {
    use objc2_core_foundation::{CFArray, CFRetained, CFString};
    use objc2_core_text::CTFontManagerCopyAvailablePostScriptNames;

    /* WHY: 利用可否の確認で未導入のフォントを有効化すると、描画側の検査条件まで変わる。 */
    /* WHY: SAFETY: このAPIが返す配列の各要素はPostScript名を表すCFString。 */
    let names: CFRetained<CFArray<CFString>> =
        unsafe { CFRetained::cast_unchecked(CTFontManagerCopyAvailablePostScriptNames()) };
    let expected = CFString::from_str("Osaka-Mono");
    (0..names.len())
        .filter_map(|index| names.get(index))
        .any(|name| *name == *expected)
}

#[test]
fn japanese_monospace_paints_with_the_measured_face() -> Result<(), String> {
    let family = Renderer::resolve_html_font_family(Some("monospace"), Some("ja"))
        .ok_or("missing family")?;
    let osaka = osaka_mono_available();
    let style = HtmlFontStyle {
        family: &family,
        size: JAPANESE_SAMPLE_SIZE,
        weight: REGULAR_WEIGHT,
        italic: false,
        language: Some("ja"),
    };
    let sample = "1234AaZz";
    let runs = Renderer::html_text_paint_runs(sample, style).ok_or("no paint run")?;
    let run = runs.first().ok_or("empty run")?;
    let width = measure_japanese_text(sample, &family, JAPANESE_SAMPLE_SIZE)?;
    assert_eq!(run.text, sample);
    assert_eq!(
        width,
        measure_japanese_text(sample, &run.family, JAPANESE_SAMPLE_SIZE)?
    );
    verify_monospace_widths(&run.family, &family, width, osaka)?;
    Ok(())
}

fn verify_monospace_widths(
    run_family: &str,
    requested_family: &str,
    width: f32,
    osaka_available: bool,
) -> Result<(), String> {
    if osaka_available {
        assert_eq!(run_family, "Osaka-Mono");
        assert_eq!(width, OSAKA_SAMPLE_WIDTH);
        let long = "a".repeat(LONG_SAMPLE_LENGTH);
        let actual = measure_japanese_text(&long, requested_family, LONG_SAMPLE_SIZE)?;
        assert!(
            (actual - LONG_SAMPLE_WIDTH).abs() < WIDTH_TOLERANCE,
            "{actual}"
        );
    } else {
        assert_eq!(
            width,
            measure_japanese_text("1234AaZz", "monospace", JAPANESE_SAMPLE_SIZE)?
        );
    }
    Ok(())
}

fn measure_japanese_text(text: &str, family: &str, size: f32) -> Result<f32, String> {
    Renderer::measure_html_text(
        text,
        family,
        size,
        REGULAR_WEIGHT,
        false,
        NO_LETTER_SPACING,
        None,
    )
    .map_err(|err| err.to_string())
}

fn marker_style(family: &str, size: f32) -> HtmlFontStyle<'_> {
    HtmlFontStyle {
        family,
        size,
        weight: REGULAR_WEIGHT,
        italic: false,
        language: Some("ja"),
    }
}
