use super::*;

pub(super) fn coretext_png(
    output: &Path,
    index: usize,
    font_bytes: &[u8],
    buffer: &harfrust::Buffer,
    text: &str,
) -> Result<Value> {
    let width = CANVAS_WIDTH;
    let height = CANVAS_HEIGHT;
    let mut context = bitmap_context();
    let (glyphs, positions) = glyph_inputs(buffer);
    let rgba = render_coretext(&mut context, font_bytes, &glyphs, &positions)?;
    let path = output.join(format!("coretext-{index:02}.png"));
    let png_sha = write_png(&path, &rgba, width, height)?;
    Ok(json!({
        "path": path,
        "png_sha256": png_sha,
        "rgba_sha256": digest_hex(&rgba),
        "width": width,
        "height": height,
        "text": text,
    }))
}

fn glyph_inputs(buffer: &harfrust::Buffer) -> (Vec<u16>, Vec<CGPoint>) {
    let glyphs = buffer
        .glyph_infos()
        .iter()
        .map(|glyph| glyph.glyph_id as u16)
        .collect::<Vec<_>>();
    (glyphs, glyph_positions(buffer))
}

fn render_coretext(
    context: &mut CGContext,
    font_bytes: &[u8],
    glyphs: &[u16],
    positions: &[CGPoint],
) -> Result<Vec<u8>> {
    if CORETEXT_POINT_SIZE != f64::from(DIAGNOSTIC_FONT_SIZE) {
        return Err("CoreText diagnostic size mismatch".into());
    }
    let descriptor = create_font_descriptor(font_bytes)
        .map_err(|_| "CoreText font descriptor creation failed")?;
    let font = new_from_descriptor(&descriptor, CORETEXT_POINT_SIZE);
    font.draw_glyphs(glyphs, positions, context.clone());
    Ok(context.data().to_vec())
}

fn bitmap_context() -> CGContext {
    let color_space = CGColorSpace::create_device_rgb();
    let context = CGContext::create_bitmap_context(
        None,
        CANVAS_WIDTH as usize,
        CANVAS_HEIGHT as usize,
        BITS_PER_COMPONENT,
        CANVAS_WIDTH as usize * RGBA_CHANNEL_COUNT,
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
    /* WHY: CoreGraphicsはy-upなので、SVGの上原点baselineを反転して渡す。 */
    context
}

fn glyph_positions(buffer: &harfrust::Buffer) -> Vec<CGPoint> {
    let mut x = 0.0_f64;
    buffer
        .glyph_positions()
        .iter()
        .map(|position| {
            let point = CGPoint::new(
                x + f64::from(position.x_offset) / f64::from(HARFRUST_SCALE),
                f64::from(CANVAS_HEIGHT) - BASELINE_Y
                    + f64::from(position.y_offset) / f64::from(HARFRUST_SCALE),
            );
            x += f64::from(position.x_advance) / f64::from(HARFRUST_SCALE);
            point
        })
        .collect()
}

pub(super) fn krr_png(
    output: &Path,
    index: usize,
    svg: &str,
    options: &usvg::Options,
) -> Result<Value> {
    let tree = usvg::Tree::from_str(svg, options)?;
    let mut pixmap =
        tiny_skia::Pixmap::new(CANVAS_WIDTH, CANVAS_HEIGHT).ok_or("pixmap unavailable")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    let rgba = pixmap.data().to_vec();
    let path = output.join(format!("krr-{index:02}.png"));
    let png_sha = write_png(&path, &rgba, CANVAS_WIDTH, CANVAS_HEIGHT)?;
    Ok(json!({
        "path": path,
        "png_sha256": png_sha,
        "rgba_sha256": digest_hex(&rgba),
        "width": CANVAS_WIDTH,
        "height": CANVAS_HEIGHT,
    }))
}

fn write_png(path: &Path, rgba: &[u8], width: u32, height: u32) -> Result<String> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    image::codecs::png::PngEncoder::new(std::io::BufWriter::new(file)).write_image(
        rgba,
        width,
        height,
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(digest_hex(&std::fs::read(path)?))
}
