/* Copyright 2023 the Resvg Authors */
/* SPDX-License-Identifier: Apache-2.0 OR MIT */

/// Checks that type has a default value.
pub(super) trait IsDefault: Default {
    /// Checks that type has a default value.
    fn is_default(&self) -> bool;
}

impl<T: Default + PartialEq + Copy> IsDefault for T {
    #[inline]
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
