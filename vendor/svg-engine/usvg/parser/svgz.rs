/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::Error;

impl crate::svg_engine::usvg::Tree {
    /// Decompresses an SVGZ file.
    pub fn decompress_svgz(data: &[u8]) -> Result<Vec<u8>, Error> {
        use std::io::Read;

        let mut decoder = flate2::read::GzDecoder::new(data);
        let mut decoded = Vec::with_capacity(data.len() * 2);
        decoder
            .read_to_end(&mut decoded)
            .map_err(|_| Error::MalformedGZip)?;
        Ok(decoded)
    }
}

/// 圧縮された SVG を展開する既存の公開入口。
pub const DECOMPRESS_SVGZ: fn(&[u8]) -> Result<Vec<u8>, Error> =
    crate::svg_engine::usvg::Tree::decompress_svgz;
pub use DECOMPRESS_SVGZ as decompress_svgz;
