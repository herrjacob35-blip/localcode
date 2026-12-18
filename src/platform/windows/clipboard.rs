// SPDX-License-Identifier: Apache-2.0
//! Bounded Win32 Unicode text clipboard operations.

use std::ptr;

use crate::error::{Error, Result};
use crate::platform::clipboard::{validate_text, MAX_CLIPBOARD_BYTES};

use super::ffi;

const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;
const MAX_UTF16_BYTES: usize = MAX_CLIPBOARD_BYTES * 2 + 2;

/// Writes UTF-16 text to the system clipboard.
pub fn set_text(owner: ffi::Hwnd, text: &str) -> Result<()> {
    validate_text(text)?;
    let clipboard = ClipboardGuard::open(owner)?;
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let memory = {
        // SAFETY: GlobalAlloc is called with a non-zero, checked allocation size.
        unsafe { ffi::GlobalAlloc(GMEM_MOVEABLE, wide.len() * std::mem::size_of::<u16>()) }
    };
    if memory.is_null() {
        return Err(last_error("could not allocate clipboard memory"));
    }
    let locked = {
        // SAFETY: `memory` is a valid movable global allocation owned by this function.
        unsafe { ffi::GlobalLock(memory) }
    };
    if locked.is_null() {
        let error = last_error("could not access clipboard memory");
        // SAFETY: The allocation has not been transferred to the clipboard.
        unsafe {
            ffi::GlobalFree(memory);
        }
        return Err(error);
    }
    // SAFETY: The allocation is at least `wide.len() * size_of::<u16>()` bytes and is locked.
    unsafe {
        ptr::copy_nonoverlapping(wide.as_ptr(), locked.cast::<u16>(), wide.len());
        ffi::GlobalUnlock(memory);
    }

    let emptied = {
        // SAFETY: `clipboard` holds an open clipboard until it is dropped.
        unsafe { ffi::EmptyClipboard() }
    };
    if emptied == 0 {
        let error = last_error("could not clear the system clipboard");
        // SAFETY: The memory is still owned by this function because it was not transferred.
        unsafe {
            ffi::GlobalFree(memory);
        }
        return Err(error);
    }
    let transferred = {
        // SAFETY: The clipboard is open and `memory` contains a terminated CF_UNICODETEXT value.
        unsafe { ffi::SetClipboardData(CF_UNICODETEXT, memory) }
    };
    if transferred.is_null() {
        let error = last_error("could not set clipboard text");
        // SAFETY: A failed SetClipboardData call does not transfer ownership.
        unsafe {
            ffi::GlobalFree(memory);
        }
        return Err(error);
    }
    drop(clipboard);
    Ok(())
}

/// Reads bounded UTF-16 text from the system clipboard.
pub fn get_text(owner: ffi::Hwnd) -> Result<Option<String>> {
    let clipboard = ClipboardGuard::open(owner)?;
    let memory = {
        // SAFETY: The clipboard is open and the requested format is a standard system format.
        unsafe { ffi::GetClipboardData(CF_UNICODETEXT) }
    };
    if memory.is_null() {
        drop(clipboard);
        return Ok(None);
    }
    let byte_len = {
        // SAFETY: `memory` is a clipboard-owned handle returned by GetClipboardData.
        unsafe { ffi::GlobalSize(memory) }
    };
    if !(2..=MAX_UTF16_BYTES).contains(&byte_len) || !byte_len.is_multiple_of(2) {
        return Err(Error::new(
            "clipboard text is missing or exceeds the size limit",
        ));
    }
    let locked = {
        // SAFETY: `memory` is a valid clipboard-owned global allocation.
        unsafe { ffi::GlobalLock(memory) }
    };
    if locked.is_null() {
        return Err(last_error("could not access clipboard text"));
    }
    let units = byte_len / 2;
    let text = {
        // SAFETY: GlobalSize reports the readable allocation length and `locked` is locked.
        unsafe { std::slice::from_raw_parts(locked.cast::<u16>(), units) }
    };
    let end = text.iter().position(|unit| *unit == 0).unwrap_or(units);
    let result = String::from_utf16(&text[..end])
        .map_err(|_| Error::new("the system clipboard contains invalid Unicode text"));
    // SAFETY: This balances the successful GlobalLock above.
    unsafe {
        ffi::GlobalUnlock(memory);
    }
    drop(clipboard);
    result.map(Some)
}

struct ClipboardGuard;

impl ClipboardGuard {
    fn open(owner: ffi::Hwnd) -> Result<Self> {
        let opened = {
            // SAFETY: `owner` is either null or a live HWND owned by the caller.
            unsafe { ffi::OpenClipboard(owner) }
        };
        if opened == 0 {
            return Err(last_error("the system clipboard is busy"));
        }
        Ok(Self)
    }
}

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        // SAFETY: This guard is created only after OpenClipboard succeeds and closes once.
        unsafe {
            ffi::CloseClipboard();
        }
    }
}

fn last_error(context: &str) -> Error {
    let code = unsafe {
        // SAFETY: GetLastError has no preconditions and reads this thread's Win32 error code.
        ffi::GetLastError()
    };
    Error::new(format!("{context} (Windows error {code})"))
}

#[cfg(test)]
mod tests {
    use super::MAX_UTF16_BYTES;

    #[test]
    fn utf16_bound_includes_terminator() {
        assert_eq!(MAX_UTF16_BYTES, 32_002);
    }
}
