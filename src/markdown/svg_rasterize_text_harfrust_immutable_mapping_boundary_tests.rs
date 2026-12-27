use super as mapping;
use super::super::super::super::font::FontSourceGeneration;
use super::super::FontFaceCacheScope;
use super::super::entry::load_file_font;
use super::super::load::{commit_file_font, layout_file_font};
use crate::markdown::svg_rasterize::font_file_fixture::FONT_BYTES;
use resvg::usvg::fontdb::{Database, ID, Source};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const SYSTEM_FONT: &str = "/System/Library/Fonts/Helvetica.ttc";
const OVERSIZED_SOURCE_BYTES: u64 = 64 * 1024 * 1024 + 1;

struct SystemFont {
    database: Database,
    face: ID,
    path: PathBuf,
    index: u32,
    length: u64,
}

impl SystemFont {
    fn cache_key(&self, generation: &FontSourceGeneration) -> mapping::CacheKey {
        mapping::CacheKey::File {
            path: self.path.clone(),
            generation: generation.clone(),
            face_index: self.index,
        }
    }

    fn load(
        &self,
        length: u64,
        generation: FontSourceGeneration,
    ) -> Result<Option<mapping::FontHandle>, String> {
        mapping::try_load(
            &self.database,
            self.face,
            &self.path,
            self.index,
            self.cache_key(&generation),
            generation,
            length,
        )
    }
}

fn system_font() -> Result<SystemFont, String> {
    let path = Path::new(SYSTEM_FONT)
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let mut database = Database::new();
    database.load_font_source(Source::File(path.clone()));
    let (face, index) = database
        .faces()
        .find(|face| face.index == 0)
        .map(|face| (face.id, face.index))
        .ok_or("system font fixture face is missing")?;
    let length = std::fs::metadata(&path)
        .map_err(|error| error.to_string())?
        .len();
    assert!(mapping::eligible_source(
        &database, face, &path, index, length
    )?);
    Ok(SystemFont {
        database,
        face,
        path,
        index,
        length,
    })
}

#[path = "svg_rasterize_text_harfrust_immutable_mapping_boundary_mapping_source_tests.rs"]
mod mapping_source_tests;
