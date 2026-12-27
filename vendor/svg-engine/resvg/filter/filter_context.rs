/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::{
    Error, FilterResult, Image, IntRect, apply_blend, apply_blur, apply_color_matrix,
    apply_component_transfer, apply_composite, apply_convolve_matrix, apply_diffuse_lighting,
    apply_displacement_map, apply_drop_shadow, apply_flood, apply_image, apply_merge,
    apply_morphology, apply_offset, apply_specular_lighting, apply_tile, apply_turbulence,
    get_input,
};

pub(super) struct FilterContext<'a> {
    pub(super) region: IntRect,
    pub(super) subregion: IntRect,
    pub(super) ts: crate::svg_engine::usvg::Transform,
    pub(super) source: &'a tiny_skia::Pixmap,
    pub(super) results: &'a [FilterResult],
    pub(super) color_space: crate::svg_engine::usvg::filter::ColorInterpolation,
}

impl FilterContext<'_> {
    fn input(&self, input: &crate::svg_engine::usvg::filter::Input) -> Result<Image, Error> {
        get_input(input, self.region, self.source, self.results)
    }

    fn input_pair(
        &self,
        first: &crate::svg_engine::usvg::filter::Input,
        second: &crate::svg_engine::usvg::filter::Input,
    ) -> Result<(Image, Image), Error> {
        let input1 = self.input(first)?;
        let input2 = self.input(second)?;
        Ok((input1, input2))
    }

    pub(super) fn apply(
        &self,
        kind: &crate::svg_engine::usvg::filter::Kind,
    ) -> Result<Image, Error> {
        use crate::svg_engine::usvg::filter::Kind;
        match kind {
            Kind::Blend(fe) => self.blend(fe),
            Kind::DropShadow(fe) => self.drop_shadow(fe),
            Kind::Flood(fe) => self.flood(fe),
            Kind::GaussianBlur(fe) => self.gaussian_blur(fe),
            Kind::Offset(fe) => self.offset(fe),
            Kind::Composite(fe) => self.composite(fe),
            Kind::Merge(fe) => self.merge(fe),
            Kind::Tile(fe) => self.tile(fe),
            Kind::Image(fe) => self.image(fe),
            Kind::ComponentTransfer(fe) => self.component_transfer(fe),
            Kind::ColorMatrix(fe) => self.color_matrix(fe),
            Kind::ConvolveMatrix(fe) => self.convolve_matrix(fe),
            Kind::Morphology(fe) => self.morphology(fe),
            Kind::DisplacementMap(fe) => self.displacement_map(fe),
            Kind::Turbulence(fe) => self.turbulence(fe),
            Kind::DiffuseLighting(fe) => self.diffuse_lighting(fe),
            Kind::SpecularLighting(fe) => self.specular_lighting(fe),
        }
    }

    fn drop_shadow(
        &self,
        fe: &crate::svg_engine::usvg::filter::DropShadow,
    ) -> Result<Image, Error> {
        apply_drop_shadow(fe, self.color_space, self.ts, self.input(fe.input())?)
    }

    fn flood(&self, fe: &crate::svg_engine::usvg::filter::Flood) -> Result<Image, Error> {
        apply_flood(fe, self.region)
    }

    fn gaussian_blur(
        &self,
        fe: &crate::svg_engine::usvg::filter::GaussianBlur,
    ) -> Result<Image, Error> {
        apply_blur(fe, self.color_space, self.ts, self.input(fe.input())?)
    }

    fn offset(&self, fe: &crate::svg_engine::usvg::filter::Offset) -> Result<Image, Error> {
        apply_offset(fe, self.ts, self.input(fe.input())?)
    }

    fn merge(&self, fe: &crate::svg_engine::usvg::filter::Merge) -> Result<Image, Error> {
        apply_merge(fe, self.color_space, self.region, self.source, self.results)
    }

    fn tile(&self, fe: &crate::svg_engine::usvg::filter::Tile) -> Result<Image, Error> {
        apply_tile(self.input(fe.input())?, self.region)
    }

    fn image(&self, fe: &crate::svg_engine::usvg::filter::Image) -> Result<Image, Error> {
        apply_image(fe, self.region, self.subregion, self.ts)
    }

    fn component_transfer(
        &self,
        fe: &crate::svg_engine::usvg::filter::ComponentTransfer,
    ) -> Result<Image, Error> {
        apply_component_transfer(fe, self.color_space, self.input(fe.input())?)
    }

    fn color_matrix(
        &self,
        fe: &crate::svg_engine::usvg::filter::ColorMatrix,
    ) -> Result<Image, Error> {
        apply_color_matrix(fe, self.color_space, self.input(fe.input())?)
    }

    fn convolve_matrix(
        &self,
        fe: &crate::svg_engine::usvg::filter::ConvolveMatrix,
    ) -> Result<Image, Error> {
        apply_convolve_matrix(fe, self.color_space, self.input(fe.input())?)
    }

    fn morphology(&self, fe: &crate::svg_engine::usvg::filter::Morphology) -> Result<Image, Error> {
        apply_morphology(fe, self.color_space, self.ts, self.input(fe.input())?)
    }

    fn turbulence(&self, fe: &crate::svg_engine::usvg::filter::Turbulence) -> Result<Image, Error> {
        apply_turbulence(fe, self.region, self.color_space, self.ts)
    }

    fn diffuse_lighting(
        &self,
        fe: &crate::svg_engine::usvg::filter::DiffuseLighting,
    ) -> Result<Image, Error> {
        apply_diffuse_lighting(
            fe,
            self.region,
            self.color_space,
            self.ts,
            self.input(fe.input())?,
        )
    }

    fn specular_lighting(
        &self,
        fe: &crate::svg_engine::usvg::filter::SpecularLighting,
    ) -> Result<Image, Error> {
        apply_specular_lighting(
            fe,
            self.region,
            self.color_space,
            self.ts,
            self.input(fe.input())?,
        )
    }

    fn blend(&self, fe: &crate::svg_engine::usvg::filter::Blend) -> Result<Image, Error> {
        let (input1, input2) = self.input_pair(fe.input1(), fe.input2())?;
        apply_blend(fe, self.color_space, self.region, input1, input2)
    }

    fn composite(&self, fe: &crate::svg_engine::usvg::filter::Composite) -> Result<Image, Error> {
        let (input1, input2) = self.input_pair(fe.input1(), fe.input2())?;
        apply_composite(fe, self.color_space, self.region, input1, input2)
    }

    fn displacement_map(
        &self,
        fe: &crate::svg_engine::usvg::filter::DisplacementMap,
    ) -> Result<Image, Error> {
        let (input1, input2) = self.input_pair(fe.input1(), fe.input2())?;
        apply_displacement_map(fe, self.region, self.color_space, self.ts, input1, input2)
    }
}
