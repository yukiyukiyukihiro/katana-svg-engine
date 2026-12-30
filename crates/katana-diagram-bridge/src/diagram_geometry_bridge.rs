use crate::host::{DiagramHost, TransformedBox};
#[cfg(test)]
const BOUNDS_COMPONENT_COUNT: usize = 4;
use super::diagram_bridge_registration::register_callback;
use super::{
    DiagramTryCatchScope, return_completed_bridge_object, set_bridge_number_property,
    throw_bridge_error,
};

#[cfg(target_os = "macos")]
#[path = "diagram_geometry_path_bounds.rs"]
mod path_bounds;
#[path = "diagram_geometry_path_length.rs"]
mod path_length;
const TRANSFORM_ARG: i32 = 0;
const X_ARG: i32 = 1;
const Y_ARG: i32 = 2;
const WIDTH_ARG: i32 = 3;
const HEIGHT_ARG: i32 = 4;
pub(super) fn install(scope: &mut DiagramTryCatchScope<'_, '_, '_, '_>) -> Result<(), String> {
    let context = scope.get_current_context();
    let global = context.global(scope);
    let _ = register_callback(
        scope,
        global,
        "__katanaTransformSvgBox",
        transform_box_callback,
        "SVG transform",
    )?;
    let _ = register_callback(
        scope,
        global,
        "__katanaSvgPathLength",
        path_length::svg_path_length_callback,
        "SVG path length",
    )?;
    #[cfg(target_os = "macos")]
    path_bounds::install(scope, global)?;
    super::diagram_color_bridge::install(scope)?;
    Ok(())
}

fn transform_box_callback(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut return_value: v8::ReturnValue<v8::Value>,
) {
    let result = transform_box_request(scope, &args);
    match result {
        Ok(bounds) => return_bounds(
            scope,
            &mut return_value,
            bounds,
            "SVG transformed bounds could not be returned",
        ),
        Err(message) => throw_bridge_error(scope, &message),
    }
}

fn return_bounds(
    scope: &mut v8::PinScope,
    result: &mut v8::ReturnValue<v8::Value>,
    bounds: TransformedBox,
    error_message: &'static str,
) {
    let object = v8::Object::new(scope);
    let written = set_box_properties(scope, object, bounds).map_err(|_| error_message);
    return_completed_bridge_object(scope, result, object, written);
}

fn transform_box_request(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
) -> Result<TransformedBox, String> {
    let transform = args.get(TRANSFORM_ARG).to_rust_string_lossy(scope);
    let values = [X_ARG, Y_ARG, WIDTH_ARG, HEIGHT_ARG]
        .map(|index| args.get(index).number_value(scope).unwrap_or(f64::NAN));
    DiagramHost::transformed_box(&transform, values)
}

fn set_box_properties(
    scope: &mut v8::PinScope,
    object: v8::Local<v8::Object>,
    bounds: TransformedBox,
) -> Result<(), String> {
    set_number_property(scope, object, "x", bounds.x)?;
    set_number_property(scope, object, "y", bounds.y)?;
    set_number_property(scope, object, "width", bounds.width)?;
    set_number_property(scope, object, "height", bounds.height)
}

fn set_number_property(
    scope: &mut v8::PinScope,
    object: v8::Local<v8::Object>,
    property: &'static str,
    value: f64,
) -> Result<(), String> {
    set_bridge_number_property(
        scope,
        object,
        property,
        value,
        "SVG transformed bounds property allocation failed",
        "SVG transformed bounds property write failed",
    )
    .map_err(str::to_owned)
}

#[cfg(test)]
#[path = "diagram_geometry_bridge_tests.rs"]
mod tests;

use crate::private_v8 as v8;
