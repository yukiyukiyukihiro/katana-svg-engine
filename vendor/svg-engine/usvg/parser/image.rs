/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

#[cfg(test)]
use crate::svg_engine::usvg::{Group, NonZeroRect, Options, Transform, Tree};
#[cfg(test)]
use slice::set_slice_bounds;

mod convert;
mod resolver;
mod slice;

pub(super) use convert::{convert, convert_inner};
pub(super) use resolver::get_href_data;
pub use resolver::{ImageHrefDataResolverFn, ImageHrefResolver, ImageHrefStringResolverFn};

#[cfg(test)]
crate::svg_engine::owned_svg_model_tests!(
    "../../../../src/svg_engine_parser_image_slice_bounds_tests.rs"
);

#[cfg(test)]
mod aspect_tests {
    use super::{Options, Tree};
    use base64::{Engine, engine::general_purpose::STANDARD};

    #[test]
    fn nested_svg_without_viewbox_fills_image_viewport() -> Result<(), Box<dyn std::error::Error>> {
        for (viewbox, expected) in [("", 230.0), (r#" viewBox="0 0 512 512""#, 220.0)] {
            let nested = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512"{viewbox}><circle cx="256" cy="256" r="240" fill="red"/></svg>"#
            );
            let href = STANDARD.encode(nested);
            let source = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="230" height="220"><image id="sample" width="230" height="220" preserveAspectRatio="xMidYMid meet" href="data:image/svg+xml;base64,{href}"/></svg>"#
            );
            let tree = Tree::from_str(&source, &Options::default())?;
            let node = tree.node_by_id("sample").ok_or("image node missing")?;
            assert!((node.abs_bounding_box().width() - expected).abs() < 0.01);
        }
        Ok(())
    }
}
