/* Copyright 2024 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use std::sync::Arc;

use fontdb::{Database, ID};

use crate::svg_engine::usvg::{Cache, Font, FontVariation, Text};

pub(crate) mod flatten;
mod font_selection;
mod transform;

mod colr;
#[cfg(target_os = "macos")]
mod font_loader;
#[cfg(target_os = "macos")]
pub(crate) use font_loader::{LayoutFontLoad, LayoutFontScope};
/// Provides access to the layout of a text node.
pub mod layout;

/// The optical sizing variation axis tag.
pub(crate) const OPSZ: skrifa::Tag = skrifa::Tag::from_be_bytes(*b"opsz");

/// The ID of a glyph within a font
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct GlyphId(pub u32);

impl From<GlyphId> for skrifa::raw::types::GlyphId {
    fn from(value: GlyphId) -> Self {
        Self::new(value.0)
    }
}

/// A shorthand for [FontResolver]'s font selection function.
///
/// This function receives a font specification (families + a style, weight,
/// stretch triple) and a font database and should return the ID of the font
/// that shall be used (if any).
///
/// In the basic case, the function will search the existing fonts in the
/// database to find a good match, e.g. via
/// [`Database::query`](fontdb::Database::query). This is what the [default
/// implementation](FontResolver::default_font_selector) does.
///
/// Users with more complex requirements can mutate the database to load
/// additional fonts dynamically. To perform mutation, it is recommended to call
/// `Arc::make_mut` on the provided database. (This call is not done outside of
/// the callback to not needless clone an underlying shared database if no
/// mutation will be performed.) It is important that the database is only
/// mutated additively. Removing fonts or replacing the entire database will
/// break things.
pub type FontSelectionFn<'a> =
    Box<dyn Fn(&Font, &mut Arc<Database>) -> Option<ID> + Send + Sync + 'a>;

/// A shorthand for [FontResolver]'s fallback selection function.
///
/// This function receives a specific character, a list of already used fonts,
/// and a font database. It should return the ID of a font that
/// - is not any of the already used fonts
/// - is as close as possible to the first already used font (if any)
/// - supports the given character
///
/// The function can search the existing database, but can also load additional
/// fonts dynamically. See the documentation of [`FontSelectionFn`] for more
/// details.
pub type FallbackSelectionFn<'a> =
    Box<dyn Fn(char, &[ID], &mut Arc<Database>) -> Option<ID> + Send + Sync + 'a>;

/// 要求されたfont属性を保持してfallbackを選択する内部用resolver。
pub type StyledFallbackSelectionFn<'a> =
    Box<dyn Fn(&Font, char, &[ID], &mut Arc<Database>) -> Option<ID> + Send + Sync + 'a>;

/// An optional outline provider used only when the standard font outline is unavailable.
pub type GlyphOutlineFallbackFn<'a> = Box<
    dyn Fn(&fontdb::Database, fontdb::ID, GlyphId, &[FontVariation]) -> Option<tiny_skia_path::Path>
        + Send
        + Sync
        + 'a,
>;

/// A font resolver for `<text>` elements.
///
/// This type can be useful if you want to have an alternative font handling to
/// the default one. By default, only fonts specified upfront in
/// [`Options::fontdb`](crate::svg_engine::usvg::Options::fontdb) will be used. This type allows
/// you to load additional fonts on-demand and customize the font selection
/// process.
pub struct FontResolver<'a> {
    /// Resolver function that will be used when selecting a specific font
    /// for a generic [`Font`] specification.
    pub select_font: FontSelectionFn<'a>,

    /// Resolver function that will be used when selecting a fallback font for a
    /// character.
    pub select_fallback: FallbackSelectionFn<'a>,
    /// 設定時のみ既存fallbackより優先する属性付きresolver。
    pub select_styled_fallback: Option<StyledFallbackSelectionFn<'a>>,
    /// 標準outlineを取得できないglyphだけを補う任意provider。
    pub glyph_outline_fallback: Option<GlyphOutlineFallbackFn<'a>>,
}

impl Default for FontResolver<'_> {
    fn default() -> Self {
        FontResolver {
            select_font: FontResolver::default_font_selector(),
            select_fallback: FontResolver::default_fallback_selector(),
            select_styled_fallback: None,
            glyph_outline_fallback: None,
        }
    }
}

impl std::fmt::Debug for FontResolver<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FontResolver { .. }")
    }
}

/// Convert a text into its paths. This is done in two steps:
/// 1. We convert the text into glyphs and position them according to the rules specified
///    in the SVG specification. While doing so, we also calculate the text bbox (which
///    is not based on the outlines of a glyph, but instead the glyph metrics as well
///    as decoration spans).
/// 2. We convert all of the positioned glyphs into outlines.
pub(super) fn convert(text: &mut Text, resolver: &FontResolver, cache: &mut Cache) -> Option<()> {
    cache.sync_fontdb_from_shared();
    let layout = layout::TextLayoutState::layout_text(text, resolver, &mut cache.fontdb);
    cache.sync_fontdb_to_shared();
    let (text_fragments, bbox) = layout?;
    text.layouted = text_fragments;
    text.bounding_box = bbox.to_rect();
    text.abs_bounding_box = bbox.transform(text.abs_transform)?.to_rect();

    let (group, stroke_bbox) =
        flatten::flatten(text, cache, resolver.glyph_outline_fallback.as_ref())?;
    text.flattened = Box::new(group);
    text.stroke_bounding_box = stroke_bbox.to_rect();
    text.abs_stroke_bounding_box = stroke_bbox.transform(text.abs_transform)?.to_rect();

    Some(())
}
