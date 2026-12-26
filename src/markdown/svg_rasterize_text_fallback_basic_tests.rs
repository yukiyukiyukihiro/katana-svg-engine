use super::*;

#[test]
fn html_font_fallback_is_scoped_to_the_current_database() {
    let bundled = bundled_font_db();
    let bundled_base = matching_font_face(&bundled, "Noto Sans", 400, false);
    let bundled_runs = bundled_base.map(|base| html_font_runs(&bundled, base, "日", 400, false));
    let html = html_font_db_for_text("Noto Sans", "日");
    let html_base = matching_font_face(&html, "Noto Sans", 400, false);
    let used_html_fallback = html_base.is_some_and(|base| {
        !font_has_char(&html, base, '日')
            && html_font_runs(&html, base, "日本日本", 400, false)
                .first()
                .is_some_and(|(fallback, _)| *fallback != base)
    });

    assert!(bundled_runs.is_some_and(|runs| runs.len() == 1));
    assert!(used_html_fallback);
}

#[test]
fn html_font_fallback_accepts_requested_weight_and_style() {
    let html = html_font_db_for_text("Noto Sans", "日");
    let requested_faces = [(700, false), (700, true)]
        .into_iter()
        .map(|(weight, italic)| {
            matching_font_face(&html, "Noto Sans", weight, italic).is_some_and(|base| {
                html_font_runs(&html, base, "日", weight, italic)
                    .first()
                    .is_some_and(|(fallback, _)| {
                        *fallback != base && font_has_char(&html, *fallback, '日')
                    })
            })
        })
        .collect::<Vec<_>>();

    assert_eq!(requested_faces, [true, true]);
}

#[test]
fn html_font_fallback_is_memoized_within_a_render() -> Result<(), String> {
    let database = html_font_db_for_text("Noto Sans", "日");
    let base_face_id = matching_font_face(&database, "Noto Sans", 400, false)
        .ok_or("HTML database must contain the requested base face")?;
    let mut render_faces = HashMap::new();

    let first = cached_html_face(&database, base_face_id, '日', 400, false, &mut render_faces);
    let mut next_render_faces = HashMap::new();
    let second = cached_html_face(
        &database,
        base_face_id,
        '日',
        400,
        false,
        &mut next_render_faces,
    );

    assert_eq!(first, second);
    assert_eq!(render_faces.len(), 1);
    assert_eq!(next_render_faces.len(), 1);
    Ok(())
}
