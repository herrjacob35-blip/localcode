// SPDX-License-Identifier: Apache-2.0
//! X11 ZPixmap encoding and bounded PutImage requests.

use std::io::Write;
use std::os::unix::net::UnixStream;

use crate::error::{Error, Result};
use crate::gfx::color::Color;
use crate::gfx::framebuffer::Framebuffer;
use crate::gfx::geometry::Rect;

use super::x11_atoms::{put_u16, put_u32};
use super::x11_wire::{self, SetupInfo};

const CREATE_GC: u8 = 55;
const PUT_IMAGE: u8 = 72;
const Z_PIXMAP: u8 = 2;
const TRUE_COLOR: u8 = 4;

/// Creates a graphics context compatible with the selected drawable.
pub fn create_gc(stream: &mut UnixStream, gc_id: u32, drawable: u32) -> Result<()> {
    let mut request = Vec::with_capacity(20);
    request.extend_from_slice(&[CREATE_GC, 0]);
    put_u16(&mut request, 5);
    put_u32(&mut request, gc_id);
    put_u32(&mut request, drawable);
    put_u32(&mut request, 1 << 16);
    put_u32(&mut request, 0);
    x11_wire::send_request(stream, &request)
}

/// Encodes and sends dirty rectangles using the server's root visual format.
pub fn present(
    stream: &mut UnixStream,
    window_id: u32,
    gc_id: u32,
    setup: SetupInfo,
    framebuffer: &Framebuffer,
    damage: &[Rect],
) -> Result<()> {
    if damage.is_empty() {
        return Ok(());
    }
    let format = PixelFormat::new(setup)?;
    let (frame_width, frame_height) = framebuffer.size();
    let bounds = Rect::new(0, 0, frame_width, frame_height);
    let row_limit_bytes = request_limit_bytes(setup)?;
    for dirty in damage {
        let Some(rect) = dirty.intersection(bounds) else {
            continue;
        };
        let x = i16::try_from(rect.x)
            .map_err(|_| Error::new("X11 presentation cannot address this horizontal position"))?;
        let y = i16::try_from(rect.y)
            .map_err(|_| Error::new("X11 presentation cannot address this vertical position"))?;
        let width = u16::try_from(rect.width)
            .map_err(|_| Error::new("X11 damage width exceeds protocol limits"))?;
        let stride = format.row_stride(rect.width)?;
        let max_rows = row_limit_bytes
            .checked_sub(24)
            .ok_or_else(|| Error::new("X11 server request limit is too small"))?
            .checked_div(stride)
            .ok_or_else(|| Error::new("X11 damage width is invalid"))?
            .min(usize::from(u16::MAX));
        if max_rows == 0 {
            return Err(Error::new(
                "X11 server request limit cannot fit one image row",
            ));
        }
        let mut row_offset = 0_u32;
        while row_offset < rect.height {
            let rows = (rect.height - row_offset).min(max_rows.min(u32::MAX as usize) as u32);
            let data_len = stride
                .checked_mul(rows as usize)
                .ok_or_else(|| Error::new("X11 image data exceeds request limits"))?;
            let mut request = Vec::with_capacity(24 + data_len);
            request.extend_from_slice(&[PUT_IMAGE, Z_PIXMAP]);
            put_u16(&mut request, 0);
            put_u32(&mut request, window_id);
            put_u32(&mut request, gc_id);
            put_u16(&mut request, width);
            put_u16(
                &mut request,
                u16::try_from(rows)
                    .map_err(|_| Error::new("X11 image strip height exceeds protocol limits"))?,
            );
            put_u16(&mut request, x as u16);
            let row_y = i16::try_from(i32::from(y) + row_offset as i32).map_err(|_| {
                Error::new("X11 presentation cannot address this vertical position")
            })?;
            put_u16(&mut request, row_y as u16);
            request.extend_from_slice(&[0, setup.root_depth, 0, 0]);
            for source_y in rect.y as u32 + row_offset..rect.y as u32 + row_offset + rows {
                let row_start = source_y as usize * frame_width as usize;
                let pixel_bytes = usize::from(format.bits_per_pixel / 8);
                for source_x in rect.x as u32..rect.x as u32 + rect.width {
                    format.encode(
                        framebuffer.pixels()[row_start + source_x as usize],
                        &mut request,
                    );
                }
                request.resize(
                    request.len() + stride - rect.width as usize * pixel_bytes,
                    0,
                );
            }
            request.resize((request.len() + 3) & !3, 0);
            let words = u16::try_from(request.len() / 4)
                .map_err(|_| Error::new("X11 image exceeds the request-size limit"))?;
            request[2..4].copy_from_slice(&words.to_le_bytes());
            x11_wire::send_request(stream, &request)?;
            row_offset += rows;
        }
    }
    stream
        .flush()
        .map_err(|error| Error::from(error).context("could not present the X11 framebuffer"))
}

