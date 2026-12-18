// SPDX-License-Identifier: Apache-2.0
//! Minimal X11 setup handshake and bounded request/reply helpers.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use crate::error::{Error, Result};

/// Root-screen details returned during the X11 setup handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetupInfo {
    /// Root window resource ID.
    pub root_window: u32,
    /// First resource ID available to this client.
    pub resource_id_base: u32,
    /// Resource ID bits available to this client.
    pub resource_id_mask: u32,
    /// Screen width in physical pixels.
    pub width_pixels: u16,
    /// Screen height in physical pixels.
    pub height_pixels: u16,
    /// Screen width in millimeters, when known.
    pub width_millimeters: u16,
    /// Screen height in millimeters, when known.
    pub height_millimeters: u16,
}

/// Performs the X11 client setup handshake using the supplied authorization.
pub fn setup(stream: &mut UnixStream, authorization: Option<(&[u8], &[u8])>) -> Result<SetupInfo> {
    let (auth_name, auth_data) = authorization.unwrap_or((&[], &[]));
    let auth_name_len = u16::try_from(auth_name.len())
        .map_err(|_| Error::new("X11 authorization name is too long"))?;
    let auth_data_len = u16::try_from(auth_data.len())
        .map_err(|_| Error::new("X11 authorization data is too long"))?;
    let mut request = vec![b'l', 0, 11, 0, 0, 0];
    request.extend_from_slice(&auth_name_len.to_le_bytes());
    request.extend_from_slice(&auth_data_len.to_le_bytes());
    request.extend_from_slice(&[0, 0]);
    request.extend_from_slice(auth_name);
    pad_to_four(&mut request);
    request.extend_from_slice(auth_data);
    pad_to_four(&mut request);
    stream
        .write_all(&request)
        .map_err(|error| Error::from(error).context("could not start the X11 connection"))?;

    let mut header = [0_u8; 8];
    stream
        .read_exact(&mut header)
        .map_err(|error| Error::from(error).context("the X11 server did not complete setup"))?;
    let body_len = usize::from(u16::from_le_bytes([header[6], header[7]])) * 4;
    if body_len > 1_048_576 {
        return Err(Error::new("the X11 setup reply exceeds the size limit"));
    }
    let mut body = vec![0; body_len];
    stream
        .read_exact(&mut body)
        .map_err(|error| Error::from(error).context("the X11 setup reply was incomplete"))?;
    if header[0] != 1 {
        let reason_len = usize::from(header[1]).min(body.len());
        let reason = String::from_utf8_lossy(&body[..reason_len]);
        return Err(Error::new(format!(
            "the X11 server rejected the connection: {reason}"
        )));
    }
    parse_setup(&header, &body)
}

/// Sends one already encoded X11 request.
pub fn send_request(stream: &mut UnixStream, request: &[u8]) -> Result<()> {
    stream
        .write_all(request)
        .map_err(|error| Error::from(error).context("could not communicate with the X11 server"))
}

/// Requests an atom ID and waits for its fixed-size reply.
pub fn intern_atom(stream: &mut UnixStream, name: &str) -> Result<u32> {
    let name_len =
        u16::try_from(name.len()).map_err(|_| Error::new("X11 atom name is too long"))?;
    let padded_len = (name.len() + 3) & !3;
    let request_len = 2 + padded_len / 4;
    let request_len =
        u16::try_from(request_len).map_err(|_| Error::new("X11 atom name is too long"))?;
    let mut request = Vec::with_capacity(8 + padded_len);
    request.extend_from_slice(&[16, 0]);
    request.extend_from_slice(&request_len.to_le_bytes());
    request.extend_from_slice(&name_len.to_le_bytes());
    request.extend_from_slice(&[0, 0]);
    request.extend_from_slice(name.as_bytes());
    pad_to_four(&mut request);
    send_request(stream, &request)?;
    let mut reply = [0_u8; 32];
    stream
        .read_exact(&mut reply)
        .map_err(|error| Error::from(error).context("the X11 server did not return an atom"))?;
    if reply[0] != 1 {
        return Err(Error::new("the X11 server returned an invalid atom reply"));
    }
    Ok(u32::from_le_bytes([
        reply[8], reply[9], reply[10], reply[11],
    ]))
}

