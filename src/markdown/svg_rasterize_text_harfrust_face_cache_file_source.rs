#[cfg(windows)]
use std::sync::Arc;

use resvg::usvg::fontdb::Database;

pub(super) fn font_from_file_source(
    database: &Database,
    face_id: resvg::usvg::fontdb::ID,
    path: std::path::PathBuf,
    face_index: u32,
) -> Option<super::FontHandle> {
    #[cfg(windows)]
    if let Some(snapshot) = super::super::super::font::windows_font_snapshot(path.as_path()) {
        let data: Arc<dyn AsRef<[u8]> + Send + Sync> = snapshot;
        return super::load::binary_font(data, face_index);
    }
    super::load::file_font(database, face_id, path, face_index)
}
