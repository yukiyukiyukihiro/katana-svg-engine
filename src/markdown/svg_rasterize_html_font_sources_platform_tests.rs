#[cfg(target_os = "macos")]
use super::super::super::BUNDLED_SANS_SERIF_FONT;
#[cfg(target_os = "macos")]
use super::interface_bold::INTERNAL_INTERFACE_BOLD_FAMILY;
#[cfg(target_os = "macos")]
use super::normalize_macos_hiragino_weights;
#[cfg(target_os = "macos")]
use super::{bold_alias_id, register_interface_bold};
#[cfg(target_os = "macos")]
#[path = "svg_rasterize_html_font_interface_bold_test_support.rs"]
mod interface_bold_support;
#[cfg(target_os = "linux")]
use crate::markdown::svg_rasterize::font::platform::{PlatformFontStrategy, font_platform};
#[cfg(target_os = "macos")]
use interface_bold_support::{assert_coretext_interface_face, japanese_ui_font_pair};

#[cfg(target_os = "linux")]
#[test]
fn linux_monospace_keeps_the_same_face_for_ascii_and_japanese_text() {
    use resvg::usvg::fontdb::Family;

    let database =
        |text| super::build_html_font_db(&super::HtmlFontRequest::from_text("monospace", text));
    let ascii = database("https://documents.example.invalid/preview/");
    let japanese = database("日本語");
    assert_eq!(
        ascii.family_name(&Family::Monospace),
        japanese.family_name(&Family::Monospace)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn linux_system_ui_shapes_with_the_family_selected_by_fontconfig() -> Result<(), String> {
    let family = font_platform()
        .installed_system_ui_family()
        .ok_or("fontconfig system-ui missing")?;
    assert_system_ui_font_runs("Mermaid Draw.io", family, "system-ui, sans-serif", 700)
}

#[cfg(target_os = "linux")]
#[test]
fn linux_cjk_fallback_shapes_missing_system_ui_glyphs_with_fontconfig() -> Result<(), String> {
    let family = font_platform()
        .cjk_fallback_family()
        .ok_or("fontconfig CJK fallback missing")?;
    assert_system_ui_font_runs("名称架空", family, "system-ui", 400)
}

#[cfg(target_os = "linux")]
fn assert_system_ui_font_runs(
    sample: &str,
    family: &str,
    style: &str,
    weight: u16,
) -> Result<(), String> {
    let actual = crate::markdown::svg_rasterize::SvgRasterizeOps::html_text_font_runs(
        sample, style, weight, false,
    )
    .ok_or("system-ui font runs did not resolve")?;
    assert_eq!(actual, vec![(family.to_string(), sample.to_string())]);
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn cjk_fallback_registers_w4_in_eager_and_known_databases() -> Result<(), String> {
    use crate::markdown::svg_rasterize::font::HtmlFontRequest;

    let request = HtmlFontRequest::from_text("Helvetica", "注文サービス");
    let eager = super::build_html_font_db(&request);
    let (known, proof) = super::build_known_html_font_db(&request);
    assert!(proof.current(&known));
    for database in [&eager, &known] {
        let face = database
            .faces()
            .find(|face| face.post_script_name == "HiraginoSans-W4")
            .ok_or("CJK fallback W4 missing")?;
        assert_eq!(face.weight.0, 500);
    }
    let latin = super::build_html_font_db(&HtmlFontRequest::from_text("Helvetica", "Order"));
    assert!(
        !latin
            .faces()
            .any(|face| face.post_script_name == "HiraginoSans-W4")
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn embedded_hiragino_named_fonts_keep_their_declared_weight() -> Result<(), String> {
    let mut database = resvg::usvg::fontdb::Database::new();
    database.load_font_data(BUNDLED_SANS_SERIF_FONT.to_vec());
    let mut face = database
        .faces()
        .next()
        .ok_or("embedded face missing")?
        .clone();
    let old_id = face.id;
    face.post_script_name = "HiraginoSans-W3".into();
    face.families = vec![(
        "Hiragino Sans".into(),
        resvg::usvg::fontdb::Language::English_UnitedStates,
    )];
    face.weight = resvg::usvg::fontdb::Weight(250);
    database.remove_face(old_id);
    let id = database.push_face_info(face);
    let request = super::HtmlFontRequest::from_text("Hiragino Sans", "日本");
    normalize_macos_hiragino_weights(&mut database, &request);
    assert_eq!(
        database.face(id).ok_or("custom face must remain")?.weight.0,
        250
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_interface_family_selects_w4_regular_and_w6_bold() -> Result<(), String> {
    let (regular, bold) = japanese_ui_font_pair()?;
    assert_coretext_interface_face(&regular, ".HiraKakuInterface-W4", "W4.ttc", false)?;
    assert_coretext_interface_face(&bold, ".HiraKakuInterface-W6", "W6.ttc", true)?;
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_interface_identity_propagates_no_font_for_the_no_font_selector() {
    use super::interface_bold::coretext_interface_identity;
    use objc2_core_text::CTFontUIFontType;

    assert!(coretext_interface_identity(CTFontUIFontType::None).is_none());
    assert!(coretext_interface_identity(CTFontUIFontType::EmphasizedSystem).is_some());
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_regular_interface_identity_cannot_register_a_bold_alias() -> Result<(), String> {
    use super::interface_bold::{coretext_face_identity, register_coretext_identity};

    let mut database = resvg::usvg::fontdb::Database::new();
    super::load_font_paths(&mut database, super::SYSTEM_CJK_FONT_PATHS);
    let (regular, bold) = japanese_ui_font_pair()?;
    let regular = coretext_face_identity(&regular).ok_or("CoreText regular identity missing")?;
    let bold = coretext_face_identity(&bold).ok_or("CoreText bold identity missing")?;
    let face_count = database.len();
    assert!(register_coretext_identity(&mut database, regular).is_none());
    assert_eq!(database.len(), face_count);
    let alias = register_coretext_identity(&mut database, bold).ok_or("CoreText bold rejected")?;
    assert_eq!(bold_alias_id(&database), Some(alias));
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn coretext_interface_identity_rejects_a_font_without_a_file_url() -> Result<(), String> {
    use core_foundation::base::TCFType;
    use core_graphics::{data_provider::CGDataProvider, font::CGFont};
    use objc2_core_text::CTFont;
    use std::sync::Arc;

    let data = CGDataProvider::from_buffer(Arc::new(BUNDLED_SANS_SERIF_FONT.to_vec()));
    let graphics = CGFont::from_data_provider(data).map_err(|_| "CGFont creation failed")?;
    let font = core_text::font::new_from_CGFont(&graphics, 12.0);
    /* WHY: CTFontの所有者が生存する間だけ、同じCoreTextオブジェクトを借用する。 */
    let font = unsafe { &*font.as_concrete_TypeRef().cast::<CTFont>() };
    let descriptor = unsafe { font.font_descriptor() };
    assert!(unsafe { descriptor.attribute(objc2_core_text::kCTFontNameAttribute) }.is_some());
    assert!(unsafe { descriptor.attribute(objc2_core_text::kCTFontURLAttribute) }.is_none());
    assert!(super::interface_bold::coretext_face_identity(font).is_none());
    Ok(())
}

#[path = "svg_rasterize_html_font_sources_platform_interface_alias_tests.rs"]
mod interface_alias_tests;
