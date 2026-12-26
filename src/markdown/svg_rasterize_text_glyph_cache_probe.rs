use super::{Arc, Database, FontSourceGeneration, ID, cmap_cache, probe_font_has_char};

pub(super) fn probe_font_with_cmap(
    database: &Arc<Database>,
    id: ID,
    character: char,
    generation: &FontSourceGeneration,
) -> Option<bool> {
    if !generation.is_file() || !generation.durable_reusable() {
        return probe_font_has_char(database, id, character);
    }
    match cmap_cache::probe_file(database, id, generation, character) {
        cmap_cache::ProbeResult::Complete(result) => result,
        cmap_cache::ProbeResult::UseOriginal => probe_font_has_char(database, id, character),
    }
}
