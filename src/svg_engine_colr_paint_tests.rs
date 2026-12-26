use super::super::XmlWriterExt;
use super::{
    Brush, ColorPainter, ColorStop, CompositeMode, Extend, GlyphPainter, NESTED_TRANSFORM,
    PARENT_TRANSFORM, Point, SWEEP_END_ANGLE_DEGREES, Transform, box_bounds, finish, font, painter,
    solid_brush, writer,
};

#[test]
fn transform_stack_restores_each_parent_matrix() -> Result<(), String> {
    let font = font()?;
    let mut svg = writer();
    let mut path = String::new();
    let mut painter = painter(&font, &mut svg, &mut path);
    painter.push_transform(PARENT_TRANSFORM);
    painter.push_transform(NESTED_TRANSFORM);
    painter.pop_transform();
    assert_eq!(painter.transform, PARENT_TRANSFORM);
    for _ in 0..2 {
        painter.pop_transform();
        assert_eq!(painter.transform, Transform::default());
        assert!(painter.transforms_stack.is_empty());
    }
    Ok(())
}

#[test]
fn palette_entry_outside_real_font_palette_uses_foreground() -> Result<(), String> {
    use skrifa::MetadataProvider;
    let font = font()?;
    let palettes = font.color_palettes();
    let index = u16::MAX - 1;
    assert!(palettes.get(0).is_some_and(|palette| {
        let colors = palette.colors();
        !colors.is_empty() && colors.get(usize::from(index)).is_none()
    }));
    let mut svg = writer();
    let mut path = String::new();
    let mut painter = painter(&font, &mut svg, &mut path);
    painter.push_clip_box(box_bounds(0.0, 0.0, 10.0, 10.0));
    painter.fill(Brush::Solid {
        palette_index: index,
        alpha: 1.0,
    });
    painter.pop_clip();
    assert!(finish(svg).contains("fill=\"rgb(17, 34, 51)\""));
    Ok(())
}

fn paint_unsupported_sweep(painter: &mut GlyphPainter<'_>) {
    let stops = [ColorStop {
        offset: 0.0,
        palette_index: u16::MAX,
        alpha: 1.0,
    }];
    painter.fill(Brush::SweepGradient {
        c0: Point { x: 0.0, y: 0.0 },
        start_angle: 0.0,
        end_angle: SWEEP_END_ANGLE_DEGREES,
        color_stops: &stops,
        extend: Extend::Pad,
    });
}

#[test]
fn unsupported_brush_is_noop_and_unsupported_composite_uses_normal() -> Result<(), String> {
    let font = font()?;
    let mut svg = writer();
    let mut path = String::new();
    {
        let mut painter = painter(&font, &mut svg, &mut path);
        painter.push_clip_box(box_bounds(0.0, 0.0, 10.0, 10.0));
        paint_unsupported_sweep(&mut painter);
        painter.pop_clip();
        painter.push_layer(CompositeMode::Clear);
        painter.pop_layer();
    }
    let output = finish(svg);
    if output.contains("fill=\"rgb(17, 34, 51)\"")
        || !output.contains("mix-blend-mode: normal; isolation: isolate")
    {
        return Err(format!(
            "unsupported brush/composite contract changed: {output}"
        ));
    }
    Ok(())
}

#[test]
fn unclipped_fill_preserves_path_and_emits_no_geometry() -> Result<(), String> {
    let font = font()?;
    let mut svg = writer();
    let mut path = "unchanged".to_owned();
    {
        let mut painter = painter(&font, &mut svg, &mut path);
        painter.fill(solid_brush());
    }
    assert_eq!(path, "unchanged");
    assert!(!finish(svg).contains("<path"));
    Ok(())
}

#[test]
fn unknown_spread_method_leaves_the_attribute_unset() {
    let mut svg = writer();
    svg.start_element("linearGradient");
    svg.write_spread_method_attribute(Extend::Unknown);
    svg.write_attribute("id", &"gradient");
    svg.end_element();
    let output = finish(svg);
    assert!(output.contains("id=\"gradient\""));
    assert!(!output.contains("spreadMethod"));
}
