use crate::markdown::svg_rasterize::coretext_descriptor::descriptor_path;
#[cfg(test)]
use crate::markdown::svg_rasterize::coretext_descriptor::file_path_from_url_attribute;
use crate::markdown::svg_rasterize::text_shaping::FileStamp;
use objc2_core_text::{CTFont, CTFontTableOptions, kCTFontTableName};
use resvg::usvg::fontdb::{Database, ID, Source};
use rustybuzz::ttf_parser::{self, name_id};
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Weak},
};

const MAX_FACE_INDEXES: usize = 16;
type Backing = dyn AsRef<[u8]> + Send + Sync;

#[derive(Clone, Default)]
pub(in crate::markdown::svg_rasterize) struct FaceIndexCache(Rc<RefCell<VecDeque<FaceIndex>>>);

struct FaceIndex {
    path: PathBuf,
    stamp: FileStamp,
    name: String,
    backing: Option<Weak<Backing>>,
    index: u32,
}

impl FaceIndex {
    fn matches(
        &self,
        path: &Path,
        stamp: &FileStamp,
        name: &str,
        backing: Option<&Arc<Backing>>,
    ) -> bool {
        self.path == path
            && &self.stamp == stamp
            && self.name == name
            && match (&self.backing, backing) {
                (None, None) => true,
                (Some(previous), Some(current)) => previous
                    .upgrade()
                    .is_some_and(|previous| Arc::ptr_eq(&previous, current)),
                _ => false,
            }
    }
}

impl FaceIndexCache {
    fn lookup(
        &self,
        path: &Path,
        stamp: &FileStamp,
        name: &str,
        backing: Option<&Arc<Backing>>,
    ) -> Option<u32> {
        self.0
            .borrow()
            .iter()
            .find(|entry| entry.matches(path, stamp, name, backing))
            .map(|entry| entry.index)
    }

    fn store(&self, entry: FaceIndex) {
        let mut entries = self.0.borrow_mut();
        entries.retain(|previous| previous.path != entry.path || previous.name != entry.name);
        if entries.len() == MAX_FACE_INDEXES {
            entries.pop_front();
        }
        entries.push_back(entry);
    }
}

const MAX_POSTSCRIPT_NAME_BYTES: usize = 63;
const MAX_FONT_FILE_BYTES: usize = 64 * 1024 * 1024;
const MAX_FONT_TABLE_BYTES: usize = 1024 * 1024;
const MAX_COLLECTION_FACES: u32 = 128;

#[derive(Clone)]
pub(in crate::markdown::svg_rasterize) struct ActualCoreTextFontMetadata {
    pub(in crate::markdown::svg_rasterize) canonical_path: PathBuf,
    pub(in crate::markdown::svg_rasterize) post_script_name: String,
}

pub(in crate::markdown::svg_rasterize) struct ActualCoreTextFace {
    pub(in crate::markdown::svg_rasterize) canonical_path: PathBuf,
    pub(in crate::markdown::svg_rasterize) face_index: u32,
    pub(in crate::markdown::svg_rasterize) post_script_name: String,
}

pub(in crate::markdown::svg_rasterize) fn actual_font_metadata(
    font: &CTFont,
) -> Option<ActualCoreTextFontMetadata> {
    Some(ActualCoreTextFontMetadata {
        canonical_path: canonical_file_path(font)?,
        post_script_name: coretext_postscript_name(font)?,
    })
}

pub(in crate::markdown::svg_rasterize) fn resolve_actual_face(
    font: &CTFont,
) -> Option<ActualCoreTextFace> {
    let metadata = actual_font_metadata(font)?;
    let bytes = read_font_bytes(&metadata.canonical_path)?;
    let face_index = face_index(&bytes, &metadata.post_script_name, font)?;
    Some(ActualCoreTextFace {
        canonical_path: metadata.canonical_path,
        face_index,
        post_script_name: metadata.post_script_name,
    })
}

pub(in crate::markdown::svg_rasterize) fn face_index(
    bytes: &[u8],
    name: &str,
    font: &CTFont,
) -> Option<u32> {
    unique_postscript_index(bytes, name).or_else(|| unique_name_table_index(bytes, font))
}

#[cfg(test)]
fn matches(database: &Database, id: ID, font: &CTFont) -> bool {
    matches_with_cache(database, id, font, None)
}

#[path = "svg_rasterize_text_coretext_font_identity_matching.rs"]
mod matching;
pub(super) use matching::matches_with_cache;
#[cfg(test)]
use matching::same_file;

#[path = "svg_rasterize_text_coretext_font_identity_file.rs"]
mod file;
use file::{canonical_file_path, read_font_bytes};

#[path = "svg_rasterize_text_coretext_font_identity_name.rs"]
mod name;
use name::{coretext_postscript_name, unique_name_table_index, unique_postscript_index};
pub(in crate::markdown::svg_rasterize) use name::{name_table, postscript_name};

#[cfg(test)]
#[path = "svg_rasterize_text_coretext_font_identity_tests.rs"]
mod tests;
