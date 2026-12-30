use cssparser::Parser;
use cssparser_color::Color;

impl super::DiagramHost {
    pub fn is_valid_canvas_color(value: &str) -> bool {
        let value = value.trim();
        if value.is_empty() {
            return false;
        }
        if is_canvas_system_color(value) || value.eq_ignore_ascii_case("currentColor") {
            return true;
        }
        let mut parser = Parser::new(value);
        Color::parse(&mut parser).is_ok() && parser.expect_exhausted().is_ok()
    }
}
fn is_canvas_system_color(value: &str) -> bool {
    [
        "AccentColor",
        "AccentColorText",
        "ActiveText",
        "ButtonBorder",
        "ButtonFace",
        "ButtonText",
        "Canvas",
        "CanvasText",
        "Field",
        "FieldText",
        "GrayText",
        "Highlight",
        "HighlightText",
        "LinkText",
        "Mark",
        "MarkText",
        "SelectedItem",
        "SelectedItemText",
        "VisitedText",
    ]
    .iter()
    .any(|name| name.eq_ignore_ascii_case(value))
}

#[cfg(test)]
mod tests {
    use crate::host::DiagramHost;

    #[test]
    fn canvas_color_validation_rejects_non_colors_without_rewriting_them() {
        for value in [
            "",
            " \t",
            "7px",
            "panelcolor",
            "light-dark(red, blue)",
            "inherit",
        ] {
            assert!(!DiagramHost::is_valid_canvas_color(value), "{value}");
        }
        for value in [
            "gray",
            "AccentColor",
            "CanvasText",
            "transparent",
            "currentColor",
        ] {
            assert!(DiagramHost::is_valid_canvas_color(value), "{value}");
        }
    }
}
