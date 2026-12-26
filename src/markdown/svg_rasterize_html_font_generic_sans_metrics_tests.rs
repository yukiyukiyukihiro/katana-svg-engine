use super::*;

#[test]
fn empty_line_metrics_return_none_without_database_selection() {
    SvgRasterizeOps::clear_html_line_metrics_cache();
    let observer = decision_observer::Scope::enter();
    for family in [
        "Arial",
        "sans-serif",
        "serif",
        "monospace",
        "KRR missing family",
    ] {
        for (weight, italic) in [(400, false), (500, false), (700, true)] {
            assert!(
                SvgRasterizeOps::with_html_font_render_scope(|| {
                    SvgRasterizeOps::html_line_metrics("", family, 16.0, weight, italic)
                })
                .is_none()
            );
        }
    }
    assert!(
        observer.records().is_empty(),
        "empty metrics must not choose or construct a database"
    );
}

#[test]
fn nonempty_line_metrics_preserve_spaces_and_unicode_fallback() -> Result<(), String> {
    SvgRasterizeOps::clear_html_line_metrics_cache();
    let observer = decision_observer::Scope::enter();
    for family in ["Arial", "sans-serif"] {
        for (weight, italic) in [(400, false), (700, false), (400, true), (700, true)] {
            assert_nonempty_latin_metrics(family, weight, italic)?;
        }
    }
    let unicode = SvgRasterizeOps::with_html_font_render_scope(|| {
        SvgRasterizeOps::html_line_metrics("日本語", "sans-serif", 16.0, 400, false)
    })
    .ok_or("nonempty Unicode fallback lost metrics")?;
    assert!(unicode.0.is_finite() && unicode.1.is_finite() && unicode.0 + unicode.1 > 0.0);
    let records = observer.records();
    assert!(
        records
            .iter()
            .any(|record| record.text == " " && record.key.discovery == DiscoveryMode::KnownOnly)
    );
    assert!(
        records
            .iter()
            .any(|record| record.text == "日本語" && record.key.discovery == DiscoveryMode::Eager)
    );
    Ok(())
}

#[test]
fn diagnose_exact_interaction_aggregate_line_feed_faces_and_metrics() -> Result<(), String> {
    check_aggregate_faces_and_metrics()
}
