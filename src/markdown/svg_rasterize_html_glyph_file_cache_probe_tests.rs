use super::super::{HTML_FONT_MANAGER, HtmlGlyphRasterizer, ttc};
use super::{FAMILY, find_face};
use resvg::usvg::fontdb::{Database, ID, Weight};
use serde_json::{Value, json};
use skia_safe::{Data, FontMgr, Typeface};
use std::collections::BTreeSet;
use std::time::Instant;

#[path = "svg_rasterize_html_glyph_file_mapping_tests.rs"]
mod mapping_tests;

const ITERATIONS: usize = 30;
const SAMPLE: &str = "AV";

struct SelectedSource {
    path: std::path::PathBuf,
    index: u32,
    bytes: Vec<u8>,
}

fn measure_metadata(rasterizer: &HtmlGlyphRasterizer<'_>, id: ID) -> Result<u128, String> {
    let started = Instant::now();
    if rasterizer.face_metadata(id)?.unsupported {
        return Err("selected face is unsupported by the file glyph path".to_string());
    }
    Ok(started.elapsed().as_nanos())
}

fn measure_mapping(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    id: ID,
    path: &std::path::Path,
) -> Result<(Data, u128), String> {
    let started = Instant::now();
    let data = rasterizer.map_face_data(id, path)?;
    Ok((data, started.elapsed().as_nanos()))
}

fn measure_typeface_creation(
    manager: &FontMgr,
    data: &Data,
    source: &SelectedSource,
) -> Result<u128, String> {
    let started = Instant::now();
    let face = ttc::create_physical_typeface(data, source.index, manager)?
        .ok_or("phase physical typeface creation unavailable")?;
    let elapsed = started.elapsed().as_nanos();
    prove_face(&face, &source.bytes, source.index)?;
    Ok(elapsed)
}

fn prove_face(face: &Typeface, bytes: &[u8], index: u32) -> Result<u32, String> {
    let (data, actual_index) = face
        .to_existing_font_data()
        .ok_or("typeface source proof unavailable")?;
    if actual_index != index || data.as_bytes() != bytes {
        return Err(
            "typeface bytes or face index differ from selected physical source".to_string(),
        );
    }
    Ok(face.unique_id())
}

fn path_profile(elapsed_ns: u128, ids: &[u32], calls: usize) -> Value {
    json!({ "rasterizer_constructions": calls, "ensure_calls": calls, "total_ns": elapsed_ns,
        "unique_typeface_ids": unique_count(ids) })
}

fn unique_count(ids: &[u32]) -> usize {
    ids.iter().copied().collect::<BTreeSet<_>>().len()
}

#[path = "svg_rasterize_html_glyph_file_cache_probe_cache_profile_tests.rs"]
mod cache_profile_tests;
