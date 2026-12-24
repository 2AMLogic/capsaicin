//! Pure-`std` RFC 8259 JSON parser and writer for `capsaicin-wasm`.
//!
//! Keeps `capsaicin-wasm` completely free of external crate dependencies while
//! speaking structured JSON over `stdin` and `stdout`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut parser = Parser {
            bytes: input.as_bytes(),
            pos: 0,
        };
        parser.skip_ws();
        let value = parser.parse_value(0)?;
        parser.skip_ws();
        if parser.pos != parser.bytes.len() {
            return Err(format!("trailing JSON bytes at offset {}", parser.pos));
        }
        Ok(value)
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        self.as_object()?.get(key)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        match self.get(key)? {
            Self::Number(v) if v.is_finite() => Some(*v),
            _ => None,
        }
    }

    pub fn get_usize(&self, key: &str) -> Option<usize> {
        let v = self.get_f64(key)?;
        if v >= 0.0 && v <= (usize::MAX as f64) {
            Some(v.round() as usize)
        } else {
            None
        }
    }

    pub fn get_u64(&self, key: &str) -> Option<u64> {
        let v = self.get_f64(key)?;
        if v >= 0.0 && v <= (u64::MAX as f64) {
            Some(v.round() as u64)
        } else {
            None
        }
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        match self.get(key)? {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn expect_literal(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(format!("invalid JSON literal at offset {}", self.pos))
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, String> {
        if depth > 64 {
            return Err("JSON nesting depth exceeded".to_owned());
        }
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                self.expect_literal(b"null")?;
                Ok(JsonValue::Null)
            }
            Some(b't') => {
                self.expect_literal(b"true")?;
                Ok(JsonValue::Bool(true))
            }
            Some(b'f') => {
                self.expect_literal(b"false")?;
                Ok(JsonValue::Bool(false))
            }
            Some(b'"') => self.parse_string().map(JsonValue::Str),
            Some(b'[') => self.parse_array(depth + 1).map(JsonValue::Array),
            Some(b'{') => self.parse_object(depth + 1).map(JsonValue::Object),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(JsonValue::Number),
            Some(ch) => Err(format!("unexpected byte 0x{ch:02x} at offset {}", self.pos)),
            None => Err("unexpected end of JSON input".to_owned()),
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("truncated \\uXXXX escape in JSON string".to_owned());
        }
        let mut val = 0u16;
        for i in 0..4 {
            let b = self.bytes[self.pos + i];
            let digit = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => return Err(format!("invalid hex escape at offset {}", self.pos + i)),
            };
            val = (val << 4) | u16::from(digit);
        }
        self.pos += 4;
        Ok(val)
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1; // opening quote
        let mut out = String::new();
        while let Some(b) = self.peek() {
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(esc) = self.peek() else {
                        return Err("unterminated escape in JSON string".to_owned());
                    };
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&hi) {
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return Err("unpaired UTF-16 high surrogate".to_owned());
                                }
                                self.pos += 2;
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err("invalid UTF-16 low surrogate".to_owned());
                                }
                                let code = 0x10000
                                    + (((u32::from(hi) - 0xD800) << 10) | (u32::from(lo) - 0xDC00));
                                let ch = char::from_u32(code)
                                    .ok_or_else(|| "invalid surrogate scalar".to_owned())?;
                                out.push(ch);
                            } else {
                                let ch = char::from_u32(u32::from(hi))
                                    .ok_or_else(|| "invalid unicode scalar".to_owned())?;
                                out.push(ch);
                            }
                        }
                        _ => return Err(format!("invalid string escape \\{}", esc as char)),
                    }
                }
                0x00..=0x1f => {
                    return Err(format!("unescaped control byte 0x{b:02x} in JSON string"));
                }
                _ => {
                    // Re-slice a valid UTF-8 chunk starting at self.pos - 1.
                    let start = self.pos - 1;
                    while self.pos < self.bytes.len() {
                        let next = self.bytes[self.pos];
                        if next == b'"' || next == b'\\' || next < 0x20 {
                            break;
                        }
                        self.pos += 1;
                    }
                    let chunk = std::str::from_utf8(&self.bytes[start..self.pos])
                        .map_err(|_| format!("invalid UTF-8 in JSON string at {start}"))?;
                    out.push_str(chunk);
                }
            }
        }
        Err("unterminated JSON string".to_owned())
    }

    fn parse_number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(format!("leading zero in JSON number at {start}"));
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(format!("expected digit in JSON number at {start}")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(format!("missing fraction digits at {}", self.pos));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(format!("missing exponent digits at {}", self.pos));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid UTF-8 in JSON number".to_owned())?;
        let val: f64 = text
            .parse()
            .map_err(|_| format!("invalid JSON number {text:?}"))?;
        if !val.is_finite() {
            return Err(format!("JSON number {text:?} overflowed finite range"));
        }
        Ok(val)
    }

    fn parse_array(&mut self, depth: usize) -> Result<Vec<JsonValue>, String> {
        self.pos += 1;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(items);
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(items);
                }
                other => return Err(format!("expected ',' or ']' in array, got {other:?}")),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<BTreeMap<String, JsonValue>, String> {
        self.pos += 1;
        self.skip_ws();
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(map);
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(format!("expected string key at offset {}", self.pos));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at offset {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(map);
                }
                other => return Err(format!("expected ',' or '}}' in object, got {other:?}")),
            }
        }
    }
}

