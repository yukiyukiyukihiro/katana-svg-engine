use super::DiagramTryCatchScope;
use super::diagram_bridge_registration::install_callback;
use crate::host::DiagramHost;
use crate::private_v8 as v8;

const COLOR_ARG: i32 = 0;

pub(super) fn install(scope: &mut DiagramTryCatchScope<'_, '_, '_, '_>) -> Result<(), String> {
    let context = scope.get_current_context();
    let global = context.global(scope);
    install_callback(
        scope,
        global,
        "__katanaIsValidCssColor",
        is_valid_color_callback,
        "CSS color validation",
    )
}

fn is_valid_color_callback(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut return_value: v8::ReturnValue<v8::Value>,
) {
    let value = args.get(COLOR_ARG).to_rust_string_lossy(scope);
    return_value.set(v8::Boolean::new(scope, DiagramHost::is_valid_canvas_color(&value)).into());
}
