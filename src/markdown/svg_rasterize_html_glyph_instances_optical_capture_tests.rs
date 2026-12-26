use super::*;

#[test]
fn optical_modes_and_sizes_reuse_only_the_same_applied_instance() -> Result<(), String> {
    let tree = variable_tree(
        r#"<text id="auto" x="10" y="25">Tea</text><text id="none" x="10" y="50" font-optical-sizing="none">Tea</text><text id="explicit" x="80" y="50" font-variation-settings="'opsz' 28">Tea</text><text id="resized" x="10" y="80" font-size="24" font-optical-sizing="none">Tea</text>"#,
    )?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let auto = prepared(&rasterizer, text(&tree, "auto")?)?;
    let none = prepared(&rasterizer, text(&tree, "none")?)?;
    let explicit = prepared(&rasterizer, text(&tree, "explicit")?)?;
    let resized = prepared(&rasterizer, text(&tree, "resized")?)?;
    assert_optical_modes(&tree, &auto, &none, &explicit)?;
    assert!(Rc::ptr_eq(instance(&none)?, instance(&resized)?));
    assert_ne!(
        instance(&auto)?.face.typeface.as_skia().unique_id(),
        instance(&explicit)?.face.typeface.as_skia().unique_id()
    );
    Ok(())
}

fn assert_optical_modes(
    tree: &Tree,
    auto: &PreparedSpan,
    none: &PreparedSpan,
    explicit: &PreparedSpan,
) -> Result<(), String> {
    let (minimum, maximum, default) = optical_axis_limits(tree, auto.font)?;
    assert_eq!(
        axis(instance(auto)?, OPTICAL_AXIS)?,
        FONT_SIZE.clamp(minimum, maximum)
    );
    assert_eq!(axis(instance(none)?, OPTICAL_AXIS)?, default);
    assert_eq!(
        axis(instance(explicit)?, OPTICAL_AXIS)?,
        28.0_f32.clamp(minimum, maximum)
    );
    Ok(())
}

fn optical_axis_limits(tree: &Tree, font_id: ID) -> Result<(f32, f32, f32), String> {
    tree.fontdb()
        .with_face_data(font_id, |data, index| {
            let font = FontRef::from_index(data, index).map_err(|error| error.to_string())?;
            let axis = font.axes().get_by_tag(OPTICAL_AXIS).ok_or("opsz missing")?;
            Ok::<_, String>((axis.min_value(), axis.max_value(), axis.default_value()))
        })
        .ok_or("font bytes missing")?
}

#[test]
fn variable_paint_capture_uses_cached_readback_and_renders_weight_difference() -> Result<(), String>
{
    let tree = variable_tree(
        r#"<text id="regular" x="10" y="30" font-weight="400">Tea Shop</text><text id="bold" x="10" y="30" font-weight="700">Tea Shop</text>"#,
    )?;
    let rasterizer = HtmlGlyphRasterizer::new(tree.fontdb());
    let scope = super::super::super::paint::PaintCaptureScope::enter();
    let mut images = Vec::new();
    for id in ["regular", "bold"] {
        images.push(render_text_pixels(&rasterizer, text(&tree, id)?)?);
    }
    assert_ne!(images[0], images[1]);
    let snapshot = scope.snapshot();
    assert_eq!(snapshot.events.len(), 2);
    assert_eq!(snapshot.dropped, 0);
    assert_captured_weights(&snapshot.events)
}

fn render_text_pixels(
    rasterizer: &HtmlGlyphRasterizer<'_>,
    text: &usvg::Text,
) -> Result<Vec<u8>, String> {
    let mut pixels = Pixmap::new(WIDTH, HEIGHT).ok_or("pixmap allocation failed")?;
    assert!(rasterizer.render(text, Transform::identity(), &mut pixels.as_mut())?);
    assert!(pixels.data().iter().any(|byte| *byte != 0));
    Ok(pixels.data().to_vec())
}

fn assert_captured_weights(events: &[serde_json::Value]) -> Result<(), String> {
    for (event, weight) in events.iter().zip([REGULAR_WEIGHT, BOLD_WEIGHT]) {
        let axes = event["appliedVariationCoordinates"]
            .as_array()
            .ok_or("captured axes missing")?;
        let wght = axes
            .iter()
            .find(|axis| axis["tag"] == "wght")
            .ok_or("captured wght missing")?;
        assert_eq!(wght["value"].as_f64(), Some(f64::from(weight)));
    }
    Ok(())
}
