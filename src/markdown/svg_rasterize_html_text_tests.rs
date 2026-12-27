use super::*;

#[cfg(target_os = "macos")]
#[test]
fn html_svg_keeps_both_lines_of_authored_middle_baseline_text() -> Result<(), String> {
    const WIDTH: usize = 96;
    const HEIGHT: u32 = 64;
    let svg = concat!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="64">"#,
        r#"<text x="12" y="20" font-family="Noto Sans" font-size="14" dominant-baseline="middle">"#,
        r#"<tspan x="12" dy="0">AB</tspan><tspan x="12" dy="24">CD</tspan>"#,
        "</text></svg>",
    );
    let options = html_rasterizer_options(svg);
    let tree = usvg::Tree::from_str(svg, &options).map_err(|error| error.to_string())?;
    assert!(super::super::html_glyph::has_nested_middle_candidate(&tree));

    let image = SvgRasterizeOps::rasterize_html_svg(svg, 1.0).map_err(|error| error.to_string())?;
    assert_eq!((image.width as usize, image.height), (WIDTH, HEIGHT));
    let (pixels, _) = image.rgba.as_chunks::<RGBA_CHANNELS>();
    let (rows, _) = pixels.as_chunks::<WIDTH>();
    let row_has_ink = |row: &[[u8; RGBA_CHANNELS]; WIDTH]| row.iter().any(|pixel| pixel[3] != 0);
    assert!(rows.iter().take(32).any(row_has_ink));
    assert!(rows.iter().skip(32).any(row_has_ink));
    Ok(())
}

#[test]
fn html_text_measurement_uses_the_same_shaping_as_rasterization() -> Result<(), String> {
    let family = "Noto Sans";
    let prefix = "LibreChat fork to MCP Hub to Code Sandbox in three layers";
    let full = "LibreChat fork to MCP Hub to Code Sandbox in three layers architecture";
    let prefix_width = SvgRasterizeOps::measure_html_text(
        prefix,
        family,
        42.842,
        700,
        false,
        0.42842,
        Some(r#""palt" 1"#),
    )
    .map_err(|error| error.to_string())?;
    let full_width = SvgRasterizeOps::measure_html_text(
        full,
        family,
        42.842,
        700,
        false,
        0.42842,
        Some(r#""palt" 1"#),
    )
    .map_err(|error| error.to_string())?;

    assert!(prefix_width <= 1230.0, "prefix width: {prefix_width}");
    assert!(full_width > 1230.0, "full width: {full_width}");
    Ok(())
}

pub(super) fn distinct_cell_count(
    image: &[u8],
    image_height: u32,
    image_width: usize,
    cell_width: usize,
    cell_count: usize,
) -> usize {
    (0..cell_count)
        .map(|cell| {
            let mut pixels = Vec::with_capacity(cell_width * image_height as usize * RGBA_CHANNELS);
            for row in 0..image_height as usize {
                let start = (row * image_width + cell * cell_width) * RGBA_CHANNELS;
                pixels.extend_from_slice(&image[start..start + cell_width * RGBA_CHANNELS]);
            }
            pixels
        })
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

#[test]
fn rasterizer_prefers_the_bundled_noto_sans_before_system_fonts() -> Result<(), String> {
    let database = html_font_db_for_text("Noto Sans", "KRR");
    let query = usvg::fontdb::Query {
        families: &[usvg::fontdb::Family::Name("Noto Sans")],
        weight: usvg::fontdb::Weight::NORMAL,
        stretch: usvg::fontdb::Stretch::Normal,
        style: usvg::fontdb::Style::Normal,
    };
    let id = database
        .query(&query)
        .ok_or_else(|| "bundled Noto Sans was not found".to_string())?;
    let face = database
        .face(id)
        .ok_or_else(|| "selected Noto Sans face was not found".to_string())?;

    assert!(matches!(face.source, usvg::fontdb::Source::Binary(_)));
    Ok(())
}

#[test]
fn public_and_html_rasterizers_use_separate_font_databases() {
    let public = rasterizer_options();
    let html = html_rasterizer_options("<svg/>");

    assert!(std::sync::Arc::ptr_eq(&public.fontdb, &bundled_font_db()));
    assert!(std::sync::Arc::ptr_eq(
        &html.fontdb,
        &html_font_db_for_markup("<svg/>")
    ));
    assert!(!std::sync::Arc::ptr_eq(&public.fontdb, &html.fontdb));
}
