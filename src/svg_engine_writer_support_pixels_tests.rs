/* Copyright 2023 the Resvg Authors
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use super::{WRITER_FONT_DIRECTORY, resvg, usvg};
use std::sync::{Arc, OnceLock};
use tiny_skia::{Pixmap, Transform};
pub(super) const RGBA_CHANNELS: usize = 4;
pub(super) const ALPHA_CHANNEL: usize = 3;
const PIXEL_DIAGNOSTIC_PREVIEW_LIMIT: usize = 16;
const PRESERVE_TEXT_CASES: [&str; 9] = [
    "preserve-text-multiple-font-families",
    "preserve-text-on-path",
    "preserve-text-in-clip-path",
    "preserve-text-in-mask",
    "preserve-text-in-pattern",
    "preserve-text-with-dx-and-dy",
    "preserve-text-with-rotate",
    "preserve-text-with-complex-text-decoration",
    "preserve-text-with-nested-baseline-shift",
];

pub(super) fn assert_filter_visible(case_name: &str, original: &Pixmap) {
    if case_name == "filter-with-object-units-multi-use" {
        assert!(
            has_visible_pixels(original),
            "filter control is transparent"
        );
    }
}

pub(super) fn has_visible_pixels(pixmap: &Pixmap) -> bool {
    pixmap.pixels().iter().any(|pixel| pixel.alpha() != 0)
}

pub(super) fn render_tree(tree: &usvg::Tree) -> Result<Pixmap, String> {
    let size = tree.size().to_int_size();
    let mut pixmap = Pixmap::new(size.width(), size.height())
        .ok_or("writer fixture pixmap allocation failed")?;
    resvg::render(tree, Transform::identity(), &mut pixmap.as_mut());
    Ok(pixmap)
}

pub(super) fn assert_rgba_pixel(
    pixmap: &Pixmap,
    point: (u32, u32),
    expected: (u8, u8, u8, u8),
) -> Result<(), String> {
    let actual = pixmap
        .pixel(point.0, point.1)
        .map(|pixel| (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()));
    if actual != Some(expected) {
        assert_eq!(
            actual,
            Some(expected),
            "pixel ({},{}) in {}x{} RGBA image; first {} pixels: [{}]",
            point.0,
            point.1,
            pixmap.width(),
            pixmap.height(),
            PIXEL_DIAGNOSTIC_PREVIEW_LIMIT,
            pixel_preview(pixmap)
        );
    }
    Ok(())
}

pub(super) fn pixel_preview(pixmap: &Pixmap) -> String {
    pixmap
        .data()
        .as_chunks::<RGBA_CHANNELS>()
        .0
        .iter()
        .take(PIXEL_DIAGNOSTIC_PREVIEW_LIMIT)
        .enumerate()
        .map(|(index, rgba)| {
            let x = index as u32 % pixmap.width();
            let y = index as u32 / pixmap.width();
            format!("({x},{y})={:?}", [rgba[0], rgba[1], rgba[2], rgba[3]])
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(in super::super) fn upstream_writer_font_database()
-> Result<Arc<usvg::fontdb::Database>, String> {
    static DATABASE: OnceLock<Result<Arc<usvg::fontdb::Database>, String>> = OnceLock::new();
    DATABASE.get_or_init(load_upstream_fonts).clone()
}

fn load_upstream_fonts() -> Result<Arc<usvg::fontdb::Database>, String> {
    let entries = std::fs::read_dir(WRITER_FONT_DIRECTORY).map_err(|error| error.to_string())?;
    let mut paths = entries
        .map(|entry| {
            entry
                .map(|entry| entry.path())
                .map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let mut database = usvg::fontdb::Database::new();
    for path in paths {
        if matches!(
            path.extension().and_then(|value| value.to_str()),
            Some("ttf" | "ttc" | "otf" | "otc" | "TTF" | "TTC" | "OTF" | "OTC")
        ) && let Err(error) = database.load_font_file(&path)
        {
            log::warn!("Failed to load '{}' cause {}.", path.display(), error);
        }
    }
    database.set_serif_family("Noto Serif");
    database.set_sans_serif_family("Noto Sans");
    database.set_cursive_family("Yellowtail");
    database.set_fantasy_family("Sedgwick Ave Display");
    database.set_monospace_family("Noto Mono");
    Ok(Arc::new(database))
}

pub(super) fn writer_options(case_name: &str) -> usvg::WriteOptions {
    usvg::WriteOptions {
        id_prefix: (case_name == "filter-id-with-prefix").then(|| "prefix-".to_owned()),
        preserve_text: PRESERVE_TEXT_CASES.contains(&case_name),
        coordinates_precision: 4,
        transforms_precision: 4,
        ..usvg::WriteOptions::default()
    }
}
