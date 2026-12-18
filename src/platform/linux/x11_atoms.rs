// SPDX-License-Identifier: Apache-2.0
//! Bounded X11 atom-property request encoding.

use std::os::unix::net::UnixStream;

use crate::error::{Error, Result};
use crate::platform::clipboard::MAX_CLIPBOARD_BYTES;

use super::x11_wire;

/// Replaces a window property using byte, 16-bit, or 32-bit property elements.
pub fn change_property(
    stream: &mut UnixStream,
    window: u32,
    property: u32,
    property_type: u32,
    format: u8,
    data: &[u8],
) -> Result<()> {
    if data.len() > MAX_CLIPBOARD_BYTES {
        return Err(Error::new("X11 property data exceeds the size limit"));
    }
    let bytes_per_item = usize::from(format / 8);
    if !matches!(format, 8 | 16 | 32) || !data.len().is_multiple_of(bytes_per_item) {
        return Err(Error::new("X11 property data has an invalid element size"));
    }
    let padded_len = (data.len() + 3) & !3;
    let words = u16::try_from(6 + padded_len / 4)
        .map_err(|_| Error::new("X11 property data exceeds the request limit"))?;
    let item_count = u32::try_from(data.len() / bytes_per_item)
        .map_err(|_| Error::new("X11 property data is too large"))?;
    let mut request = Vec::with_capacity(24 + padded_len);
    request.extend_from_slice(&[18, 0]);
    request.extend_from_slice(&words.to_le_bytes());
    put_u32(&mut request, window);
    put_u32(&mut request, property);
    put_u32(&mut request, property_type);
    request.extend_from_slice(&[format, 0, 0, 0]);
    put_u32(&mut request, item_count);
    request.extend_from_slice(data);
    request.resize(24 + padded_len, 0);
    x11_wire::send_request(stream, &request)
}

/// Appends a 16-bit little-endian X11 field.
pub fn put_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

/// Appends a 32-bit little-endian X11 field.
pub fn put_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::change_property;
    use std::io::Read;
    use std::os::unix::net::UnixStream;
    use std::thread;

    #[test]
    fn atom_property_length_counts_words_not_bytes() {
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        let server_thread = thread::spawn(move || {
            let mut request = [0; 32];
            server
                .read_exact(&mut request)
                .expect("ChangeProperty request");
            assert_eq!(request[0], 18);
            assert_eq!(u16::from_le_bytes([request[2], request[3]]), 8);
            assert_eq!(u32::from_le_bytes(request[20..24].try_into().unwrap()), 2);
            assert_eq!(&request[24..32], &[1, 0, 0, 0, 2, 0, 0, 0]);
        });
        change_property(&mut client, 9, 10, 4, 32, &[1, 0, 0, 0, 2, 0, 0, 0])
            .expect("encode atom property");
        server_thread.join().expect("server thread");
    }
}