#[derive(Debug, Clone, Copy)]
struct PixelFormat {
    bits_per_pixel: u8,
    scanline_pad: u8,
    byte_order: u8,
    red_mask: u32,
    green_mask: u32,
    blue_mask: u32,
}

impl PixelFormat {
    fn new(setup: SetupInfo) -> Result<Self> {
        if setup.visual_class != TRUE_COLOR {
            return Err(Error::new(
                "this X11 display uses a visual format that cannot be presented",
            ));
        }
        if !matches!(setup.bits_per_pixel, 16 | 24 | 32)
            || !matches!(setup.scanline_pad, 8 | 16 | 32)
            || setup.image_byte_order > 1
            || setup.root_depth > setup.bits_per_pixel
        {
            return Err(Error::new("the X11 root image format is unsupported"));
        }
        let masks = [setup.red_mask, setup.green_mask, setup.blue_mask];
        let allowed_bits = if setup.bits_per_pixel == 32 {
            u32::MAX
        } else {
            (1_u32 << setup.bits_per_pixel) - 1
        };
        if masks
            .iter()
            .any(|mask| *mask == 0 || mask & !allowed_bits != 0 || channel_shift(*mask).is_none())
            || masks[0] & masks[1] != 0
            || masks[0] & masks[2] != 0
            || masks[1] & masks[2] != 0
        {
            return Err(Error::new("the X11 root visual has invalid color masks"));
        }
        Ok(Self {
            bits_per_pixel: setup.bits_per_pixel,
            scanline_pad: setup.scanline_pad,
            byte_order: setup.image_byte_order,
            red_mask: masks[0],
            green_mask: masks[1],
            blue_mask: masks[2],
        })
    }

    fn row_stride(self, width: u32) -> Result<usize> {
        let bits = usize::try_from(width)
            .ok()
            .and_then(|width| width.checked_mul(usize::from(self.bits_per_pixel)))
            .ok_or_else(|| Error::new("X11 image row is too wide"))?;
        let pad = usize::from(self.scanline_pad);
        let aligned_bits = bits
            .checked_add(pad - 1)
            .map(|bits| bits / pad * pad)
            .ok_or_else(|| Error::new("X11 image row is too wide"))?;
        Ok(aligned_bits / 8)
    }

    fn encode(self, color: Color, output: &mut Vec<u8>) {
        let pixel = channel_value(color.r, self.red_mask)
            | channel_value(color.g, self.green_mask)
            | channel_value(color.b, self.blue_mask);
        let bytes = usize::from(self.bits_per_pixel / 8);
        if self.byte_order == 0 {
            output.extend_from_slice(&pixel.to_le_bytes()[..bytes]);
        } else {
            output.extend_from_slice(&pixel.to_be_bytes()[4 - bytes..]);
        }
    }
}

fn channel_shift(mask: u32) -> Option<(u32, u32)> {
    let shift = mask.trailing_zeros();
    let value = mask.checked_shr(shift)?;
    if u64::from(value) & (u64::from(value) + 1) == 0 {
        Some((shift, value))
    } else {
        None
    }
}

fn channel_value(channel: u8, mask: u32) -> u32 {
    let (shift, max) = channel_shift(mask).unwrap_or((0, 0));
    (((u64::from(channel) * u64::from(max) + 127) / 255) as u32) << shift
}

fn request_limit_bytes(setup: SetupInfo) -> Result<usize> {
    let units = if setup.max_request_units == 0 {
        usize::from(u16::MAX)
    } else {
        usize::from(setup.max_request_units)
    };
    units
        .checked_mul(4)
        .map(|bytes| bytes.min(usize::from(u16::MAX) * 4))
        .filter(|bytes| *bytes > 24)
        .ok_or_else(|| Error::new("X11 server request limit is invalid"))
}

#[cfg(test)]
mod tests {
    use super::{channel_value, create_gc, present, PixelFormat};
    use crate::gfx::color::Color;
    use crate::gfx::framebuffer::Framebuffer;
    use crate::gfx::geometry::Rect;
    use crate::platform::linux::x11_wire::SetupInfo;
    use std::io::Read;
    use std::os::unix::net::UnixStream;
    use std::thread;

