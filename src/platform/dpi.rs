// SPDX-License-Identifier: Apache-2.0
//! Normalized display scale derived from native DPI measurements.

/// DPI value with safe conversion to a device scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DpiScale {
    dpi: u32,
}

impl DpiScale {
    /// Constructs a scale, replacing invalid zero DPI with the 96-DPI baseline.
    pub fn from_dpi(dpi: u32) -> Self {
        Self {
            dpi: if dpi == 0 { 96 } else { dpi },
        }
    }

    /// Returns the measured DPI.
    pub fn dpi(self) -> u32 {
        self.dpi
    }

    /// Returns the scale relative to the conventional 96-DPI baseline.
    pub fn factor(self) -> f32 {
        self.dpi as f32 / 96.0
    }
}

impl Default for DpiScale {
    fn default() -> Self {
        Self::from_dpi(96)
    }
}

#[cfg(test)]
mod tests {
    use super::DpiScale;

    #[test]
    fn zero_dpi_uses_the_baseline() {
        assert_eq!(DpiScale::from_dpi(0), DpiScale::default());
        assert_eq!(DpiScale::from_dpi(144).factor(), 1.5);
    }
}
