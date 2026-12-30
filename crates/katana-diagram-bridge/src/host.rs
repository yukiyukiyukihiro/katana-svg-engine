//! 描画エンジンから独立した、DOM の計測と色判定の実装。
mod color;
mod font;
mod geometry;
pub use font::{FontMeasureRequest, MAX_FRAGMENT_COUNT};
pub use geometry::TransformedBox;

pub struct DiagramHost;

#[cfg(test)]
mod tests;
