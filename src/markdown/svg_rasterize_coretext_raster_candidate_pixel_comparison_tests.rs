use super::*;

pub(super) fn bitmap_context() -> CGContext {
    let color_space = CGColorSpace::create_device_rgb();
    let context = CGContext::create_bitmap_context(
        None,
        WIDTH,
        HEIGHT,
        BITS_PER_COMPONENT,
        WIDTH * CHANNELS,
        &color_space,
        kCGImageAlphaPremultipliedLast,
    );
    context.set_allows_font_smoothing(true);
    context.set_should_smooth_fonts(true);
    context.set_allows_antialiasing(true);
    context.set_should_antialias(true);
    context.set_allows_font_subpixel_positioning(true);
    context.set_should_subpixel_position_fonts(true);
    context.set_rgb_fill_color(0.0, 0.0, 0.0, 1.0);
    context
}

pub(super) fn glyph_positions(glyphs: &[resvg::usvg::layout::PositionedGlyph]) -> Vec<CGPoint> {
    glyphs
        .iter()
        .map(|glyph| {
            let transform = glyph.transform();
            /* WHY: CoreTextの下原点を、共通fixtureの上原点へ対応させる。 */
            CGPoint::new(
                f64::from(transform.tx),
                f64::from(HEIGHT as f32 - transform.ty),
            )
        })
        .collect()
}

pub(super) fn assert_glyph_contract(
    span: &super::super::super::PreparedSpan,
    typeface: &Typeface,
    skia_pixels: &[u8],
    coretext_pixels: &[u8],
) -> Result<(), String> {
    if span.glyph_ids.is_empty()
        || span.glyph_ids.len() != span.glyphs.len()
        || typeface.count_glyphs() == 0
    {
        return Err("physical glyph contract is empty".to_string());
    }
    assert_pixels("Skia", skia_pixels)?;
    assert_pixels("CoreText", coretext_pixels)
}

fn assert_premultiplied(label: &str, pixels: &[u8]) -> Result<(), String> {
    if pixels.as_chunks::<CHANNELS>().0.iter().any(|pixel| {
        pixel[..ALPHA_CHANNEL]
            .iter()
            .any(|channel| *channel > pixel[ALPHA_CHANNEL])
    }) {
        return Err(format!("{label} pixels are not premultiplied RGBA"));
    }
    Ok(())
}

pub(super) fn assert_pixels(label: &str, pixels: &[u8]) -> Result<(), String> {
    if pixels.len() != WIDTH * HEIGHT * CHANNELS {
        return Err(format!("{label} canvas size changed"));
    }
    if !pixels
        .as_chunks::<CHANNELS>()
        .0
        .iter()
        .any(|pixel| pixel[ALPHA_CHANNEL] != 0)
    {
        return Err(format!("{label} produced no ink"));
    }
    assert_premultiplied(label, pixels)
}

pub(super) fn pixel_delta(left: &[u8], right: &[u8]) -> (usize, u8) {
    left.iter()
        .zip(right)
        .fold((0, 0), |(count, maximum), (left, right)| {
            let delta = left.abs_diff(*right);
            (count + usize::from(delta != 0), maximum.max(delta))
        })
}

pub(super) fn save_probe_images(skia: &[u8], coretext: &[u8]) -> Result<(), String> {
    let directory = match std::env::var("KRR_CORETEXT_PROBE_OUTPUT") {
        Ok(directory) => directory,
        Err(std::env::VarError::NotPresent) => return Ok(()),
        Err(error) => return Err(format!("KRR_CORETEXT_PROBE_OUTPUT: {error}")),
    };
    let directory = std::path::Path::new(&directory);
    if !directory.is_absolute() {
        return Err("KRR_CORETEXT_PROBE_OUTPUT must be absolute".to_string());
    }
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let width = u32::try_from(WIDTH).map_err(|_| "probe width overflow")?;
    let height = u32::try_from(HEIGHT).map_err(|_| "probe height overflow")?;
    write_probe_png(&directory.join("skia.png"), skia, width, height)?;
    write_probe_png(&directory.join("coretext.png"), coretext, width, height)
}

fn write_probe_png(
    path: &std::path::Path,
    pixels: &[u8],
    width: u32,
    height: u32,
) -> Result<(), String> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    image::codecs::png::PngEncoder::new(std::io::BufWriter::new(file))
        .write_image(pixels, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|error| error.to_string())
}
