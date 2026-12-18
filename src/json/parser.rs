// SPDX-License-Identifier: Apache-2.0
//! Recursive-descent JSON parser with depth and size limits.

use super::value::Value;
use crate::error::{Error, Result};

pub const MAX_JSON_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_DEPTH: usize = 64;

#[derive(Debug)]
pub struct Parser {
    bytes: Vec<u8>,
    offset: usize,
}

impl Parser {
    pub fn new(input: &str) -> Result<Self> {
        if input.len() > MAX_JSON_BYTES {
            return Err(Error::new("JSON input exceeds the size limit"));
        }
        Ok(Self {
            bytes: input.as_bytes().to_vec(),
            offset: 0,
        })
    }
    pub fn parse(&mut self) -> Result<Value> {
        let value = self.parse_value(0)?;
        self.skip_space();
        if self.offset != self.bytes.len() {
            return Err(Error::new("unexpected data after JSON value"));
        }
        Ok(value)
    }
    fn parse_value(&mut self, depth: usize) -> Result<Value> {
        if depth > MAX_DEPTH {
            return Err(Error::new("JSON nesting exceeds the depth limit"));
        }
        self.skip_space();
        match self.peek() {
            Some(b'n') => {
                self.literal(b"null")?;
                Ok(Value::Null)
            }
            Some(b't') => {
                self.literal(b"true")?;
                Ok(Value::Bool(true))
            }
            Some(b'f') => {
                self.literal(b"false")?;
                Ok(Value::Bool(false))
            }
            Some(b'"') => Ok(Value::String(self.parse_string()?)),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            _ => Err(Error::new("invalid JSON value")),
        }
    }
    fn parse_array(&mut self, depth: usize) -> Result<Value> {
        self.expect(b'[')?;
        let mut array = Vec::new();
        self.skip_space();
        if self.take_if(b']') {
            return Ok(Value::Array(array));
        }
        loop {
            if array.len() >= 1_000_000 {
                return Err(Error::new("JSON array exceeds the element limit"));
            }
            array.push(self.parse_value(depth)?);
            self.skip_space();
            if self.take_if(b']') {
                break;
            }
            self.expect(b',')?;
        }
        Ok(Value::Array(array))
    }
    fn parse_object(&mut self, depth: usize) -> Result<Value> {
        self.expect(b'{')?;
        let mut object = std::collections::BTreeMap::new();
        self.skip_space();
        if self.take_if(b'}') {
            return Ok(Value::Object(object));
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(Error::new("JSON object key must be a string"));
            }
            let key = self.parse_string()?;
            self.skip_space();
            self.expect(b':')?;
            let value = self.parse_value(depth)?;
            object.insert(key, value);
            self.skip_space();
            if self.take_if(b'}') {
                break;
            }
            self.expect(b',')?;
        }
        Ok(Value::Object(object))
    }
    fn parse_number(&mut self) -> Result<Value> {
        let start = self.offset;
        let _ = self.take_if(b'-');
        let integer_start = self.offset;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.offset += 1;
        }
        if self.offset == integer_start {
            return Err(Error::new("invalid JSON number"));
        }
        if self.take_if(b'.') {
            let fraction_start = self.offset;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.offset += 1;
            }
            if self.offset == fraction_start {
                return Err(Error::new("invalid JSON fraction"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.offset += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.offset += 1;
            }
            let exponent_start = self.offset;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.offset += 1;
            }
            if self.offset == exponent_start {
                return Err(Error::new("invalid JSON exponent"));
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.offset])
            .map_err(|_| Error::new("invalid JSON number"))?;
        let number = text
            .parse::<f64>()
            .map_err(|_| Error::new("invalid JSON number"))?;
        if !number.is_finite() {
            return Err(Error::new("JSON number is outside the supported range"));
        }
        Ok(Value::Number(number))
    }
    fn parse_string(&mut self) -> Result<String> {
        self.expect(b'"')?;
        let mut output = String::new();
        while let Some(byte) = self.peek() {
            self.offset += 1;
            match byte {
                b'"' => return Ok(output),
                b'\\' => {
                    let escape = self
                        .peek()
                        .ok_or_else(|| Error::new("unterminated JSON string"))?;
                    self.offset += 1;
                    match escape {
                        b'"' => output.push('"'),
                        b'\\' => output.push('\\'),
                        b'/' => output.push('/'),
                        b'b' => output.push('\u{0008}'),
                        b'f' => output.push('\u{000c}'),
                        b'n' => output.push('\n'),
                        b'r' => output.push('\r'),
                        b't' => output.push('\t'),
                        b'u' => {
                            let code = self.parse_hex_quad()?;
                            if let Some(character) = char::from_u32(code) {
                                output.push(character);
                            } else {
                                return Err(Error::new("invalid JSON Unicode escape"));
                            }
                        }
                        _ => return Err(Error::new("invalid JSON string escape")),
                    }
                }
                0x00..=0x1f => return Err(Error::new("control character in JSON string")),
                _ => {
                    let remaining = &self.bytes[self.offset - 1..];
                    let character = std::str::from_utf8(remaining)
                        .ok()
                        .and_then(|text| text.chars().next())
                        .ok_or_else(|| Error::new("invalid UTF-8 in JSON"))?;
                    self.offset += character.len_utf8().saturating_sub(1);
                    output.push(character);
                }
            }
        }
        Err(Error::new("unterminated JSON string"))
    }
    fn parse_hex_quad(&mut self) -> Result<u32> {
        let mut value = 0_u32;
        for _ in 0..4 {
            let byte = self
                .peek()
                .ok_or_else(|| Error::new("incomplete JSON Unicode escape"))?;
            self.offset += 1;
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a') + 10,
                b'A'..=b'F' => u32::from(byte - b'A') + 10,
                _ => return Err(Error::new("invalid JSON Unicode escape")),
            };
            value = (value << 4) | digit;
        }
        Ok(value)
    }
    fn literal(&mut self, literal: &[u8]) -> Result<()> {
        if self.bytes.get(self.offset..self.offset + literal.len()) != Some(literal) {
            return Err(Error::new("invalid JSON literal"));
        }
        self.offset += literal.len();
        Ok(())
    }
    fn expect(&mut self, byte: u8) -> Result<()> {
        if self.take_if(byte) {
            Ok(())
        } else {
            Err(Error::new("invalid JSON syntax"))
        }
    }
    fn take_if(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.offset += 1;
            true
        } else {
            false
        }
    }
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.offset).copied()
    }
    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.offset += 1;
        }
    }
}

pub fn parse(input: &str) -> Result<Value> {
    Parser::new(input)?.parse()
}
