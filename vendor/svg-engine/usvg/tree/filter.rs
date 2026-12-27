/* Copyright 2018 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

//! SVG filter types.

use crate::svg_engine::usvg::{NonEmptyString, NonZeroRect};

mod color;
mod composition;
mod convolution;
mod displacement;
mod image;
mod light_source;
mod lighting;
mod shadow;
mod spatial;
mod turbulence;

pub use color::{ColorMatrix, ColorMatrixKind, ComponentTransfer, TransferFunction};
pub use composition::{Blend, Composite, CompositeOperator, Merge};
pub use convolution::{ConvolveMatrix, ConvolveMatrixData, EdgeMode};
pub use displacement::{ColorChannel, DisplacementMap};
pub use image::Image;
pub use light_source::{DistantLight, LightSource, PointLight, SpotLight};
pub use lighting::{DiffuseLighting, SpecularLighting};
pub use shadow::{DropShadow, Flood, GaussianBlur};
pub use spatial::{Morphology, MorphologyOperator, Offset, Tile};
pub use turbulence::{Turbulence, TurbulenceKind};

/// A filter element.
///
/// `filter` element in the SVG.
#[derive(Debug)]
pub struct Filter {
    pub(crate) id: NonEmptyString,
    pub(crate) rect: NonZeroRect,
    pub(crate) primitives: Vec<Primitive>,
}

impl Filter {
    /// Element's ID.
    ///
    /// Taken from the SVG itself.
    /// Used only during SVG writing. `resvg` doesn't rely on this property.
    pub fn id(&self) -> &str {
        self.id.get()
    }

    /// Filter region.
    ///
    /// `x`, `y`, `width` and `height` in the SVG.
    pub fn rect(&self) -> NonZeroRect {
        self.rect
    }

    /// A list of filter primitives.
    pub fn primitives(&self) -> &[Primitive] {
        &self.primitives
    }
}

/// A filter primitive element.
#[derive(Clone, Debug)]
pub struct Primitive {
    pub(crate) rect: NonZeroRect,
    pub(crate) color_interpolation: ColorInterpolation,
    pub(crate) result: String,
    pub(crate) kind: Kind,
}

impl Primitive {
    /// Filter subregion.
    ///
    /// `x`, `y`, `width` and `height` in the SVG.
    pub fn rect(&self) -> NonZeroRect {
        self.rect
    }

    /// Color interpolation mode.
    ///
    /// `color-interpolation-filters` in the SVG.
    pub fn color_interpolation(&self) -> ColorInterpolation {
        self.color_interpolation
    }

    /// Assigned name for this filter primitive.
    ///
    /// `result` in the SVG.
    pub fn result(&self) -> &str {
        &self.result
    }

    /// Filter primitive kind.
    pub fn kind(&self) -> &Kind {
        &self.kind
    }
}

/// A filter kind.
#[allow(missing_docs)]
#[derive(Clone, Debug)]
pub enum Kind {
    Blend(Blend),
    ColorMatrix(ColorMatrix),
    ComponentTransfer(ComponentTransfer),
    Composite(Composite),
    ConvolveMatrix(ConvolveMatrix),
    DiffuseLighting(DiffuseLighting),
    DisplacementMap(DisplacementMap),
    DropShadow(DropShadow),
    Flood(Flood),
    GaussianBlur(GaussianBlur),
    Image(Image),
    Merge(Merge),
    Morphology(Morphology),
    Offset(Offset),
    SpecularLighting(SpecularLighting),
    Tile(Tile),
    Turbulence(Turbulence),
}

impl Kind {
    /// Checks that `FilterKind` has a specific input.
    pub fn has_input(&self, input: &Input) -> bool {
        match self {
            Kind::Blend(fe) => fe.input1 == *input || fe.input2 == *input,
            Kind::ColorMatrix(fe) => fe.input == *input,
            Kind::ComponentTransfer(fe) => fe.input == *input,
            Kind::Composite(fe) => fe.input1 == *input || fe.input2 == *input,
            Kind::ConvolveMatrix(fe) => fe.input == *input,
            Kind::DiffuseLighting(fe) => fe.input == *input,
            Kind::DisplacementMap(fe) => fe.input1 == *input || fe.input2 == *input,
            Kind::DropShadow(fe) => fe.input == *input,
            Kind::Flood(_) => false,
            Kind::GaussianBlur(fe) => fe.input == *input,
            Kind::Image(_) => false,
            Kind::Merge(fe) => fe.inputs.iter().any(|i| i == input),
            Kind::Morphology(fe) => fe.input == *input,
            Kind::Offset(fe) => fe.input == *input,
            Kind::SpecularLighting(fe) => fe.input == *input,
            Kind::Tile(fe) => fe.input == *input,
            Kind::Turbulence(_) => false,
        }
    }
}

/// Identifies input for a filter primitive.
#[allow(missing_docs)]
#[derive(Clone, PartialEq, Debug)]
pub enum Input {
    SourceGraphic,
    SourceAlpha,
    Reference(String),
}

/// A color interpolation mode.
///
/// The default is `ColorInterpolation::LinearRGB`.
#[allow(missing_docs)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ColorInterpolation {
    SRGB,
    #[default]
    LinearRGB,
}
