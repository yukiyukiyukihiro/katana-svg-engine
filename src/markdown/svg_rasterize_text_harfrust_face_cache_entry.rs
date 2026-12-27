use super::super::super::font::FontSourceGeneration;
use super::super::super::font::font_source_generation_uncached;
use super::lazy_table;
use harfrust::font::Font;
use resvg::usvg::fontdb::Database;
use std::{
    ops::Deref,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

const MAX_SOURCE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum CacheKey {
    Binary {
        identity: usize,
        len: usize,
        face_index: u32,
    },
    File {
        path: PathBuf,
        generation: FontSourceGeneration,
        face_index: u32,
    },
}

#[derive(Clone)]
pub(crate) struct FontHandle {
    pub(super) font: Font,
    pub(super) key: Option<CacheKey>,
    pub(super) poisoned: Option<Arc<AtomicBool>>,
    pub(super) retained_source_bytes: usize,
}

impl Deref for FontHandle {
    type Target = Font;

    fn deref(&self) -> &Self::Target {
        &self.font
    }
}

impl FontHandle {
    pub(super) fn clean(&self, database: &Database, face_id: resvg::usvg::fontdb::ID) -> bool {
        if self
            .poisoned
            .as_ref()
            .is_some_and(|poisoned| poisoned.load(Ordering::Acquire))
        {
            return false;
        }
        match self.key.as_ref() {
            Some(CacheKey::File { generation, .. }) => {
                font_source_generation_uncached(database, face_id) == *generation
            }
            Some(CacheKey::Binary { .. }) | None => true,
        }
    }
}

pub(super) fn full_file_font(
    database: &Database,
    face_id: resvg::usvg::fontdb::ID,
) -> Option<FontHandle> {
    /* WHY: lazy budget超過時の全source fallbackも、既存handle解放を先に行う。 */
    super::clear_cache();
    database.with_face_data(face_id, |data, index| {
        Some(FontHandle {
            font: Font::new(data.to_vec(), index)?,
            key: None,
            poisoned: None,
            retained_source_bytes: data.len(),
        })
    })?
}

pub(super) fn lazy_file_font(
    database: &Database,
    face_id: resvg::usvg::fontdb::ID,
    path: &Path,
    face_index: u32,
    key: CacheKey,
    generation: FontSourceGeneration,
) -> std::io::Result<Option<FontHandle>> {
    let lazy = lazy_table::load(path, face_index)?;
    let handle = FontHandle {
        font: lazy.font,
        key: Some(key),
        poisoned: Some(lazy.poisoned),
        retained_source_bytes: lazy.retained_source_bytes,
    };
    Ok((font_source_generation_uncached(database, face_id) == generation).then_some(handle))
}

pub(super) fn load_file_font(
    database: &Database,
    face_id: resvg::usvg::fontdb::ID,
    path: &Path,
    face_index: u32,
    key: CacheKey,
    generation: FontSourceGeneration,
    length: u64,
) -> Option<FontHandle> {
    #[cfg(target_os = "macos")]
    match super::immutable_mapping::try_load(
        database,
        face_id,
        path,
        face_index,
        key.clone(),
        generation.clone(),
        length,
    ) {
        Ok(Some(font)) => return Some(font),
        Err(error) => {
            log::debug!("不変のフォントマッピングを取得できませんでした: {error}");
            return None;
        }
        Ok(None) => {}
    }
    load_lazy_or_full(database, face_id, path, face_index, key, generation, length)
}

fn load_lazy_or_full(
    database: &Database,
    face_id: resvg::usvg::fontdb::ID,
    path: &Path,
    face_index: u32,
    key: CacheKey,
    generation: FontSourceGeneration,
    length: u64,
) -> Option<FontHandle> {
    if length > MAX_SOURCE_BYTES {
        return full_file_font(database, face_id);
    }
    match lazy_file_font(database, face_id, path, face_index, key, generation) {
        Ok(Some(mut font)) => {
            font.retained_source_bytes = font.retained_source_bytes.max(length as usize);
            Some(font)
        }
        Ok(None) => None,
        Err(error) if error.kind() == std::io::ErrorKind::OutOfMemory => {
            full_file_font(database, face_id)
        }
        Err(error) => {
            log::debug!("フォントを遅延読み込みできませんでした: {}", error.kind());
            None
        }
    }
}

#[cfg(test)]
#[path = "svg_rasterize_text_harfrust_face_cache_entry_boundary_tests.rs"]
mod boundary_tests;

#[cfg(test)]
#[path = "svg_rasterize_text_harfrust_face_cache_entry_budget_tests.rs"]
mod budget_tests;
