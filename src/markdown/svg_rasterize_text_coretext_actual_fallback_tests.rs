use super::{
    Database, ID, INTERFACE_BOLD_WEIGHT, NativeHtmlFallback, NativeHtmlFallbackBase,
    actual_face_for, native_html_fallback,
};
use objc2_core_foundation::CFString;
use objc2_core_text::CTFont;
use resvg::usvg::fontdb::Source;
use std::collections::BTreeMap;

#[test]
fn native_fallback_requires_a_verified_named_base() {
    let database = Database::new();
    let base = NativeHtmlFallbackBase::FileBackedSelectedFace {
        database: &database,
        id: ID::dummy(),
    };
    assert!(native_html_fallback(base, '装', 16.0, 400, Some("zh-Hans")).is_none());
}

#[test]
fn native_ui_fallback_rejects_an_unsupported_weight() {
    assert!(
        native_html_fallback(NativeHtmlFallbackBase::SystemUi, 'A', 16.0, 500, None,).is_none()
    );
}

#[test]
fn optical_scaler_rejects_a_mismatched_physical_face() -> Result<(), String> {
    let name = CFString::from_str("Helvetica");
    /* SAFETY: 固定のPostScript名・正のサイズ・null変換だけをCoreTextへ渡す。 */
    let font = unsafe { CTFont::with_name(&name, 16.0, std::ptr::null()) };
    let actual = actual_face_for(&font).ok_or("Helvetica physical face unavailable")?;
    let mut database = Database::new();
    database.load_font_source(Source::File(actual.canonical_path));
    let mut mismatched = database
        .faces()
        .find(|face| {
            face.index == actual.face_index && face.post_script_name == actual.post_script_name
        })
        .cloned()
        .ok_or("Helvetica physical face missing from its file")?;
    mismatched.post_script_name = "invalid-Helvetica-name".to_string();
    let fallback = NativeHtmlFallback {
        font,
        explicit_variations: BTreeMap::new(),
    };
    database
        .with_face_data(mismatched.id, |bytes, index| {
            assert!(
                fallback
                    .into_optical_scaler(&mismatched, bytes, index)
                    .is_none()
            );
        })
        .ok_or("Helvetica face bytes unavailable")?;
    Ok(())
}

#[test]
fn native_ui_fallback_preserves_the_selected_language_and_explicit_weight()
-> Result<(), Box<dyn std::error::Error>> {
    for (locale, character, expected_name, expected_weight) in [
        ("ja", '装', ".HiraKakuInterface-W4", None),
        ("zh-Hans", '装', ".PingFangUITextSC-Regular", Some(400.0)),
        ("zh-Hans", 'を', ".CJKSymbolsFallbackSC-Regular", None),
    ] {
        let selection = native_html_fallback(
            NativeHtmlFallbackBase::SystemUi,
            character,
            16.0,
            400,
            Some(locale),
        )
        .ok_or("CoreText fallback missing")?;
        assert_actual_selection(&selection, expected_name, expected_weight)?;
    }
    Ok(())
}

#[test]
fn native_ui_bold_display_resolves_the_physical_collection_face()
-> Result<(), Box<dyn std::error::Error>> {
    const DISPLAY_SIZE: f64 = 32.0;
    let selection = native_html_fallback(
        NativeHtmlFallbackBase::SystemUi,
        '装',
        DISPLAY_SIZE,
        INTERFACE_BOLD_WEIGHT,
        Some("zh-Hans"),
    )
    .ok_or("CoreText bold display fallback missing")?;
    assert_actual_selection(
        &selection,
        ".PingFangUIDisplaySC-Bold",
        Some(f64::from(INTERFACE_BOLD_WEIGHT)),
    )
}

fn assert_actual_selection(
    selection: &NativeHtmlFallback,
    expected_name: &str,
    expected_weight: Option<f64>,
) -> Result<(), Box<dyn std::error::Error>> {
    /* WHY: 同じCTFontから得たphysical faceとvariationを一組で検証する。 */
    let actual_face = actual_face_for(&selection.font).ok_or("physical face missing")?;
    assert_eq!(actual_face.post_script_name, expected_name);
    assert_eq!(
        unsafe { selection.font.post_script_name() }.to_string(),
        expected_name
    );
    assert_eq!(
        selection.explicit_variations.get(b"wght").copied(),
        expected_weight
    );
    let bytes = std::fs::read(&actual_face.canonical_path)?;
    assert!(
        rustybuzz::ttf_parser::Face::parse(&bytes, actual_face.face_index).is_ok(),
        "CoreText physical face does not parse"
    );
    Ok(())
}
