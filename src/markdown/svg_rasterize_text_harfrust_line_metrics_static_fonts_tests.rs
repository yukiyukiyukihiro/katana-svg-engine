use super::*;

#[test]
fn library_table_line_metrics_match_full_parser_for_real_static_face() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(include_bytes!("../../assets/fonts/NotoSans-Regular.ttf").to_vec());
    let id = database.faces().next().ok_or("real font face absent")?.id;
    SvgRasterizeOps::with_html_font_render_scope(|| {
        for size in LINE_METRIC_TEST_SIZES {
            let expected = database
                .with_face_data(id, |data, index| legacy_metrics(data, index, size))
                .flatten()
                .ok_or("legacy real font metrics absent")?;
            let actual = cached_face_line_metrics(&database, id, size)
                .map_err(|()| "generation or poison rejected")?
                .ok_or("cached real font metrics absent")?;
            assert_eq!(actual, expected);
        }
        Ok(())
    })
}
#[test]
fn unsorted_real_face_uses_legacy_metrics() -> Result<(), String> {
    directory_fallback_metrics(false)
}

#[test]
fn duplicate_real_face_uses_legacy_metrics() -> Result<(), String> {
    directory_fallback_metrics(true)
}
