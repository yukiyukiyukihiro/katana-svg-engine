#[cfg(target_os = "macos")]
use super::canonical_font_source_path;
use super::{
    build_html_font_db, cjk_fallback_font_paths, load_font_paths, load_font_paths_once,
    paths_for_font_family,
};
use crate::markdown::svg_rasterize::font::BUNDLED_SANS_SERIF_FONT;
use crate::markdown::svg_rasterize::font::html::request::HtmlFontRequest;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
#[test]
fn system_ui_cjk_uses_the_native_interface_face() -> Result<(), String> {
    use crate::markdown::svg_rasterize::SvgRasterizeOps;
    let runs = SvgRasterizeOps::html_text_font_runs("名称", "system-ui", 400, false)
        .ok_or("system UI font runs are missing")?;
    assert_eq!(
        runs,
        vec![(
            ".Hiragino Kaku Gothic Interface".to_string(),
            "名称".to_string()
        )]
    );
    let width =
        SvgRasterizeOps::measure_html_text("名称", "system-ui", 16.0, 400, false, 0.0, None)
            .map_err(|error| format!("{error:?}"))?;
    assert!((width - 32000.0 / 1083.0).abs() < 0.001);
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn system_cjk_fallback_preserves_explicit_author_family() -> Result<(), String> {
    use crate::markdown::svg_rasterize::SvgRasterizeOps;
    let family = "-apple-system, BlinkMacSystemFont, Hiragino Sans, sans-serif";
    let width = SvgRasterizeOps::measure_html_text("名称", family, 16.0, 400, false, 0.0, None)
        .map_err(|error| format!("{error:?}"))?;
    assert!((width - 32.0).abs() < 0.001);
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn html_serif_uses_browser_latin_family_before_cjk_fallback() -> Result<(), String> {
    use resvg::usvg::fontdb::{Family, Query};
    let database = build_html_font_db(&HtmlFontRequest {
        families: vec!["serif".to_string()],
        needs_cjk: true,
        needs_emoji: false,
        needs_unicode_fallback: false,
    });
    let browser_family = database
        .query(&Query {
            families: &[Family::Name("Times")],
            ..Query::default()
        })
        .ok_or_else(|| "macOS browser serif font is missing".to_string())?;
    assert_eq!(
        database.query(&Query {
            families: &[Family::Serif],
            ..Query::default()
        }),
        Some(browser_family)
    );
    Ok(())
}

#[test]
fn generic_serif_includes_linux_system_serif_candidates() {
    let paths = paths_for_font_family("serif");

    assert!(paths.contains(&"/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"));
    assert!(paths.contains(&"/usr/share/fonts/truetype/liberation2/LiberationSerif-Regular.ttf"));
    assert!(paths.contains(&"/usr/share/fonts/truetype/noto/NotoSerif-Regular.ttf"));
}

#[test]
fn generic_serif_cjk_uses_serif_fallback_candidates() {
    let request = HtmlFontRequest {
        families: vec!["serif".to_string()],
        needs_cjk: true,
        needs_emoji: false,
        needs_unicode_fallback: false,
    };
    let paths = cjk_fallback_font_paths(&request);

    assert!(paths.contains(&"/usr/share/fonts/noto-cjk/NotoSerifCJK-Regular.ttc"));
    assert!(!paths.contains(&"/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"));
}

#[test]
fn system_ui_cjk_preserves_author_serif_fallback_sources() {
    let request = HtmlFontRequest {
        families: vec!["system-ui".to_string(), "serif".to_string()],
        needs_cjk: true,
        needs_emoji: false,
        needs_unicode_fallback: false,
    };
    let paths = cjk_fallback_font_paths(&request);
    assert!(paths.contains(&"/System/Library/Fonts/ヒラギノ角ゴシック W4.ttc"));
    assert!(paths.contains(&"/usr/share/fonts/noto-cjk/NotoSerifCJK-Regular.ttc"));
}

#[test]
fn mixed_generic_serif_and_sans_cjk_uses_both_fallback_candidates() {
    let request = HtmlFontRequest {
        families: vec!["sans-serif".to_string(), "serif".to_string()],
        needs_cjk: true,
        needs_emoji: false,
        needs_unicode_fallback: false,
    };
    let paths = cjk_fallback_font_paths(&request);

    assert!(paths.contains(&"/usr/share/fonts/noto-cjk/NotoSerifCJK-Regular.ttc"));
    assert!(paths.contains(&"/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"));
}

#[test]
fn named_installed_latin_families_use_selective_candidates() {
    let dejavu = paths_for_font_family("dejavu sans");
    let liberation = paths_for_font_family("liberation sans");

    assert!(dejavu.contains(&"/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"));
    assert!(
        liberation.contains(&"/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf")
    );
}

#[test]
fn courier_new_keeps_platform_exact_family_candidates_without_fontconfig() {
    let paths = paths_for_font_family("courier new");

    assert!(paths.contains(&"/System/Library/Fonts/Supplemental/Courier New.ttf"));
    assert!(paths.contains(&"C:/Windows/Fonts/cour.ttf"));
}

#[test]
fn macos_system_aliases_load_the_system_font_source() {
    for family in [
        "system-ui",
        "-apple-system",
        "blinkmacsystemfont",
        "system font",
        ".sf ns",
    ] {
        assert_eq!(
            paths_for_font_family(family),
            &["/System/Library/Fonts/SFNS.ttf"]
        );
    }
}

#[test]
fn interface_and_emoji_family_names_select_their_platform_candidates() {
    let interface = paths_for_font_family(".hiragino kaku gothic interface");
    assert!(interface.contains(&"/System/Library/Fonts/ヒラギノ角ゴシック W4.ttc"));
    assert!(interface.contains(&"/System/Library/Fonts/ヒラギノ角ゴシック W6.ttc"));
    for family in ["apple color emoji", "segoe ui emoji", "noto color emoji"] {
        let paths = paths_for_font_family(family);
        assert!(paths.contains(&"/System/Library/Fonts/Apple Color Emoji.ttc"));
        assert!(paths.contains(&"/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"));
        assert!(paths.contains(&"C:/Windows/Fonts/seguiemj.ttf"));
    }
}

#[test]
fn generic_monospace_includes_bold_and_italic_candidates() {
    let paths = paths_for_font_family("monospace");

    assert!(paths.contains(&"/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"));
    assert!(paths.contains(&"/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Oblique.ttf"));
    assert!(paths.contains(&"/usr/share/fonts/truetype/dejavu/DejaVuSansMono-BoldOblique.ttf"));
}

#[path = "svg_rasterize_html_font_sources_source_candidates_tests.rs"]
mod source_candidates_tests;
