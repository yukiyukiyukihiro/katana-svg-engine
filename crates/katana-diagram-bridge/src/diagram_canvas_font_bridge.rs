const CANVAS_MEASURE_SEGMENTS_ARG: i32 = 5;

use super::font_measure_request;

pub(super) fn measure_callback(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut return_value: v8::ReturnValue<v8::Value>,
) {
    let Some(request) = font_measure_request(scope, &args) else {
        return_value.set(v8::Primitive::undefined(scope).into());
        return;
    };
    let width = if args.length() > CANVAS_MEASURE_SEGMENTS_ARG {
        measure_segments(scope, &args, &request.text).and_then(|s| request.canvas_width(Some(&s)))
    } else {
        request.canvas_width(None)
    };
    match width {
        Some(width) => return_value.set(v8::Number::new(scope, width).into()),
        None => return_value.set(v8::Primitive::undefined(scope).into()),
    }
}

fn measure_segments(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
    text: &str,
) -> Option<Vec<String>> {
    let array = v8::Local::<v8::Array>::try_from(args.get(CANVAS_MEASURE_SEGMENTS_ARG)).ok()?;
    let length = usize::try_from(array.length()).ok()?;
    if length > text.chars().count() {
        return None;
    }
    let mut segments = Vec::with_capacity(length);
    for index in 0..array.length() {
        let value = v8::Local::<v8::String>::try_from(array.get_index(scope, index)?).ok()?;
        let segment = value.to_rust_string_lossy(scope);
        segments.push(segment);
    }
    Some(segments)
}

use crate::private_v8 as v8;
