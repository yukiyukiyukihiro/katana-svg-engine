use super::{register_callback, return_bounds, throw_bridge_error};
use crate::host::DiagramHost;

pub(super) fn install(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
) -> Result<(), String> {
    register_callback(
        scope,
        global,
        "__katanaSvgPathBounds",
        path_bounds_callback,
        "SVG path bounds",
    )
    .map(|_| ())
}

fn path_bounds_callback(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut result: v8::ReturnValue<v8::Value>,
) {
    let source = args.get(0).to_rust_string_lossy(scope);
    match DiagramHost::path_bounds(&source) {
        Ok(Some(bounds)) => return_bounds(
            scope,
            &mut result,
            bounds,
            "SVG path bounds could not be returned",
        ),
        Ok(None) => result.set(v8::Primitive::null(scope).into()),
        Err(message) => throw_bridge_error(scope, message),
    }
}

use crate::private_v8 as v8;
