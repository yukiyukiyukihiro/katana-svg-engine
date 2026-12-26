use super::{HARFRUST_SCALE, face_cache, usvg};

pub(in super::super) fn committed_character_metrics(
    database: &usvg::fontdb::Database,
    face_id: usvg::fontdb::ID,
    face: &face_cache::FontHandle,
    glyphs: &harfrust::Buffer,
    text: &str,
) -> Option<Vec<(f32, f32)>> {
    let metrics = collect_character_metrics(glyphs, text, 1.0 / HARFRUST_SCALE)?;
    face_cache::commit_file_font(database, face_id, face).then_some(metrics)
}

pub(super) fn collect_character_metrics(
    glyphs: &harfrust::Buffer,
    text: &str,
    scale: f32,
) -> Option<Vec<(f32, f32)>> {
    collect_glyph_character_metrics(text, scale, || {
        glyphs
            .glyph_infos()
            .iter()
            .zip(glyphs.glyph_positions())
            .map(|(info, position)| (info.cluster, position.x_advance, position.x_offset))
    })
}

pub(in super::super) fn collect_glyph_character_metrics<I>(
    text: &str,
    scale: f32,
    glyphs: impl FnOnce() -> I,
) -> Option<Vec<(f32, f32)>>
where
    I: Iterator<Item = (u32, i32, i32)>,
{
    let character_starts = text
        .char_indices()
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    let mut metrics = vec![(0.0, 0.0); character_starts.len()];
    let mut seen = vec![false; character_starts.len()];
    for (cluster, advance, offset) in glyphs() {
        let character_index = character_starts.binary_search(&(cluster as usize)).ok()?;
        metrics[character_index].0 += advance as f32 * scale;
        if !seen[character_index] {
            metrics[character_index].1 = offset as f32 * scale;
            seen[character_index] = true;
        }
    }
    seen.into_iter().all(|seen| seen).then_some(metrics)
}
