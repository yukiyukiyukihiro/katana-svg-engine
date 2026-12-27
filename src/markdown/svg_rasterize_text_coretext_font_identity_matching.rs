use super::super::super::super::fallback_memo;
use super::super::super::font_source_generation_uncached;
use super::{
    Backing, CTFont, Database, FaceIndex, FaceIndexCache, FileStamp, ID, Source,
    canonical_file_path, unique_postscript_index,
};
use std::{path::Path, sync::Arc};

pub(in super::super) fn matches_with_cache(
    database: &Database,
    id: ID,
    font: &CTFont,
    cache: Option<&FaceIndexCache>,
) -> bool {
    let Some(face) = database.face(id) else {
        return false;
    };
    let (path, backing) = match &face.source {
        Source::File(path) => (path, None),
        Source::SharedFile(path, bytes) => (path, Some(bytes)),
        Source::Binary(_) => return false,
    };
    let before = font_source_generation_uncached(database, id);
    if !before.durable_reusable() || !same_file(font, path) {
        return false;
    }
    let memo = fallback_memo::physical_face_lookup(database, id, &before);
    let key = cache.zip(before.file_stamp());
    let (same_face, fresh_index) = match memo {
        Some(same) => (same, None),
        None => compare_index(database, id, face, path, backing, key),
    };
    let after = font_source_generation_uncached(database, id);
    if before != after {
        return false;
    }
    store_fresh_index(key, fresh_index, path, &face.post_script_name, backing);
    fallback_memo::physical_face_store(database, id, after, same_face);
    same_face
}

pub(super) fn same_file(font: &CTFont, path: &std::path::Path) -> bool {
    /* WHY: CoreText descriptor が指す file と DB source の物理 path を照合する。 */
    match (std::fs::canonicalize(path), canonical_file_path(font)) {
        (Ok(left), Some(right)) => left == right,
        _ => false,
    }
}

fn compare_index(
    database: &Database,
    id: ID,
    face: &resvg::usvg::fontdb::FaceInfo,
    path: &Path,
    backing: Option<&Arc<Backing>>,
    key: Option<(&FaceIndexCache, &FileStamp)>,
) -> (bool, Option<u32>) {
    let name = &face.post_script_name;
    if let Some(index) = key.and_then(|(cache, stamp)| cache.lookup(path, stamp, name, backing)) {
        return (index == face.index, None);
    }
    let index = database
        .with_face_data(id, |bytes, _| unique_postscript_index(bytes, name))
        .flatten();
    (index == Some(face.index), index)
}

fn store_fresh_index(
    key: Option<(&FaceIndexCache, &FileStamp)>,
    fresh_index: Option<u32>,
    path: &Path,
    name: &str,
    backing: Option<&Arc<Backing>>,
) {
    if let (Some((cache, stamp)), Some(index)) = (key, fresh_index) {
        cache.store(FaceIndex {
            path: path.to_path_buf(),
            stamp: stamp.clone(),
            name: name.to_owned(),
            backing: backing.map(Arc::downgrade),
            index,
        });
    }
}
