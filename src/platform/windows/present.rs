// SPDX-License-Identifier: Apache-2.0
//! Win32 presentation of software framebuffer damage through GDI.

use std::ffi::c_void;

use crate::error::{Error, Result};
use crate::gfx::color::Color;
use crate::gfx::framebuffer::Framebuffer;
use crate::gfx::geometry::Rect;

use super::ffi;

const BI_RGB: u32 = 0;
const DIB_RGB_COLORS: u32 = 0;

/// Copies only the dirty framebuffer regions to the window's client DC.
pub(super) fn present(hwnd: ffi::Hwnd, framebuffer: &Framebuffer, damage: &[Rect]) -> Result<()> {
    if damage.is_empty() {
        return Ok(());
    }
    let (width, height) = framebuffer.size();
    let dib = encode_bgrx(framebuffer)?;
    let width_i32 =
        i32::try_from(width).map_err(|_| Error::new("framebuffer width is too large"))?;
    let height_i32 =
        i32::try_from(height).map_err(|_| Error::new("framebuffer height is too large"))?;
    let image_bytes =
        u32::try_from(dib.len()).map_err(|_| Error::new("framebuffer image is too large"))?;
    let info = ffi::BitmapInfo {
        header: ffi::BitmapInfoHeader {
            size: std::mem::size_of::<ffi::BitmapInfoHeader>() as u32,
            width: width_i32,
            height: -height_i32,
            planes: 1,
            bit_count: 32,
            compression: BI_RGB,
            size_image: image_bytes,
            ..ffi::BitmapInfoHeader::default()
        },
        colors: [0],
    };
    let dc = unsafe {
        // SAFETY: `hwnd` is owned by the live WindowsWindow that called this function.
        ffi::GetDC(hwnd)
    };
    if dc.is_null() {
        return Err(last_error("could not acquire the window drawing surface"));
    }

    let bounds = Rect::new(0, 0, width, height);
    let result = (|| {
        for dirty in damage {
            let Some(rect) = dirty.intersection(bounds) else {
                continue;
            };
            let copied = unsafe {
                // SAFETY: `dib` contains width*height 32-bit pixels, `info` describes that
                // allocation, and `rect` has been clipped to the framebuffer dimensions.
                ffi::SetDIBitsToDevice(
                    dc,
                    rect.x,
                    rect.y,
                    rect.width,
                    rect.height,
                    rect.x,
                    rect.y,
                    0,
                    rect.height,
                    dib.as_ptr().cast::<c_void>(),
                    &info,
                    DIB_RGB_COLORS,
                )
            };
            if copied == 0 {
                return Err(last_error("could not present the framebuffer"));
            }
        }
        Ok(())
    })();
    let released = unsafe {
        // SAFETY: `dc` is the device context acquired above and is released exactly once.
        ffi::ReleaseDC(hwnd, dc)
    };
    if released == 0 && result.is_ok() {
        return Err(last_error("could not release the window drawing surface"));
    }
    result
}

fn encode_bgrx(framebuffer: &Framebuffer) -> Result<Vec<u8>> {
    let byte_count = framebuffer
        .len()
        .checked_mul(4)
        .ok_or_else(|| Error::new("framebuffer image is too large"))?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(byte_count).map_err(|error| {
        Error::new(format!(
            "could not allocate the native image buffer: {error}"
        ))
    })?;
    for Color { r, g, b, .. } in framebuffer.pixels() {
        bytes.extend_from_slice(&[*b, *g, *r, 0]);
    }
    Ok(bytes)
}

fn last_error(context: &str) -> Error {
    let code = unsafe {
        // SAFETY: GetLastError has no preconditions and returns this thread's last Win32 error.
        ffi::GetLastError()
    };
    Error::new(format!("{context} (Windows error {code})"))
}

#[cfg(test)]
mod tests {
    use super::encode_bgrx;
    use crate::gfx::color::Color;
    use crate::gfx::framebuffer::Framebuffer;

    #[test]
    fn encodes_top_down_bgrx_pixels() {
        let mut framebuffer = Framebuffer::new(2, 1).expect("framebuffer");
        framebuffer
            .pixels_mut()
            .copy_from_slice(&[Color::rgb(1, 2, 3), Color::rgba(4, 5, 6, 7)]);
        assert_eq!(
            encode_bgrx(&framebuffer).expect("BGRX image"),
            [3, 2, 1, 0, 6, 5, 4, 0]
        );
    }
}
