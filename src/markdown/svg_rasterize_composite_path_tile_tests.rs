use super::{Rect, TILE_BORDER, TILE_SIZE, TILE_STEP, coverage, has_curve, tile_origins};
use resvg::usvg;
use std::cell::RefCell;
use tiny_skia::{Color, Pixmap, Transform};

#[path = "svg_rasterize_composite_path_tile_partition_tests.rs"]
mod partition_tests;

const WIDTH: u32 = 512;
const HEIGHT: u32 = 128;
const CROP_X: u32 = 30;
const CHANNELS: usize = 4;
const TRANSLUCENT_BACKDROP: [u8; CHANNELS] = [32, 64, 96, 128];
const CURVE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="128"><path d="M220 30 C240 5 280 5 300 30 C280 55 240 55 220 30 Z" fill="#ff0000" stroke="#0000ff" stroke-width="3"/></svg>"##;
const LINE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="128"><path d="M220 30 L300 30 L300 60 Z" fill="#ff0000"/></svg>"##;
const NESTED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="128"><svg x="200" y="10" width="120" height="100"><svg x="10" y="5" width="100" height="80"><path d="M10 30 C25 0 65 0 80 30 C65 60 25 60 10 30 Z" fill="#ff0000"/></svg></svg></svg>"##;

fn path(tree: &usvg::Tree) -> Result<&usvg::Path, String> {
    match tree.root().children().first() {
        Some(usvg::Node::Path(path)) => Ok(path),
        _ => Err("path missing".to_owned()),
    }
}

struct FallbackText;

impl super::super::super::TextRasterizer for FallbackText {
    fn render(
        &self,
        _: &usvg::Text,
        _: Transform,
        _: &mut tiny_skia::PixmapMut<'_>,
    ) -> Result<bool, String> {
        Ok(false)
    }
}

#[test]
fn nested_generated_clips_keep_curve_inside_viewports() -> Result<(), String> {
    let tree =
        usvg::Tree::from_str(NESTED, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let mut pixels = Pixmap::new(WIDTH, HEIGHT).ok_or("allocation failed")?;
    super::super::super::SvgCompositeRenderer::render_with_text(
        &tree,
        Transform::identity(),
        &mut pixels.as_mut(),
        &super::super::super::AuthoredClipInfo::default(),
        Some(&FallbackText),
    )?;
    assert_eq!(
        pixels.pixel(250, 45).ok_or("missing inside pixel")?.red(),
        255
    );
    assert_eq!(
        pixels
            .pixel(195, 45)
            .ok_or("missing outside pixel")?
            .alpha(),
        0
    );
    Ok(())
}

#[test]
fn cropped_curve_keeps_frame_tile_origin_and_transparent_backdrop() -> Result<(), String> {
    let tree = usvg::Tree::from_str(CURVE, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let node = path(&tree)?;
    for scale in [1.0, 1.5] {
        let scratch = RefCell::default();
        let mut full = canvas(WIDTH)?;
        let mut cropped = canvas(WIDTH - CROP_X)?;
        let transform = Transform::from_scale(scale, scale);
        super::super::render_if_supported_at_origin(
            node,
            transform,
            &mut full.as_mut(),
            Some(frame_context(0, &scratch)),
        )?;
        let address = buffer_address(&scratch, "tile work buffer missing")?;
        let local = Transform::from_translate(-(CROP_X as f32), 0.0).pre_concat(transform);
        super::super::render_if_supported_at_origin(
            node,
            local,
            &mut cropped.as_mut(),
            Some(frame_context(CROP_X as i32, &scratch)),
        )?;
        let reused = buffer_address(&scratch, "tile work buffer missing after reuse")?;
        assert_eq!(reused, address);
        assert_crop_equal(&full, &cropped);
    }
    Ok(())
}

#[test]
fn curve_with_overflowing_transformed_bounds_uses_untiled_renderer() -> Result<(), String> {
    let tree = usvg::Tree::from_str(CURVE, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let node = path(&tree)?;
    let transform = Transform::from_scale(f32::MAX, 1.0);
    assert!(node.stroke_bounding_box().transform(transform).is_none());

    let mut tiled = canvas(WIDTH)?;
    let mut direct = canvas(WIDTH)?;
    assert!(super::super::render_if_supported_at_origin(
        node,
        transform,
        &mut tiled.as_mut(),
        Some(frame_context(0, &RefCell::default())),
    )?);
    assert!(super::super::render_if_supported_at_origin(
        node,
        transform,
        &mut direct.as_mut(),
        None,
    )?);
    assert_eq!(tiled.data(), direct.data());
    Ok(())
}

#[test]
fn offscreen_curve_leaves_translucent_backdrop_unchanged() -> Result<(), String> {
    let tree = usvg::Tree::from_str(CURVE, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let mut pixels = canvas(WIDTH)?;
    let scratch = RefCell::default();
    let original = pixels.data().to_vec();
    assert!(super::super::render_if_supported_at_origin(
        path(&tree)?,
        Transform::from_translate(1000.0, 0.0),
        &mut pixels.as_mut(),
        Some(frame_context(0, &scratch)),
    )?);
    assert!(scratch.borrow().is_none());
    assert_eq!(pixels.data(), original);
    Ok(())
}

#[test]
fn overflowing_tile_origin_returns_error_without_changing_pixels() -> Result<(), String> {
    let tree = usvg::Tree::from_str(CURVE, &usvg::Options::default()).map_err(|e| e.to_string())?;
    for origin in [(i32::MAX, 0), (0, i32::MAX)] {
        let mut pixels = canvas(WIDTH)?;
        let original = pixels.data().to_vec();
        let context = super::super::super::TileContext {
            origin,
            frame: (WIDTH as i32, HEIGHT),
            scratch: &RefCell::default(),
        };
        let result = super::super::render_if_supported_at_origin(
            path(&tree)?,
            Transform::identity(),
            &mut pixels.as_mut(),
            Some(context),
        );
        assert_eq!(result.err().as_deref(), Some("tile bounds overflow"));
        assert_eq!(pixels.data(), original);
    }
    Ok(())
}

fn buffer_address(
    scratch: &RefCell<Option<super::super::super::TileScratch>>,
    missing: &str,
) -> Result<*const u8, String> {
    let mut buffer = scratch.borrow_mut();
    let tile = buffer.as_mut().ok_or(missing)?;
    Ok(tile.as_mut().as_ptr())
}

fn frame_context(
    x: i32,
    scratch: &RefCell<Option<super::super::super::TileScratch>>,
) -> super::super::super::TileContext<'_> {
    super::super::super::TileContext {
        origin: (x, 0),
        frame: (WIDTH as i32, HEIGHT),
        scratch,
    }
}

fn canvas(width: u32) -> Result<Pixmap, String> {
    let mut pixmap = Pixmap::new(width, HEIGHT).ok_or("allocation failed")?;
    let [red, green, blue, alpha] = TRANSLUCENT_BACKDROP;
    pixmap.fill(Color::from_rgba8(red, green, blue, alpha));
    Ok(pixmap)
}

fn assert_crop_equal(full: &Pixmap, cropped: &Pixmap) {
    for y in 0..HEIGHT as usize {
        let start = (y * WIDTH as usize + CROP_X as usize) * CHANNELS;
        let length = (WIDTH - CROP_X) as usize * CHANNELS;
        let crop_start = y * length;
        assert_eq!(
            &full.data()[start..start + length],
            &cropped.data()[crop_start..crop_start + length]
        );
    }
}
