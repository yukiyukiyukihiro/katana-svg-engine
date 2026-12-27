use std::str::FromStr;
use tiny_skia_path::Transform;

/* 構文エラーと特異行列では SVG の属性値と要素の扱いが異なる。 */
pub(super) fn parse(value: &str) -> Option<Transform> {
    match svgtypes::Transform::from_str(value) {
        Ok(ts) => Some(Transform::from_row(
            ts.a as f32,
            ts.b as f32,
            ts.c as f32,
            ts.d as f32,
            ts.e as f32,
            ts.f as f32,
        )),
        Err(error) => {
            log::debug!("Invalid SVG transform: {error}");
            None
        }
    }
}
