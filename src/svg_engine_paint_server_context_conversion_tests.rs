use super::{
    Arc, CONTEXT_DELTA_X, CONTEXT_DELTA_Y, CONTEXT_X, CONTEXT_Y, GRADIENT_ID, ORIGIN_COORDINATE,
    PATH_X, PATH_Y, Paint, Point, RadialGradient, Transform, UNIT_COORDINATE, Units,
    assert_authored_radial_values, assert_source_gradient, assert_transform_points,
    authored_gradient, cache, process_context_paint, radial_gradient,
};

fn singular_skew_transform() -> Transform {
    Transform::from_row(
        UNIT_COORDINATE,
        UNIT_COORDINATE,
        UNIT_COORDINATE,
        UNIT_COORDINATE,
        ORIGIN_COORDINATE,
        ORIGIN_COORDINATE,
    )
}

fn assert_context_conversion(original: &Arc<RadialGradient>, paint: &Paint) -> Result<(), String> {
    let converted = radial_gradient(paint)?;
    if Arc::ptr_eq(original, converted) || converted.id() == GRADIENT_ID {
        return Err("context paint did not preserve the original Arc".to_owned());
    }
    assert_source_gradient(original, Units::UserSpaceOnUse)?;
    assert_authored_radial_values(converted)?;
    if converted.base.units != Units::UserSpaceOnUse {
        return Err("context paint changed radial gradient units".to_owned());
    }
    assert_transform_points(
        converted.transform(),
        [
            Point::from_xy(CONTEXT_DELTA_X, CONTEXT_DELTA_Y),
            Point::from_xy(CONTEXT_DELTA_X + UNIT_COORDINATE, CONTEXT_DELTA_Y),
            Point::from_xy(CONTEXT_DELTA_X, CONTEXT_DELTA_Y + UNIT_COORDINATE),
        ],
    )
}

#[test]
fn radial_context_paint_uses_inverse_translation_and_preserves_gradient_data() -> Result<(), String>
{
    let source = authored_gradient(Units::UserSpaceOnUse)?;
    let original = Arc::clone(&source);
    let mut paint = Paint::RadialGradient(source);
    let mut cache = cache();
    let context = Transform::from_translate(CONTEXT_X, CONTEXT_Y);
    let path = Transform::from_translate(PATH_X, PATH_Y);

    if process_context_paint(&mut paint, context, path, &mut cache).is_none() {
        return Err("invertible context transforms were rejected".to_owned());
    }
    assert_context_conversion(&original, &paint)
}

#[test]
fn singular_skew_context_returns_none_without_mutating_the_paint() -> Result<(), String> {
    let source = authored_gradient(Units::UserSpaceOnUse)?;
    let original = Arc::clone(&source);
    let mut paint = Paint::RadialGradient(source);
    let before = paint.clone();
    let mut cache = cache();
    let singular_context = singular_skew_transform();

    let result = process_context_paint(
        &mut paint,
        singular_context,
        Transform::identity(),
        &mut cache,
    );
    if result.is_some() {
        return Err("singular skew context transform was accepted".to_owned());
    }
    if paint != before {
        return Err("singular skew context mutated paint equality".to_owned());
    }
    if !Arc::ptr_eq(&original, radial_gradient(&paint)?) {
        return Err("singular skew context replaced the source Arc".to_owned());
    }
    assert_source_gradient(&original, Units::UserSpaceOnUse)?;
    Ok(())
}