/// Deterministic RFC 8259 JSON serializer that never emits `NaN` or `Infinity`.
pub struct JsonWriter {
    buf: String,
    need_comma: Vec<bool>,
}

impl JsonWriter {
    pub fn new() -> Self {
        Self {
            buf: String::with_capacity(16384),
            need_comma: Vec::new(),
        }
    }

    pub fn finish(self) -> String {
        self.buf
    }

    fn before_item(&mut self) {
        if let Some(need) = self.need_comma.last_mut() {
            if *need {
                self.buf.push(',');
            } else {
                *need = true;
            }
        }
    }

    pub fn begin_obj(&mut self) {
        self.before_item();
        self.buf.push('{');
        self.need_comma.push(false);
    }

    pub fn end_obj(&mut self) {
        self.need_comma.pop();
        self.buf.push('}');
    }

    pub fn begin_arr(&mut self) {
        self.before_item();
        self.buf.push('[');
        self.need_comma.push(false);
    }

    pub fn end_arr(&mut self) {
        self.need_comma.pop();
        self.buf.push(']');
    }

    pub fn key(&mut self, k: &str) {
        self.before_item();
        write_escaped_str(&mut self.buf, k);
        self.buf.push(':');
        if let Some(need) = self.need_comma.last_mut() {
            *need = false;
        }
    }

    pub fn val_str(&mut self, s: &str) {
        self.before_item();
        write_escaped_str(&mut self.buf, s);
    }

    pub fn val_bool(&mut self, b: bool) {
        self.before_item();
        self.buf.push_str(if b { "true" } else { "false" });
    }

    pub fn val_usize(&mut self, n: usize) {
        self.before_item();
        let _ = write!(self.buf, "{n}");
    }

    pub fn val_u64(&mut self, n: u64) {
        self.before_item();
        let _ = write!(self.buf, "{n}");
    }

    pub fn val_i32(&mut self, n: i32) {
        self.before_item();
        let _ = write!(self.buf, "{n}");
    }

    pub fn val_f64(&mut self, v: f64) {
        self.before_item();
        if v.is_finite() {
            let clean = if v == 0.0 { 0.0 } else { v };
            let _ = write!(self.buf, "{clean}");
        } else {
            self.buf.push_str("null");
        }
    }

    pub fn val_opt_f64(&mut self, v: Option<f64>) {
        match v {
            Some(x) if x.is_finite() => self.val_f64(x),
            _ => {
                self.before_item();
                self.buf.push_str("null");
            }
        }
    }

    pub fn field_str(&mut self, k: &str, v: &str) {
        self.key(k);
        self.val_str(v);
    }

    pub fn field_opt_str(&mut self, k: &str, v: Option<&str>) {
        self.key(k);
        match v {
            Some(s) => self.val_str(s),
            None => {
                self.before_item();
                self.buf.push_str("null");
            }
        }
    }

    pub fn field_bool(&mut self, k: &str, v: bool) {
        self.key(k);
        self.val_bool(v);
    }

    pub fn field_usize(&mut self, k: &str, v: usize) {
        self.key(k);
        self.val_usize(v);
    }

    pub fn field_i32(&mut self, k: &str, v: i32) {
        self.key(k);
        self.val_i32(v);
    }

    pub fn field_f64(&mut self, k: &str, v: f64) {
        self.key(k);
        self.val_f64(v);
    }

    pub fn field_opt_f64(&mut self, k: &str, v: Option<f64>) {
        self.key(k);
        self.val_opt_f64(v);
    }
}

fn write_escaped_str(buf: &mut String, s: &str) {
    buf.push('"');
    for ch in s.chars() {
        match ch {
            '"' => buf.push_str("\\\""),
            '\\' => buf.push_str("\\\\"),
            '\u{0008}' => buf.push_str("\\b"),
            '\u{000c}' => buf.push_str("\\f"),
            '\n' => buf.push_str("\\n"),
            '\r' => buf.push_str("\\r"),
            '\t' => buf.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(buf, "\\u{:04x}", c as u32);
            }
            c => buf.push(c),
        }
    }
    buf.push('"');
}
