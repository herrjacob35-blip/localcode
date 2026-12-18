// SPDX-License-Identifier: Apache-2.0
//! Win32 per-window DPI query with a safe 96-DPI fallback.

use crate::platform::dpi::DpiScale;

use super::ffi;

/// Returns the display scale for a valid native window handle.
pub(super) fn scale(hwnd: ffi::Hwnd) -> DpiScale {
    let dpi = {
        // SAFETY: The caller passes a live HWND owned by its WindowsWindow.
        unsafe { ffi::GetDpiForWindow(hwnd) }
    };
    DpiScale::from_dpi(dpi)
}

#[cfg(test)]
mod tests {
    use crate::platform::dpi::DpiScale;

    #[test]
    fn shared_scale_has_a_baseline() {
        assert_eq!(DpiScale::default().factor(), 1.0);
    }
}