    fn setup() -> SetupInfo {
        SetupInfo {
            root_window: 1,
            resource_id_base: 0,
            resource_id_mask: 0xff,
            width_pixels: 100,
            height_pixels: 100,
            width_millimeters: 0,
            height_millimeters: 0,
            max_request_units: 64,
            image_byte_order: 0,
            root_depth: 24,
            visual_class: 4,
            red_mask: 0x00ff0000,
            green_mask: 0x0000ff00,
            blue_mask: 0x000000ff,
            bits_per_pixel: 32,
            scanline_pad: 32,
        }
    }

    #[test]
    fn packs_channels_into_visual_masks() {
        assert_eq!(channel_value(255, 0x00ff0000), 0x00ff0000);
        let format = PixelFormat::new(setup()).expect("true-color format");
        let mut pixel = Vec::new();
        format.encode(Color::rgb(0x12, 0x34, 0x56), &mut pixel);
        assert_eq!(pixel, [0x56, 0x34, 0x12, 0]);
    }

    #[test]
    fn encodes_big_endian_sixteen_and_twenty_four_bit_pixels() {
        let mut format = setup();
        format.root_depth = 16;
        format.bits_per_pixel = 16;
        format.scanline_pad = 32;
        format.red_mask = 0xf800;
        format.green_mask = 0x07e0;
        format.blue_mask = 0x001f;
        let format = PixelFormat::new(format).expect("RGB565 format");
        assert_eq!(format.row_stride(1).expect("aligned stride"), 4);
        let mut pixel = Vec::new();
        format.encode(Color::rgb(255, 0, 0), &mut pixel);
        assert_eq!(pixel, [0, 0xf8]);

        let mut format = setup();
        format.bits_per_pixel = 24;
        format.image_byte_order = 1;
        format.red_mask = 0xff0000;
        format.green_mask = 0x00ff00;
        format.blue_mask = 0x0000ff;
        let format = PixelFormat::new(format).expect("24-bit format");
        let mut pixel = Vec::new();
        format.encode(Color::rgb(0x12, 0x34, 0x56), &mut pixel);
        assert_eq!(pixel, [0x12, 0x34, 0x56]);
    }

    #[test]
    fn emits_bounded_put_image_strips_for_dirty_regions() {
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        let mut framebuffer = Framebuffer::new(4, 4).expect("framebuffer");
        framebuffer.pixels_mut().fill(Color::rgb(1, 2, 3));
        let server_thread = thread::spawn(move || {
            let mut header = [0; 24];
            server.read_exact(&mut header).expect("PutImage header");
            assert_eq!(header[0], 72);
            assert_eq!(header[1], 2);
            assert_eq!(u16::from_le_bytes([header[2], header[3]]), 8);
            assert_eq!(u16::from_le_bytes([header[12], header[13]]), 2);
            assert_eq!(u16::from_le_bytes([header[14], header[15]]), 1);
            assert_eq!(&header[20..22], &[0, 24]);
            let mut data = [0; 8];
            server.read_exact(&mut data).expect("PutImage data");
            assert_eq!(data, [3, 2, 1, 0, 3, 2, 1, 0]);
        });
        present(
            &mut client,
            7,
            8,
            setup(),
            &framebuffer,
            &[Rect::new(1, 2, 2, 1)],
        )
        .expect("encode and send dirty rectangle");
        server_thread.join().expect("server thread");
    }

    #[test]
    fn graphics_context_request_has_correct_size() {
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        let server_thread = thread::spawn(move || {
            let mut request = [0; 20];
            server.read_exact(&mut request).expect("CreateGC request");
            assert_eq!(&request[..4], &[55, 0, 5, 0]);
        });
        create_gc(&mut client, 2, 1).expect("create context");
        server_thread.join().expect("server thread");
    }

    #[test]
    fn splits_rows_to_respect_the_server_request_limit() {
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        let mut framebuffer = Framebuffer::new(2, 2).expect("framebuffer");
        framebuffer.pixels_mut().fill(Color::rgb(1, 2, 3));
        let mut small_setup = setup();
        small_setup.max_request_units = 8;
        let server_thread = thread::spawn(move || {
            for expected_y in 0..2 {
                let mut header = [0; 24];
                server.read_exact(&mut header).expect("PutImage header");
                assert_eq!(u16::from_le_bytes([header[2], header[3]]), 8);
                assert_eq!(u16::from_le_bytes([header[14], header[15]]), 1);
                assert_eq!(i16::from_le_bytes([header[18], header[19]]), expected_y);
                let mut data = [0; 8];
                server.read_exact(&mut data).expect("PutImage row");
            }
        });
        present(
            &mut client,
            7,
            8,
            small_setup,
            &framebuffer,
            &[Rect::new(0, 0, 2, 2)],
        )
        .expect("present bounded strips");
        server_thread.join().expect("server thread");
    }
}
