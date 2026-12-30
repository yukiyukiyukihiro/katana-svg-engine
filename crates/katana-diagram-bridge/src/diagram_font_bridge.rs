use super::diagram_bridge_registration::install_callback;

const FONT_MEASURE_TEXT_ARG: i32 = 0;
const FONT_MEASURE_FAMILY_ARG: i32 = 1;
const FONT_MEASURE_SIZE_ARG: i32 = 2;
const FONT_MEASURE_WEIGHT_ARG: i32 = 3;
const FONT_MEASURE_ITALIC_ARG: i32 = 4;
const DEFAULT_FONT_SIZE: f64 = 16.0;
const DEFAULT_FONT_WEIGHT: f64 = 400.0;
use crate::host::FontMeasureRequest;
type DiagramTryCatchScope<'pin, 'scope, 'object, 'isolate> =
    v8::PinnedRef<'pin, v8::TryCatch<'scope, 'object, v8::HandleScope<'isolate>>>;

#[path = "diagram_canvas_font_bridge.rs"]
mod canvas;

pub(super) fn install(scope: &mut DiagramTryCatchScope<'_, '_, '_, '_>) -> Result<(), String> {
    let context = scope.get_current_context();
    let global = context.global(scope);
    install_callback(
        scope,
        global,
        "__katanaMeasureText",
        font_measure_callback,
        "font measure",
    )?;
    install_callback(
        scope,
        global,
        "__katanaMeasureCanvasText",
        canvas::measure_callback,
        "canvas font measure",
    )?;
    super::diagram_svg_font_bridge::install(scope)
}

fn font_measure_callback(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut return_value: v8::ReturnValue<v8::Value>,
) {
    let Some(request) = font_measure_request(scope, &args) else {
        return_value.set(v8::Primitive::undefined(scope).into());
        return;
    };
    match request.css_width() {
        Some(width) => return_value.set(v8::Number::new(scope, width).into()),
        _ => return_value.set(v8::Primitive::undefined(scope).into()),
    }
}

fn font_measure_request(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
) -> Option<FontMeasureRequest> {
    font_measure_request_with_size_policy(scope, args, false)
}

pub(super) fn font_measure_request_with_size_policy(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
    allow_zero: bool,
) -> Option<FontMeasureRequest> {
    font_measure_request_with_text(scope, args, allow_zero, |scope| {
        args.get(FONT_MEASURE_TEXT_ARG).to_rust_string_lossy(scope)
    })
}

pub(super) fn font_measure_request_with_known_text(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
    allow_zero: bool,
    text: String,
) -> Option<FontMeasureRequest> {
    font_measure_request_with_text(scope, args, allow_zero, |_| text)
}

fn font_measure_request_with_text(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
    allow_zero: bool,
    text: impl FnOnce(&mut v8::PinScope) -> String,
) -> Option<FontMeasureRequest> {
    let size = FontMeasureRequest::font_size(
        font_measure_number(scope, args, FONT_MEASURE_SIZE_ARG, DEFAULT_FONT_SIZE)?,
        allow_zero,
    )?;
    let weight = FontMeasureRequest::font_weight(font_measure_number(
        scope,
        args,
        FONT_MEASURE_WEIGHT_ARG,
        DEFAULT_FONT_WEIGHT,
    )?)?;
    Some(FontMeasureRequest {
        text: text(scope),
        family: args
            .get(FONT_MEASURE_FAMILY_ARG)
            .to_rust_string_lossy(scope),
        size,
        weight,
        italic: args.get(FONT_MEASURE_ITALIC_ARG).boolean_value(scope),
    })
}

pub(super) fn font_measure_number(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
    index: i32,
    default: f64,
) -> Option<f64> {
    let value = if args.length() > index {
        args.get(index).number_value(scope)?
    } else {
        default
    };
    value.is_finite().then_some(value)
}

#[cfg(test)]
#[path = "diagram_font_bridge_boundary_tests.rs"]
mod boundary_tests;

#[cfg(test)]
#[path = "diagram_font_bridge_numeric_boundary_tests.rs"]
mod numeric_boundary_tests;
#[cfg(test)]
#[path = "diagram_font_bridge_x_height_tests.rs"]
mod x_height_tests;

use crate::private_v8 as v8;
