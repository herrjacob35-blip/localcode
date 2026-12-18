// SPDX-License-Identifier: Apache-2.0
//! Win32 types and the small set of native functions used by the window backend.

use std::ffi::c_void;

/// Opaque Win32 handle.
pub type Handle = *mut c_void;
/// Native top-level window handle.
pub type Hwnd = Handle;
/// Process module instance handle.
pub type Hinstance = Handle;
/// Icon handle.
pub type Hicon = Handle;
/// Cursor handle.
pub type Hcursor = Handle;
/// Brush handle.
pub type Hbrush = Handle;
/// Unsigned message parameter.
pub type Wparam = usize;
/// Signed message parameter.
pub type Lparam = isize;
/// Signed window-procedure result.
pub type Lresult = isize;

/// Win32 point structure.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: i32,
    /// Vertical coordinate.
    pub y: i32,
}

/// Win32 message queue record.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Message {
    /// Destination window.
    pub hwnd: Hwnd,
    /// Message identifier.
    pub message: u32,
    /// Message-specific word parameter.
    pub wparam: Wparam,
    /// Message-specific long parameter.
    pub lparam: Lparam,
    /// Timestamp.
    pub time: u32,
    /// Pointer location.
    pub point: Point,
    /// Reserved field.
    pub private: u32,
}

/// Win32 window-class registration record.
#[repr(C)]
pub struct WindowClassW {
    /// Class style bits.
    pub style: u32,
    /// Window procedure callback.
    pub window_proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
    /// Additional class bytes.
    pub class_extra: i32,
    /// Additional window bytes.
    pub window_extra: i32,
    /// Owning module.
    pub instance: Hinstance,
    /// Class icon.
    pub icon: Hicon,
    /// Class cursor.
    pub cursor: Hcursor,
    /// Background brush.
    pub background: Hbrush,
    /// Menu resource name.
    pub menu_name: *const u16,
    /// Class name.
    pub class_name: *const u16,
}

/// Win32 rectangle.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    /// Left edge.
    pub left: i32,
    /// Top edge.
    pub top: i32,
    /// Right edge.
    pub right: i32,
    /// Bottom edge.
    pub bottom: i32,
}

/// Win32 DIB metadata header.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BitmapInfoHeader {
    /// Header size in bytes.
    pub size: u32,
    /// Bitmap width.
    pub width: i32,
    /// Bitmap height; negative values describe top-down pixels.
    pub height: i32,
    /// Number of color planes.
    pub planes: u16,
    /// Bits per pixel.
    pub bit_count: u16,
    /// Compression mode.
    pub compression: u32,
    /// Image data size in bytes.
    pub size_image: u32,
    /// Horizontal pixels per meter.
    pub x_pixels_per_meter: i32,
    /// Vertical pixels per meter.
    pub y_pixels_per_meter: i32,
    /// Number of used palette colors.
    pub colors_used: u32,
    /// Number of important palette colors.
    pub colors_important: u32,
}

/// Win32 bitmap metadata record.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BitmapInfo {
    /// Header describing the image.
    pub header: BitmapInfoHeader,
    /// Placeholder palette entry required by the native structure layout.
    pub colors: [u32; 1],
}

#[link(name = "user32")]
unsafe extern "system" {
    /// Registers a native window class.
    pub fn RegisterClassW(window_class: *const WindowClassW) -> u16;
    /// Creates a native top-level or child window.
    pub fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Handle,
        instance: Hinstance,
        parameter: *mut c_void,
    ) -> Hwnd;
    /// Dispatches a message to the default window procedure.
    pub fn DefWindowProcW(hwnd: Hwnd, message: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
    /// Destroys a native window.
    pub fn DestroyWindow(hwnd: Hwnd) -> i32;
    /// Makes a native window visible or changes its show state.
    pub fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    /// Requests an immediate non-client update.
    pub fn UpdateWindow(hwnd: Hwnd) -> i32;
    /// Removes a queued message for optional dispatch.
    pub fn PeekMessageW(message: *mut Message, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
    /// Translates virtual-key messages into character messages.
    pub fn TranslateMessage(message: *const Message) -> i32;
    /// Dispatches a message to its window procedure.
    pub fn DispatchMessageW(message: *const Message) -> Lresult;
    /// Waits for queued messages or a timeout without polling.
    pub fn MsgWaitForMultipleObjectsEx(
        count: u32,
        handles: *const Handle,
        timeout_ms: u32,
        wake_mask: u32,
        flags: u32,
    ) -> u32;
    /// Posts a quit message to the calling thread's queue.
    pub fn PostQuitMessage(exit_code: i32);
    /// Changes a window's UTF-16 title.
    pub fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    /// Reads the client rectangle.
    pub fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    /// Returns effective DPI for a window.
    pub fn GetDpiForWindow(hwnd: Hwnd) -> u32;
    /// Gets a device context for the window's client area.
    pub fn GetDC(hwnd: Hwnd) -> Handle;
    /// Releases a device context returned by GetDC.
    pub fn ReleaseDC(hwnd: Hwnd, dc: Handle) -> i32;
    /// Enables system DPI awareness for the current process.
    pub fn SetProcessDPIAware() -> i32;
    /// Opens the system clipboard for the calling window.
    pub fn OpenClipboard(owner: Hwnd) -> i32;
    /// Closes the calling thread's open clipboard.
    pub fn CloseClipboard() -> i32;
    /// Removes all formats from the open clipboard.
    pub fn EmptyClipboard() -> i32;
    /// Places a data handle on the open clipboard.
    pub fn SetClipboardData(format: u32, memory: Handle) -> Handle;
    /// Retrieves a data handle from the open clipboard.
    pub fn GetClipboardData(format: u32) -> Handle;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    /// Copies a top-down DIB image to a device context.
    pub fn SetDIBitsToDevice(
        dc: Handle,
        x_dest: i32,
        y_dest: i32,
        width: u32,
        height: u32,
        x_source: i32,
        y_source: i32,
        start_scan: u32,
        scan_lines: u32,
        bits: *const c_void,
        bitmap_info: *const BitmapInfo,
        color_use: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Returns the current process module handle.
    pub fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
    /// Returns the last Win32 error for the calling thread.
    pub fn GetLastError() -> u32;
    /// Allocates movable global memory.
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
    /// Releases global memory not owned by the clipboard.
    pub fn GlobalFree(memory: Handle) -> Handle;
    /// Locks a global-memory allocation.
    pub fn GlobalLock(memory: Handle) -> *mut c_void;
    /// Unlocks a global-memory allocation.
    pub fn GlobalUnlock(memory: Handle) -> i32;
    /// Returns the size of a global-memory allocation.
    pub fn GlobalSize(memory: Handle) -> usize;
}
