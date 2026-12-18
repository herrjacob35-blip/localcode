// SPDX-License-Identifier: Apache-2.0
//! Bounded reader for MIT-MAGIC-COOKIE-1 records in Xauthority files.

use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;

use crate::error::{Error, Result};

const MAX_AUTH_FILE_BYTES: u64 = 1_048_576;
const MIT_MAGIC_COOKIE: &[u8] = b"MIT-MAGIC-COOKIE-1";
const FAMILY_WILD: u16 = 65_535;
const FAMILY_LOCAL: u16 = 256;

/// Finds the local X server cookie, if an authority file provides one.
pub fn authorization(display: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
    let display_number = display
        .strip_prefix("unix:")
        .or_else(|| display.strip_prefix(':'))
        .ok_or_else(|| Error::new("only local X11 display names are supported"))?
        .split('.')
        .next()
        .unwrap_or_default();
    if display_number.is_empty()
        || display_number.len() > 10
        || !display_number.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(Error::new("the X11 display number is invalid"));
    }

    let path = authority_path();
    let metadata = match fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(Error::from(error).context("could not inspect X11 authorization data"))
        }
    };
    if metadata.len() > MAX_AUTH_FILE_BYTES {
        return Err(Error::new(
            "the X11 authorization file exceeds the size limit",
        ));
    }
    let file = File::open(&path)
        .map_err(|error| Error::from(error).context("could not read X11 authorization data"))?;
    let mut bytes = Vec::new();
    file.take(MAX_AUTH_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| Error::from(error).context("could not read X11 authorization data"))?;
    if bytes.len() as u64 > MAX_AUTH_FILE_BYTES {
        return Err(Error::new(
            "the X11 authorization file exceeds the size limit",
        ));
    }
    parse_records(&bytes, display_number)
}

fn authority_path() -> PathBuf {
    env::var_os("XAUTHORITY")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".Xauthority")))
        .unwrap_or_else(|| PathBuf::from(".Xauthority"))
}

fn parse_records(bytes: &[u8], display_number: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
    let mut cursor = 0;
    while cursor < bytes.len() {
        let family = take_u16(bytes, &mut cursor)
            .ok_or_else(|| Error::new("the X11 authorization file is malformed"))?;
        let address = take_field(bytes, &mut cursor)
            .ok_or_else(|| Error::new("the X11 authorization file is malformed"))?;
        let number = take_field(bytes, &mut cursor)
            .ok_or_else(|| Error::new("the X11 authorization file is malformed"))?;
        let name = take_field(bytes, &mut cursor)
            .ok_or_else(|| Error::new("the X11 authorization file is malformed"))?;
        let data = take_field(bytes, &mut cursor)
            .ok_or_else(|| Error::new("the X11 authorization file is malformed"))?;

        if (family == FAMILY_WILD || family == FAMILY_LOCAL)
            && number == display_number.as_bytes()
            && name == MIT_MAGIC_COOKIE
        {
            return Ok(Some((name.to_vec(), data.to_vec())));
        }
        let _ = address;
    }
    Ok(None)
}

fn take_u16(bytes: &[u8], cursor: &mut usize) -> Option<u16> {
    let value = bytes.get(*cursor..cursor.checked_add(2)?)?;
    *cursor += 2;
    Some(u16::from_be_bytes([value[0], value[1]]))
}

fn take_field<'a>(bytes: &'a [u8], cursor: &mut usize) -> Option<&'a [u8]> {
    let length = usize::from(take_u16(bytes, cursor)?);
    let end = cursor.checked_add(length)?;
    let field = bytes.get(*cursor..end)?;
    *cursor = end;
    Some(field)
}

#[cfg(test)]
mod tests {
    use super::{parse_records, FAMILY_LOCAL, MIT_MAGIC_COOKIE};

    fn append_field(record: &mut Vec<u8>, value: &[u8]) {
        record.extend_from_slice(&(value.len() as u16).to_be_bytes());
        record.extend_from_slice(value);
    }

    #[test]
    fn selects_matching_cookie_by_display() {
        let mut bytes = FAMILY_LOCAL.to_be_bytes().to_vec();
        append_field(&mut bytes, b"host");
        append_field(&mut bytes, b"0");
        append_field(&mut bytes, MIT_MAGIC_COOKIE);
        append_field(&mut bytes, b"secret-cookie");
        assert_eq!(
            parse_records(&bytes, "0").expect("valid record"),
            Some((MIT_MAGIC_COOKIE.to_vec(), b"secret-cookie".to_vec()))
        );
        assert_eq!(parse_records(&bytes, "1").expect("valid record"), None);
    }

    #[test]
    fn rejects_truncated_records() {
        assert!(parse_records(&[0, 1, 0], "0").is_err());
    }
}
