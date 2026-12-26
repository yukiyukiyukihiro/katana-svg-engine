use crate::markdown::svg_rasterize::coretext_descriptor::descriptor_path;
use crate::markdown::svg_rasterize::text_shaping::eligible_immutable_system_path;
use objc2_core_foundation::{CFArray, CFRetained, CFType};
use objc2_core_text::{CTFont, CTFontDescriptor};
use std::{cell::OnceCell, ptr::NonNull};

const MAX_CANDIDATES: usize = 32;
type Descriptors = CFRetained<CFArray<CFType>>;

#[derive(Default)]
pub(super) struct PhysicalCascade {
    descriptors: OnceCell<Option<Descriptors>>,
}

impl PhysicalCascade {
    pub(super) fn for_base(base: &CTFont, language: Option<&str>) -> Option<Self> {
        (language.is_none() && is_static_system_font(base)).then(Self::default)
    }

    #[cfg(test)]
    pub(super) fn select(&self, base: &CTFont, character: char) -> Option<CFRetained<CTFont>> {
        self.select_with_cache(base, character, None)
    }

    pub(super) fn select_with_cache(
        &self,
        base: &CTFont,
        character: char,
        cache: Option<&CascadeCache>,
    ) -> Option<CFRetained<CTFont>> {
        let unit = east_asian_unit(character)?;
        if glyph(base, unit).is_some() {
            return None;
        }
        let list = self
            .descriptors
            .get_or_init(|| default_descriptors(base))
            .as_ref()?;
        /* SAFETY: 基準書体はCoreTextが作成した有効な参照。 */
        let size = unsafe { base.size() };
        let check_coverage =
            crate::markdown::svg_rasterize::text_shaping::scope::font_coverage_budget::take();
        let key = proof::SelectionKey(unit, size.to_bits(), check_coverage);
        if let Some(selected) = cache.and_then(|cache| cache.get(list, key)) {
            return Some(selected);
        }
        first_available_font(list, key, size, cache)
    }
}

fn first_available_font(
    list: &Descriptors,
    key: proof::SelectionKey,
    size: f64,
    cache: Option<&CascadeCache>,
) -> Option<CFRetained<CTFont>> {
    let proof::SelectionKey(unit, _, check_coverage) = key;
    let mut prefix = cache.map(|_| Vec::new());
    for index in 0..list.len().min(MAX_CANDIDATES) {
        let descriptor = list.get(index)?.downcast::<CTFontDescriptor>().ok()?;
        let observation = prefix
            .as_ref()
            .and_then(|_| proof::Observed::new(&descriptor));
        if check_coverage && partial_cmap::excludes(&descriptor, unit) == Some(true) {
            proof::append(&mut prefix, observation, None);
            continue;
        }
        /* SAFETY: 型検査した書体記述子と、基準書体と同じサイズを用いる。 */
        let font = unsafe { CTFont::with_font_descriptor(&descriptor, size, std::ptr::null()) };
        proof::append(&mut prefix, observation, Some(&font));
        if glyph(&font, unit).is_some() {
            /* WHY: 最初の候補が合成書体や可変書体なら、候補を飛ばさずCoreTextへ戻す。 */
            if !is_static_system_font(&font) {
                return None;
            }
            if let (Some(cache), Some(prefix)) = (cache, prefix) {
                cache.store(key, prefix, font.clone());
            }
            return Some(font);
        }
    }
    None
}

#[path = "svg_rasterize_text_coretext_partial_cmap.rs"]
mod partial_cmap;
#[path = "svg_rasterize_text_coretext_cascade_cache.rs"]
mod proof;
pub(in crate::markdown::svg_rasterize) use proof::CascadeCache;
fn default_descriptors(base: &CTFont) -> Option<Descriptors> {
    /* SAFETY: CoreTextの既定言語と、CFTypeの配列として公開される戻り値を使う。 */
    let list = unsafe { base.default_cascade_list_for_languages(None) }?;
    Some(unsafe { CFRetained::cast_unchecked(list) })
}

fn is_static_system_font(font: &CTFont) -> bool {
    /* SAFETY: 書体と記述子の取得に有効なCoreText参照を使う。 */
    let (descriptor, axes) = unsafe { (font.font_descriptor(), font.variation_axes()) };
    if axes.is_some_and(|axes| !axes.is_empty()) {
        return false;
    }
    descriptor_path(&descriptor).is_some_and(|path| {
        let metadata = match path.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                log::debug!("システム書体のメタデータが得られません: {}", error.kind());
                return false;
            }
        };
        eligible_immutable_system_path(&path, metadata.len()).unwrap_or(false)
    })
}

fn east_asian_unit(character: char) -> Option<u16> {
    match character {
        '\u{3041}'..='\u{3096}'
        | '\u{30a1}'..='\u{30fa}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{ac00}'..='\u{d7a3}' => Some(character as u16),
        _ => None,
    }
}

fn glyph(font: &CTFont, unit: u16) -> Option<u16> {
    let mut glyph = 0;
    /* SAFETY: 入力と出力に1要素ずつの有効な領域を渡す。 */
    let found = unsafe {
        font.glyphs_for_characters(NonNull::from_ref(&unit), NonNull::from_mut(&mut glyph), 1)
    };
    (found && glyph != 0).then_some(glyph)
}

#[cfg(test)]
#[path = "svg_rasterize_text_coretext_physical_cascade_tests.rs"]
mod tests;
