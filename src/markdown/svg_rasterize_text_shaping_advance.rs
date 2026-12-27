use super::{FontShape, advance_runs, matching_font_face, resolved_font_runs, usvg};

pub(in super::super) fn shaped_text_width_in_database_with_trim(
    database: &std::sync::Arc<usvg::fontdb::Database>,
    text: &str,
    font_family: &str,
    font: FontShape,
    letter_spacing: f32,
    font_feature_settings: Option<&str>,
) -> Option<f32> {
    let base_face_id = matching_font_face(database, font_family, font.weight, font.italic)?;
    let advance = shaped_runs_advance(
        database,
        base_face_id,
        font_family,
        text,
        font,
        font_feature_settings,
    )?;
    let spacing = text.chars().count().saturating_sub(1) as f32 * letter_spacing;
    Some(advance + spacing)
}

pub(super) fn shaped_runs_advance(
    database: &std::sync::Arc<usvg::fontdb::Database>,
    base_face_id: usvg::fontdb::ID,
    font_family: &str,
    text: &str,
    shape: FontShape,
    font_feature_settings: Option<&str>,
) -> Option<f32> {
    let runs = resolved_font_runs(
        database,
        base_face_id,
        font_family,
        text,
        shape.weight,
        shape.italic,
    );
    #[cfg(all(any(test, feature = "test-support"), target_os = "macos"))]
    for (face_id, _) in &runs {
        super::super::font::record_actual_selected_face(database, Some(*face_id));
    }
    advance_runs(database, runs, shape, font_feature_settings)
}
