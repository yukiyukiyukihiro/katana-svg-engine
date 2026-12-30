use super::*;

#[test]
fn validates_metrics_before_narrowing() {
    for size in [f64::NAN, f64::INFINITY, -1.0, -1e-99, 1e-99, f64::MAX] {
        assert_eq!(FontMeasureRequest::font_size(size, true), None);
    }
    assert_eq!(FontMeasureRequest::font_size(0.0, true), Some(0.0));
    assert_eq!(FontMeasureRequest::font_size(0.0, false), None);
    assert_eq!(FontMeasureRequest::font_size(12.0, false), Some(12.0));
    assert_eq!(FontMeasureRequest::font_weight(0.0), None);
    assert_eq!(FontMeasureRequest::font_weight(1001.0), None);
    assert_eq!(FontMeasureRequest::font_weight(500.5), Some(500));
}

#[test]
fn computes_geometry_without_a_javascript_context() {
    assert_eq!(DiagramHost::path_length("M0 0 L3 4"), 5.0);
    assert_eq!(DiagramHost::path_length("broken"), 0.0);
    let rect = DiagramHost::transformed_box("translate(2,3) scale(2)", [0.0, 1.0, 2.0, 3.0]);
    assert_eq!(
        rect,
        Ok(TransformedBox {
            x: 2.0,
            y: 5.0,
            width: 4.0,
            height: 6.0
        })
    );
    assert!(DiagramHost::transformed_box("", [0.0, 0.0, -1.0, 0.0]).is_err());
}

#[test]
fn host_distinguishes_absent_and_invalid_segments() {
    let font = FontMeasureRequest {
        text: "AB".into(),
        family: "sans-serif".into(),
        size: 16.0,
        weight: 400,
        italic: false,
    };
    assert_eq!(font.canvas_width(Some(&[])), None);
    assert_eq!(font.canvas_width(Some(&["".into(), "AB".into()])), None);
    assert_eq!(font.canvas_width(Some(&["ABX".into()])), None);
    assert!(font.canvas_width(None).is_some_and(|w| w > 0.0));
    assert!(
        font.canvas_width(Some(&["A".into(), "B".into()]))
            .is_some_and(|w| w > 0.0)
    );
    assert!(font.css_width().is_some_and(|w| (w * 64.0).fract() == 0.0));
    assert!(font.svg_metrics().is_ok_and(|m| {
        FontMeasureRequest::metric_properties(m).any(|(k, v)| k == "advance" && v > 0.0)
    }));
    assert!(
        font.fragment_layout(&vec![String::new(); MAX_FRAGMENT_COUNT as usize + 1])
            .is_ok_and(|v| v.is_none())
    );
}
