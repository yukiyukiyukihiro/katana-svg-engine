use super::font_identity;
#[cfg(test)]
use crate::markdown::svg_rasterize::font::platform::INTERFACE_BOLD_WEIGHT;
use objc2_core_foundation::{CFDictionary, CFNumber, CFRange, CFRetained, CFString};
use objc2_core_text::CTFont;
use resvg::usvg::fontdb::{Database, FaceInfo, ID};
use std::collections::BTreeMap;

pub(in crate::markdown::svg_rasterize) use font_identity::{
    ActualCoreTextFace, ActualCoreTextFontMetadata, FaceIndexCache, face_index, name_table,
};

#[path = "svg_rasterize_text_coretext_scaler.rs"]
mod scaler;

const MAX_EXPLICIT_VARIATIONS: usize = 16;
const OPENTYPE_TAG_BYTES: usize = 4;

#[path = "svg_rasterize_text_coretext_localized_fallback.rs"]
mod localized;
#[cfg(test)]
pub(in crate::markdown::svg_rasterize) use localized::native_html_fallback;
pub(in crate::markdown::svg_rasterize) use localized::{
    CascadeCache, NativeHtmlFallbackBase, NativeHtmlFallbackQuery,
};

pub(in crate::markdown::svg_rasterize) struct NativeHtmlFallback {
    pub(in crate::markdown::svg_rasterize) font: CFRetained<CTFont>,
    pub(in crate::markdown::svg_rasterize) explicit_variations:
        BTreeMap<[u8; OPENTYPE_TAG_BYTES], f64>,
}

impl NativeHtmlFallback {
    pub(in crate::markdown::svg_rasterize) fn into_optical_scaler(
        self,
        face: &FaceInfo,
        bytes: &[u8],
        index: u32,
    ) -> Option<Self> {
        let font = scaler::scaler_font(&self.font)?;
        if !scaler::matches_copied_face(&font, face, bytes, index) {
            return None;
        }
        Some(Self {
            explicit_variations: explicit_variations(&font)?,
            font,
        })
    }
}

pub(in crate::markdown::svg_rasterize) fn actual_face_for(
    font: &CTFont,
) -> Option<ActualCoreTextFace> {
    font_identity::resolve_actual_face(font)
}

pub(in crate::markdown::svg_rasterize) fn actual_font_metadata_for(
    font: &CTFont,
) -> Option<ActualCoreTextFontMetadata> {
    font_identity::actual_font_metadata(font)
}

pub(super) fn default_fallback_font(
    database: &Database,
    base_id: ID,
    character: char,
    size: f64,
) -> Option<CFRetained<CTFont>> {
    let base = named_base_font(database, base_id, size, None)?;
    Some(fallback_for_string(&base, character))
}

fn valid_size(size: f64) -> Option<()> {
    (size.is_finite() && size > 0.0).then_some(())
}

fn named_base_font(
    database: &Database,
    id: ID,
    size: f64,
    cache: Option<&FaceIndexCache>,
) -> Option<CFRetained<CTFont>> {
    valid_size(size)?;
    let postscript_name = &database.face(id)?.post_script_name;
    (!postscript_name.is_empty()).then_some(())?;
    let name = CFString::from_str(postscript_name);
    /* WHY: CoreTextが別名へ置換したbaseをcascadeの起点にしない。 */
    let font = unsafe { CTFont::with_name(&name, size, std::ptr::null()) };
    (unsafe { font.post_script_name() }.to_string() == postscript_name.as_str()).then_some(())?;
    font_identity::matches_with_cache(database, id, &font, cache).then_some(font)
}

fn fallback_for_string(font: &CTFont, character: char) -> CFRetained<CTFont> {
    let text = CFString::from_str(&character.to_string());
    let range = full_range(&text);
    /* WHY: CFStringのUTF-16長を使い、補助平面文字も範囲に収める。 */
    unsafe { font.for_string(&text, range) }
}

fn full_range(text: &CFString) -> CFRange {
    CFRange {
        location: 0,
        length: text.length(),
    }
}

fn explicit_variations(font: &CTFont) -> Option<BTreeMap<[u8; OPENTYPE_TAG_BYTES], f64>> {
    let Some(variations) = (unsafe { font.variation() }) else {
        return Some(BTreeMap::new());
    };
    /* WHY: CoreText契約の数値dictionaryだけを、有限個のOpenType軸へ絞る。 */
    let variations = unsafe { variations.cast_unchecked::<CFNumber, CFNumber>() };
    (variations.len() <= MAX_EXPLICIT_VARIATIONS).then_some(())?;
    variation_pairs(variations)
}

fn variation_pairs(
    variations: &CFDictionary<CFNumber, CFNumber>,
) -> Option<BTreeMap<[u8; OPENTYPE_TAG_BYTES], f64>> {
    let (tags, values) = variations.to_vecs();
    tags.into_iter()
        .zip(values)
        .try_fold(BTreeMap::new(), |mut coordinates, (tag, value)| {
            let tag = variation_tag(&tag)?;
            let value = value.as_f64().filter(|value| value.is_finite())?;
            coordinates
                .insert(tag, value)
                .is_none()
                .then_some(coordinates)
        })
}

fn variation_tag(identifier: &CFNumber) -> Option<[u8; OPENTYPE_TAG_BYTES]> {
    let tag = u32::try_from(identifier.as_i64()?).ok()?.to_be_bytes();
    tag.iter()
        .all(|byte| byte.is_ascii_graphic() || *byte == b' ')
        .then_some(tag)
}

#[cfg(test)]
#[path = "svg_rasterize_text_coretext_actual_fallback_tests.rs"]
mod tests;
