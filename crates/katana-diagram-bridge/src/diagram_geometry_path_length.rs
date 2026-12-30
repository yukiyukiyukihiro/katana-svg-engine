pub(super) fn svg_path_length_callback(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut return_value: v8::ReturnValue<v8::Value>,
) {
    let path_data = args.get(0).to_rust_string_lossy(scope);
    let length = crate::host::DiagramHost::path_length(&path_data);
    return_value.set(v8::Number::new(scope, length).into());
}

use crate::private_v8 as v8;
