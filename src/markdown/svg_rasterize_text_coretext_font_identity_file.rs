use super::{CTFont, MAX_FONT_FILE_BYTES, descriptor_path};
use std::{io::Read, path::PathBuf};

pub(super) fn canonical_file_path(font: &CTFont) -> Option<PathBuf> {
    /* SAFETY: 呼び出し元が保持中の CoreText 書体から記述子を取得する。 */
    let descriptor = unsafe { font.font_descriptor() };
    let path = descriptor_path(&descriptor)?;
    match std::fs::canonicalize(path) {
        Ok(path) => Some(path),
        Err(error) => {
            log::debug!("書体ファイルのパスを解決できません: {}", error.kind());
            None
        }
    }
}

pub(super) fn read_font_bytes(path: &std::path::Path) -> Option<Vec<u8>> {
    match read_bounded(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            log::debug!("書体ファイルを読み込めません: {}", error.kind());
            None
        }
    }
}

fn read_bounded(path: &std::path::Path) -> std::io::Result<Option<Vec<u8>>> {
    let size = std::fs::metadata(path)?.len();
    if size > MAX_FONT_FILE_BYTES as u64 {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(size as usize);
    std::fs::File::open(path)?
        .take((MAX_FONT_FILE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    Ok((bytes.len() <= MAX_FONT_FILE_BYTES).then_some(bytes))
}
