use kurbo::{BezPath, Shape};
use std::str::FromStr;
use svgtypes::Transform;

const PATH_LENGTH_ACCURACY: f64 = 1e-6;

const BOUNDS_COMPONENT_COUNT: usize = 4;
const BOUNDS_WIDTH_INDEX: usize = 2;
const BOUNDS_HEIGHT_INDEX: usize = 3;
impl super::DiagramHost {
    pub fn transformed_box(
        transform: &str,
        bounds: [f64; BOUNDS_COMPONENT_COUNT],
    ) -> Result<TransformedBox, String> {
        /* WHY: SVGの無効なtransform属性はブラウザと同じ恒等変換にし、bbox入力の検査は維持する。 */
        match Transform::from_str(transform) {
            Ok(transform) => TransformedBox::new(transform, bounds),
            Err(_) => TransformedBox::new(Transform::default(), bounds),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformedBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl TransformedBox {
    fn new(transform: Transform, values: [f64; BOUNDS_COMPONENT_COUNT]) -> Result<Self, String> {
        if !values.into_iter().all(f64::is_finite)
            || values[BOUNDS_WIDTH_INDEX] < 0.0
            || values[BOUNDS_HEIGHT_INDEX] < 0.0
        {
            return Err("Invalid SVG child bounds".to_string());
        }
        let (x, y, width, height) = transformed_bounds(transform, values);
        [x, y, width, height]
            .into_iter()
            .all(f64::is_finite)
            .then_some(Self {
                x,
                y,
                width,
                height,
            })
            .ok_or_else(|| "Non-finite SVG transformed bounds".to_string())
    }
}

fn transformed_bounds(
    transform: Transform,
    bounds: [f64; BOUNDS_COMPONENT_COUNT],
) -> (f64, f64, f64, f64) {
    let [x, y, width, height] = bounds;
    let points = [
        transform_point(transform, x, y),
        transform_point(transform, x + width, y),
        transform_point(transform, x, y + height),
        transform_point(transform, x + width, y + height),
    ];
    let min_x = points
        .iter()
        .map(|point| point.0)
        .fold(f64::INFINITY, f64::min);
    let min_y = points
        .iter()
        .map(|point| point.1)
        .fold(f64::INFINITY, f64::min);
    let max_x = points
        .iter()
        .map(|point| point.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_y = points
        .iter()
        .map(|point| point.1)
        .fold(f64::NEG_INFINITY, f64::max);
    (min_x, min_y, max_x - min_x, max_y - min_y)
}

fn transform_point(transform: Transform, x: f64, y: f64) -> (f64, f64) {
    (
        transform.a * x + transform.c * y + transform.e,
        transform.b * x + transform.d * y + transform.f,
    )
}

impl super::DiagramHost {
    pub fn path_length(path_data: &str) -> f64 {
        BezPath::from_svg(path_data)
            .ok()
            .map(|path| path.perimeter(PATH_LENGTH_ACCURACY))
            .filter(|length| length.is_finite() && *length >= 0.0)
            .and_then(|length| {
                let rounded = f64::from(length as f32);
                rounded.is_finite().then_some(rounded)
            })
            .unwrap_or(0.0)
    }
    #[cfg(target_os = "macos")]
    pub fn path_bounds(source: &str) -> Result<Option<TransformedBox>, &'static str> {
        if source.is_empty() || source.contains('\0') {
            return Ok(None);
        }
        let Some(path) = skia_safe::Path::from_svg(source) else {
            return Ok(None);
        };
        let bounds = path.compute_tight_bounds();
        if !bounds.is_finite() || !bounds.width().is_finite() || !bounds.height().is_finite() {
            return Err("SVG path bounds are non-finite");
        }
        Ok(Some(TransformedBox {
            x: f64::from(bounds.left),
            y: f64::from(bounds.top),
            width: f64::from(bounds.width()),
            height: f64::from(bounds.height()),
        }))
    }
}