fn parse_setup(header: &[u8; 8], body: &[u8]) -> Result<SetupInfo> {
    if body.len() < 32 {
        return Err(Error::new("the X11 setup reply is too short"));
    }
    let resource_id_base = read_u32(body, 4)?;
    let resource_id_mask = read_u32(body, 8)?;
    let vendor_len = usize::from(u16::from_le_bytes([body[16], body[17]]));
    let format_count = usize::from(body[21]);
    let screen_count = usize::from(body[20]);
    if screen_count == 0 {
        return Err(Error::new("the X11 server did not provide a screen"));
    }
    let screen_offset = 32 + ((vendor_len + 3) & !3) + format_count * 8;
    let screen = body
        .get(screen_offset..screen_offset + 40)
        .ok_or_else(|| Error::new("the X11 screen description is incomplete"))?;
    let _ = header;
    Ok(SetupInfo {
        root_window: read_u32(screen, 0)?,
        resource_id_base,
        resource_id_mask,
        width_pixels: read_u16(screen, 20)?,
        height_pixels: read_u16(screen, 22)?,
        width_millimeters: read_u16(screen, 24)?,
        height_millimeters: read_u16(screen, 26)?,
    })
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let value = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| Error::new("the X11 server returned a truncated field"))?;
    Ok(u16::from_le_bytes([value[0], value[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let value = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| Error::new("the X11 server returned a truncated field"))?;
    Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
}

fn pad_to_four(bytes: &mut Vec<u8>) {
    while !bytes.len().is_multiple_of(4) {
        bytes.push(0);
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_setup, setup, SetupInfo};
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::thread;

    #[test]
    fn parses_root_screen_details() {
        let mut body = vec![0; 32 + 40];
        body[4..8].copy_from_slice(&0x200000_u32.to_le_bytes());
        body[8..12].copy_from_slice(&0x1fffff_u32.to_le_bytes());
        body[20] = 1;
        let screen = &mut body[32..72];
        screen[0..4].copy_from_slice(&0x42_u32.to_le_bytes());
        screen[20..22].copy_from_slice(&1920_u16.to_le_bytes());
        screen[22..24].copy_from_slice(&1080_u16.to_le_bytes());
        screen[24..26].copy_from_slice(&510_u16.to_le_bytes());
        screen[26..28].copy_from_slice(&287_u16.to_le_bytes());
        assert_eq!(
            parse_setup(&[1, 0, 11, 0, 0, 0, 0, 0], &body).expect("valid setup"),
            SetupInfo {
                root_window: 0x42,
                resource_id_base: 0x200000,
                resource_id_mask: 0x1fffff,
                width_pixels: 1920,
                height_pixels: 1080,
                width_millimeters: 510,
                height_millimeters: 287,
            }
        );
    }

    #[test]
    fn setup_sends_complete_protocol_header_and_reads_server_response() {
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        let server_thread = thread::spawn(move || {
            let mut request = [0; 12];
            server.read_exact(&mut request).expect("setup request");
            assert_eq!(&request[..6], &[b'l', 0, 11, 0, 0, 0]);
            assert_eq!(&request[6..], &[0; 6]);

            let mut body = vec![0; 72];
            body[4..8].copy_from_slice(&0x200000_u32.to_le_bytes());
            body[8..12].copy_from_slice(&0x1fffff_u32.to_le_bytes());
            body[20] = 1;
            body[32..36].copy_from_slice(&0x42_u32.to_le_bytes());
            body[52..54].copy_from_slice(&1920_u16.to_le_bytes());
            body[54..56].copy_from_slice(&1080_u16.to_le_bytes());
            body[56..58].copy_from_slice(&510_u16.to_le_bytes());
            body[58..60].copy_from_slice(&287_u16.to_le_bytes());
            server
                .write_all(&[1, 0, 11, 0, 0, 0, 18, 0])
                .expect("setup response header");
            server.write_all(&body).expect("setup response body");
        });
        let info = setup(&mut client, None).expect("successful setup");
        server_thread.join().expect("server thread");
        assert_eq!(info.root_window, 0x42);
        assert_eq!(info.width_pixels, 1920);
    }
}
