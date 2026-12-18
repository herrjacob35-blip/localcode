// SPDX-License-Identifier: Apache-2.0
//! Unit and opt-in Xvfb tests for native X11 window support.

use super::{allocate_resource_id, display_socket_number, estimate_dpi, X11Window};
use crate::gfx::color::Color;
use crate::gfx::damage::Damage;
use crate::gfx::framebuffer::Framebuffer;
use crate::platform::dpi::DpiScale;
use crate::platform::linux::x11_wire::SetupInfo;
use crate::platform::{Window, WindowConfig};

#[test]
fn accepts_local_display_forms_only() {
    assert_eq!(display_socket_number(":2.0").expect("local display"), "2");
    assert_eq!(display_socket_number("unix:3").expect("local display"), "3");
    assert!(display_socket_number("remote:0").is_err());
}

#[test]
fn selects_resource_and_estimates_display_scale() {
    let setup = SetupInfo {
        root_window: 1,
        resource_id_base: 0x200000,
        resource_id_mask: 0x1fffff,
        width_pixels: 1920,
        height_pixels: 1080,
        width_millimeters: 510,
        height_millimeters: 287,
        max_request_units: 65535,
        image_byte_order: 0,
        root_depth: 24,
        visual_class: 4,
        red_mask: 0x00ff0000,
        green_mask: 0x0000ff00,
        blue_mask: 0x000000ff,
        bits_per_pixel: 32,
        scanline_pad: 32,
    };
    assert_eq!(
        allocate_resource_id(setup, 0).expect("resource id"),
        0x200001
    );
    assert_eq!(
        allocate_resource_id(setup, 1).expect("resource id"),
        0x200002
    );
    assert_eq!(estimate_dpi(setup), DpiScale::from_dpi(96));
}

#[test]
fn x11_clipboard_and_framebuffer_smoke_if_explicitly_enabled() {
    if std::env::var_os("LOCALCODE_TEST_X11").is_none() {
        return;
    }
    let mut window = X11Window::open(WindowConfig::default()).expect("open test X11 window");
    let (width, height) = window.size();
    let mut framebuffer = Framebuffer::new(width, height).expect("framebuffer");
    framebuffer.pixels_mut().fill(Color::rgb(24, 28, 32));
    let mut damage = Damage::new(width, height);
    damage.mark_full();
    window
        .present(&framebuffer, &damage.take())
        .expect("present X11 framebuffer");
    window
        .set_clipboard_text("localcode clipboard test")
        .expect("take X11 clipboard ownership");
    assert_eq!(
        window.clipboard_text().expect("read X11 clipboard"),
        Some("localcode clipboard test".to_owned())
    );
}
