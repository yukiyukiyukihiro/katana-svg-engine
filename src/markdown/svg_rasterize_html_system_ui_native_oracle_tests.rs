use super::{HtmlFontStyle, JAPANESE, SvgRasterizeOps, TextSpacingTrim, painted_face};

const REGULAR_WEIGHT: u16 = 400;
const BOLD_WEIGHT: u16 = 700;

/* WHY: 言語未指定や英語文書の漢字は、OSの優先言語により日本語と中国語で選択が異なる。 */
pub(super) fn core_text_face(style: HtmlFontStyle<'_>, character: &str) -> String {
    use objc2_core_foundation::{CFRange, CFString};
    use objc2_core_text::{CTFont, CTFontUIFontType};

    let kind = match style.weight {
        REGULAR_WEIGHT => CTFontUIFontType::System,
        BOLD_WEIGHT => CTFontUIFontType::EmphasizedSystem,
        _ => unreachable!(),
    };
    let size = SvgRasterizeOps::effective_html_font_size(style.size);
    let language = style.language.map(CFString::from_str);
    let text = CFString::from_str(character);
    let range = CFRange {
        location: 0,
        length: text.length(),
    };
    /* SAFETY: 文字列全体の有効な範囲と保持済みの言語を渡し、OSの選択を直接照会する。 */
    unsafe {
        let base =
            CTFont::new_ui_font_for_language(kind, size.into(), language.as_deref()).unwrap();
        base.for_string_with_language(&text, range, language.as_deref())
            .post_script_name()
            .to_string()
    }
}

pub(super) fn compare_paint_metrics(
    text: &str,
    unset: HtmlFontStyle<'_>,
    localized: HtmlFontStyle<'_>,
    name: &str,
) {
    let paint = SvgRasterizeOps::html_text_paint_runs(text, unset).unwrap();
    let expected = SvgRasterizeOps::html_text_paint_runs(text, localized).unwrap();
    assert_eq!(paint.len(), expected.len());
    if text == JAPANESE {
        assert_eq!(painted_face(&paint[0].family), name);
    }
    for (actual, control) in paint.iter().zip(expected) {
        assert_eq!(actual.text, control.text);
        assert_eq!(actual.family, control.family);
    }
    let advance = |s| {
        SvgRasterizeOps::native_html_text_advance(text, s, 0.0, None, TextSpacingTrim::Normal)
            .unwrap()
    };
    assert_eq!(advance(unset), advance(localized));
    let metrics = |s| SvgRasterizeOps::html_line_metrics_for_style(text, s).unwrap();
    assert_eq!(metrics(unset), metrics(localized));
}
