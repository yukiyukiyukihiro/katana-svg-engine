/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    Arc, BitmapImage, ClipPath, Database, DatabaseExt, FontVariation, GlyphCapabilities, GlyphId,
    GlyphOutlineFallbackFn, HashMap, HashSet, ID, Mask, Node, Paint, Rc, RefCell, Tree, filter,
    string_hash,
};

#[path = "cache_ids.rs"]
mod cache_ids;

#[derive(Clone)]
pub struct Cache {
    /// This fontdb is initialized from [`Options::fontdb`] and then populated
    /// over the course of conversion.
    pub fontdb: Arc<Database>,
    pub(crate) shared_fontdb: Rc<RefCell<Arc<Database>>>,

    cache_outline: HashMap<(ID, GlyphId, Vec<FontVariation>), Option<tiny_skia_path::Path>>,
    cache_colr: HashMap<(ID, GlyphId, Vec<FontVariation>), Option<Tree>>,
    cache_svg: HashMap<(ID, GlyphId), Option<Node>>,
    cache_raster: HashMap<(ID, GlyphId), Option<BitmapImage>>,
    cache_glyph_capabilities: HashMap<ID, GlyphCapabilities>,

    pub clip_paths: HashMap<String, Arc<ClipPath>>,
    pub masks: HashMap<String, Arc<Mask>>,
    pub filters: HashMap<String, Arc<filter::Filter>>,
    pub paint: HashMap<String, Paint>,

    /* used for ID generation */
    pub(super) all_ids: HashSet<u64>,
    linear_gradient_index: usize,
    radial_gradient_index: usize,
    pattern_index: usize,
    clip_path_index: usize,
    mask_index: usize,
    filter_index: usize,
    image_index: usize,
}

macro_rules! font_lookup {
    ($method_name:ident, $cache_map:ident, $font_variant:ident, $return_type:ty) => {
        pub(crate) fn $method_name(&mut self, font: ID, glyph: GlyphId) -> Option<$return_type> {
            let key = (font, glyph);
            match self.$cache_map.get(&key) {
                Some(cache_hit) => cache_hit.clone(),
                None => {
                    let lookup = self.fontdb.$font_variant(font, glyph);
                    self.$cache_map.insert(key, lookup.clone());
                    lookup
                }
            }
        }
    };
}

impl Cache {
    pub(crate) fn new(fontdb: Arc<Database>, shared_fontdb: Rc<RefCell<Arc<Database>>>) -> Self {
        Self {
            fontdb,
            shared_fontdb,

            cache_outline: HashMap::new(),
            cache_colr: HashMap::new(),
            cache_svg: HashMap::new(),
            cache_raster: HashMap::new(),
            cache_glyph_capabilities: HashMap::new(),

            clip_paths: HashMap::new(),
            masks: HashMap::new(),
            filters: HashMap::new(),
            paint: HashMap::new(),

            all_ids: HashSet::new(),
            linear_gradient_index: 0,
            radial_gradient_index: 0,
            pattern_index: 0,
            clip_path_index: 0,
            mask_index: 0,
            filter_index: 0,
            image_index: 0,
        }
    }

    pub(crate) fn sync_fontdb_from_shared(&mut self) {
        self.fontdb = self.shared_fontdb.borrow().clone();
    }

    pub(crate) fn sync_fontdb_to_shared(&mut self) {
        *self.shared_fontdb.borrow_mut() = self.fontdb.clone();
    }

    font_lookup!(fontdb_svg, cache_svg, svg, Node);
    font_lookup!(fontdb_raster, cache_raster, raster, BitmapImage);

    pub(crate) fn fontdb_outline(
        &mut self,
        font: ID,
        glyph: GlyphId,
        variations: &[FontVariation],
        glyph_outline_fallback: Option<&GlyphOutlineFallbackFn<'_>>,
    ) -> Option<tiny_skia_path::Path> {
        let key = (font, glyph, variations.to_vec());
        match self.cache_outline.get(&key) {
            Some(cache_hit) => cache_hit.clone(),
            None => {
                let lookup = self.fontdb.outline(font, glyph, variations).or_else(|| {
                    glyph_outline_fallback
                        .and_then(|fallback| fallback(&self.fontdb, font, glyph, variations))
                });
                self.cache_outline.insert(key, lookup.clone());
                lookup
            }
        }
    }

    pub(crate) fn fontdb_colr(
        &mut self,
        font: ID,
        glyph: GlyphId,
        variations: &[FontVariation],
    ) -> Option<Tree> {
        let key = (font, glyph, variations.to_vec());
        match self.cache_colr.get(&key) {
            Some(cache_hit) => cache_hit.clone(),
            None => {
                let lookup = self.fontdb.colr(font, glyph, variations);
                self.cache_colr.insert(key, lookup.clone());
                lookup
            }
        }
    }

    pub(crate) fn glyph_capabilities(&mut self, font: ID) -> GlyphCapabilities {
        if let Some(&cached) = self.cache_glyph_capabilities.get(&font) {
            return cached;
        }
        let Some(capabilities) = self.fontdb.glyph_capabilities(font) else {
            return GlyphCapabilities::UNKNOWN;
        };
        /* WHY: 埋め込み字形のない書体をglyphごとに再度開かない。 */
        self.cache_glyph_capabilities.insert(font, capabilities);
        capabilities
    }
}

/* TODO: is there a simpler way? */
