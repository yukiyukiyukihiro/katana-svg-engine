use super::*;

#[test]
fn last_width_removal_releases_its_face_generation() {
    with_file_database(|database, face, _| {
        with_width(database, face, FIRST_TEXT, |_| {
            assert_cache_counts(database, 1, 1, FIRST_TEXT.len());
            SHAPED_RUN_CACHE.with(|cache| {
                let mut entries = cache.borrow_mut();
                let entry = super::super::shaped_run_cache_entry(&mut entries, database);
                super::super::generation::remove_width(entry, &key(face, FIRST_TEXT));
            });
            assert_cache_counts(database, 0, 0, 0);
            assert!(cached_shaped_run_width(database, &key(face, FIRST_TEXT)).is_none());
            assert!(cached_shaped_run(database, face, FIRST_TEXT, font(), None).is_some());
            assert_cache_counts(database, 1, 1, FIRST_TEXT.len());
        });
    });
}

#[test]
fn svg_endpoint_cache_rejects_atomic_font_file_replacement() {
    with_file_database(|database, face, path| {
        let first = super::super::cached_svg_run(database, face, FIRST_TEXT, font());
        assert!(first.is_some());
        let record = super::super::cached_shaped_run_record(database, &key(face, FIRST_TEXT));
        assert!(record.is_some_and(|run| run.svg_endpoints.is_some()));
        let replacement = path.with_extension("svg-replacement.ttf");
        assert!(std::fs::write(&replacement, [FONT_BYTES, &[0_u8][..]].concat()).is_ok());
        assert!(std::fs::rename(replacement, path).is_ok());
        assert!(super::super::cached_shaped_run_record(database, &key(face, FIRST_TEXT)).is_none());
        let current = super::super::cached_svg_run(database, face, FIRST_TEXT, font());
        assert!(current.is_some());
        let record = super::super::cached_shaped_run_record(database, &key(face, FIRST_TEXT));
        assert!(record.is_some_and(|run| run.svg_endpoints.is_some()));
    });
}

#[test]
fn replacement_between_validation_and_insertion_cannot_stamp_old_metrics_as_new()
-> Result<(), String> {
    for svg in [false, true] {
        let mut result = Ok(());
        with_file_database(|database, face, path| {
            result = assert_replacement_race(database, face, path, svg);
        });
        result?;
    }
    Ok(())
}

fn assert_replacement_race(
    database: &Arc<Database>,
    face: ID,
    path: &Path,
    svg: bool,
) -> Result<(), String> {
    let before = super::super::font_source_generation(database, face);
    let (advance, ascent, descent) = measured_file_metrics(database, face)?;
    let validated = super::super::font_source_generation(database, face);
    assert_eq!(before, validated);
    let current = replace_file_after_validation(database, face, path, &validated)?;
    let run_key = key(face, FIRST_TEXT);
    cache_validated_metrics(
        database,
        run_key.clone(),
        &validated,
        advance,
        ascent,
        descent,
        svg,
    );
    assert_current_generation_rejects_stale_run(database, face, &run_key, &validated, &current);
    Ok(())
}

fn measured_file_metrics(database: &Arc<Database>, face: ID) -> Result<(f32, f32, f32), String> {
    let metrics = super::super::super::harfrust::shape_svg_run_metrics_with_face(
        database,
        face,
        FIRST_TEXT,
        font(),
        false,
    )
    .ok_or("actual file must shape before replacement")?
    .0;
    Ok((metrics.advance, metrics.ascent, metrics.descent))
}

fn replace_file_after_validation(
    database: &Arc<Database>,
    face: ID,
    path: &Path,
    validated: &super::super::FontSourceGeneration,
) -> Result<super::super::FontSourceGeneration, String> {
    let replacement = path.with_extension("between-validation-and-insertion.ttf");
    std::fs::write(&replacement, [FONT_BYTES, &[0_u8][..]].concat())
        .map_err(|error| error.to_string())?;
    std::fs::rename(replacement, path).map_err(|error| error.to_string())?;
    let current = super::super::font_source_generation(database, face);
    assert_ne!(validated, &current);
    Ok(current)
}

fn cache_validated_metrics(
    database: &Arc<Database>,
    run_key: ShapedRunKey,
    validated: &super::super::FontSourceGeneration,
    advance: f32,
    ascent: f32,
    descent: f32,
    svg: bool,
) {
    if svg {
        super::super::cache_shaped_run_record(
            database,
            run_key,
            super::super::CachedShapedRun {
                advance,
                svg_endpoints: Some((ascent, descent)),
                ink_bounds: None,
            },
            validated.clone(),
        );
    } else {
        super::super::cache_shaped_run_width(database, run_key, advance, validated.clone());
    }
}
