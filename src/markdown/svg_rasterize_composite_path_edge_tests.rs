use super::*;

#[test]
fn path_paint_rejects_a_short_surface_before_changing_pixels() -> Result<(), String> {
    const RGBA_BYTES: usize = 4;
    let svg = svg_with_path(SQUARE_PATH, r#"fill="red""#);
    let tree =
        usvg::Tree::from_str(&svg, &usvg::Options::default()).map_err(|error| error.to_string())?;
    let Some(usvg::Node::Path(node)) = tree.root().children().first() else {
        return Err("SVG path fixture missing".into());
    };
    let prepared = super::super::prepare_path(node).ok_or("SVG path fixture unsupported")?;
    let dimensions = (SIZE as i32, SIZE as i32);
    let mut pixels = vec![0; SIZE as usize * SIZE as usize * RGBA_BYTES];
    let short_len = pixels.len() - 1;
    let paint = |bytes: &mut [u8]| {
        super::super::paint_path_pixels(
            dimensions,
            bytes,
            &prepared,
            Transform::identity(),
            node.paint_order(),
        )
    };
    assert_eq!(
        paint(&mut pixels[..short_len]).err().as_deref(),
        Some("Skia SVG path surface creation failed")
    );
    assert!(pixels.iter().all(|&byte| byte == 0));
    paint(&mut pixels)?;
    assert!(pixels.iter().any(|&byte| byte != 0));
    Ok(())
}

#[test]
fn custom_path_rejects_nonfinite_transform_without_touching_pixels() -> Result<(), String> {
    let svg = svg_with_path(SQUARE_PATH, "id=\"sample\" fill=\"red\"");
    let (tree, mut pixmap) = parse(&svg)?;
    let Some(usvg::Node::Path(path)) = tree.node_by_id("sample") else {
        return Err("path fixture missing".into());
    };
    let before = pixmap.data().to_vec();
    let transform = Transform::from_translate(f32::NAN, 0.0);
    assert!(!super::super::render_if_supported(
        path,
        transform,
        &mut pixmap.as_mut(),
    )?);
    assert_eq!(pixmap.data(), before);
    Ok(())
}

#[test]
fn invisible_custom_path_is_handled_without_touching_pixels() -> Result<(), String> {
    let svg = svg_with_path(
        SQUARE_PATH,
        "id=\"hidden\" fill=\"red\" visibility=\"hidden\"",
    );
    let (tree, mut pixmap) = parse(&svg)?;
    let Some(usvg::Node::Path(path)) = tree.node_by_id("hidden") else {
        return Err("hidden path fixture missing".into());
    };
    assert!(!path.is_visible());
    let before = pixmap.data().to_vec();
    assert!(super::super::render_if_supported(
        path,
        Transform::identity(),
        &mut pixmap.as_mut(),
    )?);
    assert_eq!(pixmap.data(), before);
    Ok(())
}
