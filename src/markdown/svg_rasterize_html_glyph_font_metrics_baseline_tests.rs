use super::*;

#[test]
fn font_metrics_are_finite_for_file_and_coretext_faces() -> Result<(), String> {
    for family in FAMILIES {
        let family_database =
            super::super::super::super::super::font::html_font_db_for_text(family, "AV");
        let family_rasterizer = HtmlGlyphRasterizer::new(&family_database);
        for weight in WEIGHTS {
            compare_font_metrics(&family_database, &family_rasterizer, family, weight)?;
        }
    }
    Ok(())
}

fn compare_font_metrics(
    database: &Database,
    rasterizer: &HtmlGlyphRasterizer<'_>,
    family: &str,
    weight: Weight,
) -> Result<(), String> {
    let id = super::super::super::find_face(database, family, weight)?;
    let source = super::super::source_face(database, rasterizer, id)?;
    let (cached, cached_data, cached_index) = super::super::cached_source(rasterizer, id)?;
    let expected = if source.index == 0 {
        source.bytes.clone()
    } else {
        super::super::repacked_face(&source.bytes, source.index)?.0
    };
    super::super::assert_cached_binding(&source, &cached_data, cached_index, &expected)?;
    let system = FontMgr::default()
        .legacy_make_typeface(Some(family), cached.font_style())
        .ok_or("CoreText typeface unavailable")?;
    let skrifa = skrifa_metrics(database, id)?;
    for size in SIZES {
        report_metrics(family, weight, &cached, &system, &skrifa, size)?;
    }
    Ok(())
}

fn skrifa_metrics(database: &Database, id: ID) -> Result<MetricSet, String> {
    let values = database
        .with_face_data(id, |bytes, index| {
            let font = FontRef::from_index(bytes, index).ok()?;
            let location = font.axes().location(std::iter::empty::<(&str, f32)>());
            let metrics = font.metrics(Size::unscaled(), &location);
            Some((metrics, metrics.units_per_em as f32))
        })
        .flatten()
        .ok_or("skrifa metrics unavailable")?;
    let (metrics, upem) = values;
    Ok(skrifa_metric_set(
        metrics.ascent,
        metrics.descent,
        metrics.x_height,
        metrics.cap_height,
        upem,
    ))
}

fn skrifa_metric_set(
    ascent_value: f32,
    descent_value: f32,
    x_height_value: Option<f32>,
    cap_height_value: Option<f32>,
    upem: f32,
) -> MetricSet {
    let ascent = ascent_value.round();
    let descent = descent_value.round();
    let x_height = x_height_value
        .filter(|value| *value > 0.0)
        /* WHY: 欠落時もusvgと同じascent/descent幅の45%を使う。 */
        .unwrap_or((ascent_value - descent_value) * USVG_X_HEIGHT_RATIO)
        .round();
    let cap_height = cap_height_value.unwrap_or(ascent_value).round();
    MetricSet {
        size: upem,
        values: metric_values(ascent, descent, x_height, cap_height),
        x_glyph_height: None,
    }
}

fn report_metrics(
    family: &str,
    weight: Weight,
    cached: &Typeface,
    system: &Typeface,
    skrifa: &MetricSet,
    size: f32,
) -> Result<(), String> {
    let cached_metrics = skia_metrics(cached, size);
    let system_metrics = skia_metrics(system, size);
    let skrifa_metrics = scaled_skrifa(*skrifa, size);
    assert_finite([cached_metrics, system_metrics, skrifa_metrics])?;
    assert_metric_close(cached_metrics, system_metrics)?;
    eprintln!(
        "font_metrics family={family} weight={} size={size:.1} cached={:?}/{:?} system={:?}/{:?} skrifa={:?}/{:?}",
        weight.0,
        cached_metrics.values,
        cached_metrics.x_glyph_height,
        system_metrics.values,
        system_metrics.x_glyph_height,
        skrifa_metrics.values,
        skrifa_metrics.x_glyph_height,
    );
    Ok(())
}
