use super::{Arc, usvg};

#[derive(Debug)]
pub(in super::super::super) struct HtmlFontMemorySnapshot {
    pub(in super::super::super) owned_font_bytes: usize,
    pub(in super::super::super) system_font_file_faces: usize,
    pub(in super::super::super) total_faces: usize,
}

pub(in super::super::super) fn html_font_memory_snapshot(
    database: &usvg::fontdb::Database,
) -> HtmlFontMemorySnapshot {
    let mut binary_sources = std::collections::HashSet::new();
    let mut owned_font_bytes = 0;
    let mut system_font_file_faces = 0;
    for face in database.faces() {
        if let usvg::fontdb::Source::Binary(data) = &face.source {
            let identity = Arc::as_ptr(data) as *const () as usize;
            if binary_sources.insert(identity) {
                owned_font_bytes += data.as_ref().as_ref().len();
            }
        } else {
            system_font_file_faces += 1;
        }
    }
    HtmlFontMemorySnapshot {
        owned_font_bytes,
        system_font_file_faces,
        total_faces: database.len(),
    }
}

pub(in super::super::super) fn current_process_rss_kib() -> Option<usize> {
    let process_id = std::process::id().to_string();
    parse_process_rss(
        katana_render_support::process::ProcessService::create_command("ps")
            .args(["-o", "rss=", "-p", &process_id])
            .output(),
    )
}

pub(super) fn parse_process_rss(output: std::io::Result<std::process::Output>) -> Option<usize> {
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            log::debug!("プロセスの RSS を取得できませんでした: {error}");
            return None;
        }
    };
    if !output.status.success() {
        return None;
    }
    let stdout = match String::from_utf8(output.stdout) {
        Ok(stdout) => stdout,
        Err(error) => {
            log::debug!("プロセスの RSS を取得できませんでした: {error}");
            return None;
        }
    };
    match stdout.trim().parse() {
        Ok(kib) => Some(kib),
        Err(error) => {
            log::debug!("RSS の KiB 表記が不正です: {error}");
            None
        }
    }
}
