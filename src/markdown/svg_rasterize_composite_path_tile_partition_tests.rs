use super::*;

#[test]
fn nonlinear_selection_keeps_line_paths_on_the_existing_route() -> Result<(), String> {
    let options = usvg::Options::default();
    let curve = usvg::Tree::from_str(CURVE, &options).map_err(|e| e.to_string())?;
    let line = usvg::Tree::from_str(LINE, &options).map_err(|e| e.to_string())?;
    assert!(has_curve(path(&curve)?));
    assert!(!has_curve(path(&line)?));
    Ok(())
}

#[test]
fn tile_coverage_partitions_frame_without_gaps_or_overlap() {
    for width in [1, 255, 256, 257, 508, 512, 1272] {
        let frame = Rect {
            left: 0,
            top: 0,
            right: width,
            bottom: 1,
        };
        let mut x = 0;
        let mut previous_right = 0;
        loop {
            let tile = Rect {
                left: x,
                top: 0,
                right: (x + TILE_SIZE).min(width),
                bottom: 1,
            };
            let part = coverage(tile, frame);
            assert_eq!(part.left, previous_right);
            previous_right = part.right;
            if tile.right == width {
                break;
            }
            x += TILE_STEP;
        }
        assert_eq!(previous_right, width);
        assert_eq!(TILE_SIZE - TILE_STEP, TILE_BORDER * 2);
    }
}

#[test]
fn affected_range_selects_only_intersecting_coverage_tiles() {
    for (frame, start, end, expected) in [
        (1, 0, 1, (0, 0)),
        (255, 254, 255, (0, 0)),
        (256, 255, 256, (0, 0)),
        (257, 254, 255, (0, 0)),
        (257, 255, 256, (254, 254)),
        (257, 254, 256, (0, 254)),
        (511, 508, 509, (254, 254)),
        (511, 509, 510, (508, 508)),
        (1_000_000, 500_000, 500_001, (499_872, 499_872)),
        (1_000_000, 999_900, 999_901, (999_744, 999_744)),
    ] {
        assert_eq!(tile_origins(start, end, frame), expected);
    }
}

#[test]
fn nested_crop_origins_accumulate_in_frame_pixels() -> Result<(), String> {
    let context = super::super::super::super::TileContext {
        origin: (0, 0),
        frame: (WIDTH as i32, HEIGHT),
        scratch: &RefCell::default(),
    };
    let outer = tiny_skia::IntRect::from_xywh(10, 20, 400, 100).ok_or("invalid outer crop")?;
    let inner = tiny_skia::IntRect::from_xywh(30, 5, 300, 80).ok_or("invalid inner crop")?;
    let nested = context.cropped(outer)?.cropped(inner)?;
    assert_eq!(nested.origin, (40, 25));
    assert_eq!(nested.frame, (WIDTH as i32, HEIGHT));
    Ok(())
}

#[test]
fn affected_range_contains_the_last_pixel_at_maximum_frame_extent() {
    let frame = Rect {
        left: 0,
        top: 0,
        right: i32::MAX,
        bottom: 1,
    };
    let start = frame.right - 1;
    let (first, last) = tile_origins(start, frame.right, frame.right);
    assert_eq!(first, last);
    let tile = Rect {
        left: first,
        right: first.saturating_add(TILE_SIZE).min(frame.right),
        ..frame
    };
    let area = Rect {
        left: start,
        ..frame
    };
    let copy = coverage(tile, frame).overlap_bounds(area);
    assert_eq!((copy.left, copy.right), (start, frame.right));
}

#[test]
fn tile_frame_rejects_height_outside_signed_coordinates() -> Result<(), String> {
    let max_height = i32::MAX as u32;
    assert_eq!(
        super::super::frame_bounds((1, max_height))?.bottom,
        i32::MAX
    );
    let too_tall = max_height + 1;
    let expected = i32::try_from(too_tall)
        .err()
        .ok_or("oversized frame height must fail conversion")?;
    assert_eq!(
        super::super::frame_bounds((1, too_tall)).err(),
        Some(expected.to_string())
    );
    Ok(())
}
