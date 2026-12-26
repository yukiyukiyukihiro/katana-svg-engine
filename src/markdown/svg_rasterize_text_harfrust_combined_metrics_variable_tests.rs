use super::{CombinedMeasurement, FONT_BYTES, FontShape, RawRunCell, combined_measurement};
use resvg::usvg::fontdb::{Database, Source};
use rustybuzz::ttf_parser::{Face, Tag};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Arc};

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;
const SFNT_SHA: &str = "f0b8414e5c903579bfd9dbca230a49f9063d92c6d622c6700f121a50a61e06ba";
const VARIABLE_FONT_SIZE: f32 = 18.25;
const REGULAR_WEIGHT: u16 = 400;
const BOLD_WEIGHT: u16 = 700;
const SAMPLE_LETTER_SPACING: f32 = 0.25;
const METRIC_ROUNDING_EPSILON: f32 = 0.0001;

#[test]
fn variable_sources_read_back_weight_and_preserve_width_bits() -> TestResult<()> {
    let (path, bytes) = recursive_input()?;
    for source in [
        Source::Binary(Arc::new(bytes.clone())),
        Source::SharedFile(path.clone(), Arc::new(bytes.clone())),
        Source::File(path.clone()),
    ] {
        verify_variable_source(&bytes, source)?;
    }
    assert_eq!(
        Sha256::digest(std::fs::read(path)?)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        SFNT_SHA
    );
    Ok(())
}

#[test]
fn existing_resolver_mixed_fallback_cells_follow_each_actual_face() -> TestResult<()> {
    let (path, bytes) = recursive_input()?;
    let (db, family) = mixed_database(&bytes)?;
    verify_mixed_cells(&bytes, &db, &family)?;
    assert_eq!(
        Sha256::digest(std::fs::read(path)?)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        SFNT_SHA
    );
    Ok(())
}

#[path = "svg_rasterize_text_harfrust_combined_metrics_variable_font_source_tests.rs"]
mod font_source_tests;
use font_source_tests::{
    mixed_database, recursive_input, verify_mixed_cells, verify_variable_source,
};
