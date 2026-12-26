/* Copyright 2020 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

use super::ZERO_TOLERANCE_ULPS;
use crate::svg_engine::usvg::ApproxZeroUlps;

#[derive(Clone, Copy, Debug)]
pub(super) struct Vector2 {
    pub(super) x: f32,
    pub(super) y: f32,
}

impl Vector2 {
    #[inline]
    pub(super) fn new(x: f32, y: f32) -> Self {
        Vector2 { x, y }
    }

    #[inline]
    pub(super) fn approx_zero(&self) -> bool {
        self.x.approx_zero_ulps(ZERO_TOLERANCE_ULPS) && self.y.approx_zero_ulps(ZERO_TOLERANCE_ULPS)
    }
}

impl core::ops::Mul<f32> for Vector2 {
    type Output = Self;

    #[inline]
    fn mul(self, c: f32) -> Self::Output {
        Vector2 {
            x: self.x * c,
            y: self.y * c,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Vector3 {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) z: f32,
}

impl Vector3 {
    #[inline]
    pub(super) fn new(x: f32, y: f32, z: f32) -> Self {
        Vector3 { x, y, z }
    }

    #[inline]
    pub(super) fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    #[inline]
    pub(super) fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    #[inline]
    pub(super) fn normalized(&self) -> Option<Self> {
        let length = self.length();
        if !length.approx_zero_ulps(ZERO_TOLERANCE_ULPS) {
            Some(Vector3 {
                x: self.x / length,
                y: self.y / length,
                z: self.z / length,
            })
        } else {
            None
        }
    }
}

impl core::ops::Add<Vector3> for Vector3 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Vector3) -> Self::Output {
        Vector3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl core::ops::Sub<Vector3> for Vector3 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Vector3) -> Self::Output {
        Vector3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Normal {
    factor: Vector2,
    pub(super) normal: Vector2,
}

impl Normal {
    #[inline]
    pub(super) fn new(factor_x: f32, factor_y: f32, nx: i16, ny: i16) -> Self {
        Normal {
            factor: Vector2::new(factor_x, factor_y),
            normal: Vector2::new(-nx as f32, -ny as f32),
        }
    }
}

impl Normal {
    pub(super) fn scaled(self, surface_scale: f32) -> Vector3 {
        let mut n = self.normal * (surface_scale / f32::from(u8::MAX));
        n.x *= self.factor.x;
        n.y *= self.factor.y;
        Vector3::new(n.x, n.y, 1.0)
    }
}
