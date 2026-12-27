use super::{TextSpacingTrim, fallback_text_width, measure_html_text};

const MEASUREMENT_SIZE: f32 = 16.0;
const REGULAR_WEIGHT: u16 = 400;
const PREPARED_CASES: [(&str, &str, u16, bool); 3] = [
    ("Prepared AV", "Arial", 400, false),
    ("Prepared AV", "Arial", 700, true),
    ("日本 AV", "Noto Sans", 400, false),
];

#[test]
fn prepared_token_and_width_keep_one_database_snapshot_and_legacy_status()
-> Result<(), Box<dyn std::error::Error>> {
    super::super::SvgRasterizeOps::with_html_font_render_scope(|| {
        for (text, family, weight, italic) in PREPARED_CASES {
            let prepared = super::super::SvgRasterizeOps::prepare_html_text_measurement(
                text,
                family,
                16.0,
                weight,
                italic,
                1.0,
                Some("'kern' 1"),
            );
            let actual = measure_prepared_snapshot(&prepared)?;
            let expected = super::measure_html_text_with_cache_status(
                text,
                family,
                16.0,
                weight,
                italic,
                1.0,
                Some("'kern' 1"),
            )?;
            assert_eq!(actual, expected);
        }
        Ok(())
    })
}

fn measure_prepared_snapshot(
    prepared: &super::PreparedHtmlTextMeasurement<'_>,
) -> Result<(f32, bool), super::SvgRasterizeError> {
    let snapshot = std::sync::Arc::clone(prepared.database_snapshot());
    let token_key = prepared.token().map(super::HtmlTextMeasurementToken::key);
    let actual = prepared.measure_with_cache_status()?;
    assert!(std::sync::Arc::ptr_eq(
        &snapshot,
        prepared.database_snapshot()
    ));
    assert_eq!(
        token_key,
        prepared.token().map(super::HtmlTextMeasurementToken::key)
    );
    Ok(actual)
}

#[cfg(unix)]
const PREPARED_FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");

#[cfg(unix)]
struct PreparedGenerationFixture {
    _directory: super::probe_test_support::TempProbeDirectory,
    path: std::path::PathBuf,
    key: super::super::font::DatabaseKey,
    database: std::sync::Arc<resvg::usvg::fontdb::Database>,
}

#[cfg(unix)]
impl PreparedGenerationFixture {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        use resvg::usvg::fontdb::{Database, Source};
        let directory = super::probe_test_support::TempProbeDirectory::create()?;
        let path = directory.file("prepared-generation.ttf");
        std::fs::write(&path, PREPARED_FONT_BYTES)?;
        let mut database = Database::new();
        assert!(
            !database
                .load_font_source(Source::File(path.clone()))
                .is_empty()
        );
        let key = super::super::font::DatabaseKey::eager(
            super::super::font::HtmlFontRequest::from_text("Prepared Generation Fixture", "A"),
        );
        Ok(Self {
            _directory: directory,
            path,
            key,
            database: std::sync::Arc::new(database),
        })
    }
}

#[cfg(unix)]
fn record_prepared_generation_attempt(
    fixture: &PreparedGenerationFixture,
    tokens: &mut Vec<Option<super::HtmlTextMeasurementToken>>,
) -> std::io::Result<()> {
    let prepared = super::super::SvgRasterizeOps::prepare_html_text_measurement(
        "A",
        "Noto Sans",
        MEASUREMENT_SIZE,
        REGULAR_WEIGHT,
        false,
        0.0,
        None,
    );
    tokens.push(prepared.token().cloned());
    let fixture_token = super::HtmlTextMeasurementToken::for_selected_database(
        "Prepared Generation Fixture",
        &fixture.key,
        &fixture.database,
    );
    if tokens.len() == 1 {
        assert!(fixture_token.is_some());
        let mut changed = PREPARED_FONT_BYTES.to_vec();
        changed.push(0);
        std::fs::write(&fixture.path, changed)?;
    }
    Ok(())
}

#[path = "svg_rasterize_text_prepared_fonts_tests.rs"]
mod prepared_fonts_tests;

#[path = "svg_rasterize_text_measurement_api_tests.rs"]
mod measurement_api_tests;
