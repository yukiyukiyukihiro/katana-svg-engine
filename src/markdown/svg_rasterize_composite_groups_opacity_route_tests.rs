use super::*;

#[test]
fn html_glyphs_and_overlapping_children_keep_group_opacity_once() -> Result<(), String> {
    let opaque = render_text(OPAQUE_OPACITY, None, None)?;
    let faded = render_text(FADED_OPACITY, None, None)?;
    assert!(opaque.calls > 0 && opaque.handled);
    assert!(faded.calls > 0 && faded.handled);
    assert_scaled_once_over_white(&opaque.pixmap, &faded.pixmap, FADED_OPACITY)
}

#[test]
fn nested_opacity_groups_apply_each_level_once() -> Result<(), String> {
    let opaque = render_text(OPAQUE_OPACITY, None, None)?;
    let nested = render_text(FADED_OPACITY, Some(FADED_OPACITY), None)?;
    assert!(nested.calls > 0 && nested.handled);
    assert_scaled_once_over_white(
        &opaque.pixmap,
        &nested.pixmap,
        FADED_OPACITY * FADED_OPACITY,
    )
}

#[test]
fn zero_opacity_text_group_leaves_the_destination_unchanged() -> Result<(), String> {
    let rendered = render_text(0.0, None, None)?;
    assert!(rendered.calls > 0 && rendered.handled);
    assert!(
        rendered
            .pixmap
            .data()
            .as_chunks::<RGBA_CHANNELS>()
            .0
            .iter()
            .all(|pixel| *pixel == [255, 255, 255, 255])
    );
    Ok(())
}

#[test]
fn opacity_group_transform_is_applied_once() -> Result<(), String> {
    let original = render_text(FADED_OPACITY, None, None)?;
    let transform = format!("translate({TRANSLATE_X} {TRANSLATE_Y})");
    let translated = render_text(FADED_OPACITY, None, Some(&transform))?;
    assert!(translated.calls > 0 && translated.handled);
    assert_translated_over_white(&original.pixmap, &translated.pixmap)
}

#[test]
fn no_text_rasterizer_keeps_the_existing_resvg_group_route() -> Result<(), String> {
    let svg = opacity_svg(FADED_OPACITY, None, None, false, true);
    let options = font::html_rasterizer_options(&svg);
    let tree = usvg::Tree::from_str(&svg, &options).map_err(|error| error.to_string())?;
    let mut actual = Pixmap::new(WIDTH, HEIGHT).ok_or("pixmap allocation failed")?;
    let mut expected = Pixmap::new(WIDTH, HEIGHT).ok_or("pixmap allocation failed")?;
    actual.fill(Color::WHITE);
    expected.fill(Color::WHITE);
    SvgCompositeRenderer::render_with_text(
        &tree,
        Transform::identity(),
        &mut actual.as_mut(),
        &AuthoredClipInfo::default(),
        None,
    )?;
    resvg::render(&tree, Transform::identity(), &mut expected.as_mut());
    assert_eq!(actual.data(), expected.data());
    Ok(())
}

#[test]
fn unsupported_opacity_filter_keeps_the_existing_resvg_route() -> Result<(), String> {
    let svg = opacity_svg(FADED_OPACITY, None, None, true, true);
    let actual = render_source(&svg)?;
    let expected = render_existing_svg(&svg)?;
    assert_eq!(actual.calls, 0);
    assert!(!actual.handled);
    assert_eq!(actual.pixmap.data(), expected.data());
    Ok(())
}

#[test]
fn textless_opacity_group_keeps_the_existing_resvg_route() -> Result<(), String> {
    let svg = opacity_svg(FADED_OPACITY, None, None, false, false);
    let actual = render_source(&svg)?;
    let expected = render_existing_svg(&svg)?;
    assert_eq!(actual.calls, 0);
    assert_eq!(actual.pixmap.data(), expected.data());
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn macos_component_transfer_group_uses_the_existing_text_route() -> Result<(), String> {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="40" height="40" color-interpolation-filters="sRGB"><feComponentTransfer><feFuncR type="linear" slope="1" intercept="0"/><feFuncG type="linear" slope="1" intercept="0"/><feFuncB type="linear" slope="1" intercept="0"/><feFuncA type="identity"/></feComponentTransfer></filter></defs><g filter="url(#f)"><text x="2" y="20" font-family="Arial" font-size="12">text</text></g></svg>"##;
    let rendered = super::render_source(svg)?;
    assert!(rendered.calls > 0 && rendered.handled);
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn macos_shadow_group_uses_the_existing_text_route() -> Result<(), String> {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200"><defs><filter id="s" x="0" y="0" width="100" height="100" color-interpolation-filters="sRGB"><feDropShadow dx="4" dy="0" stdDeviation="0" flood-color="red" flood-opacity="1" x="0" y="0" width="100" height="100"/></filter></defs><g filter="url(#s)"><rect x="20" y="20" width="10" height="10" fill="blue"/><text x="20" y="40" font-family="Arial" font-size="18">text</text></g></svg>"##;
    let rendered = super::render_source(svg)?;
    assert!(rendered.calls > 0 && rendered.handled);
    Ok(())
}
