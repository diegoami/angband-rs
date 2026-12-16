//! Small, dependency-free JSON representation used by the reference loaders.
//!
//! Object order and number spelling are retained so diagnostics follow the
//! oracle's files and large 64-bit integers never pass through a float.

use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn parse(input: &str) -> Result<Self, JsonError> {
        Parser::new(input).parse()
    }

    pub fn to_compact_string(&self) -> String {
        let mut output = String::new();
        self.write_compact(&mut output);
        output
    }

    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(fields) => fields.iter().find(|(name, _)| name == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Self)]> {
        match self {
            Self::Object(fields) => Some(fields),
            _ => None,
        }
    }

    fn write_compact(&self, output: &mut String) {
        match self {
            Self::Null => output.push_str("null"),
            Self::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
            Self::Number(value) => output.push_str(value),
            Self::String(value) => write_string(value, output),
            Self::Array(values) => {
                output.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    value.write_compact(output);
                }
                output.push(']');
            }
            Self::Object(fields) => {
                output.push('{');
                for (index, (name, value)) in fields.iter().enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    write_string(name, output);
                    output.push(':');
                    value.write_compact(output);
                }
                output.push('}');
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "byte {}: {}", self.offset, self.message)
    }
}

impl Error for JsonError {}

struct Parser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            offset: 0,
        }
    }

    fn parse(mut self) -> Result<JsonValue, JsonError> {
        self.whitespace();
        let value = self.value(0)?;
        self.whitespace();
        if self.offset != self.bytes.len() {
            return self.error("trailing content after the JSON value");
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        if depth > 512 {
            return self.error("JSON nesting exceeds 512 levels");
        }
        match self.peek() {
            Some(b'n') => {
                self.literal(b"null")?;
                Ok(JsonValue::Null)
            }
            Some(b't') => {
                self.literal(b"true")?;
                Ok(JsonValue::Bool(true))
            }
            Some(b'f') => {
                self.literal(b"false")?;
                Ok(JsonValue::Bool(false))
            }
            Some(b'"') => self.string().map(JsonValue::String),
            Some(b'[') => self.array(depth + 1),
            Some(b'{') => self.object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.number().map(JsonValue::Number),
            Some(_) => self.error("expected a JSON value"),
            None => self.error("expected a JSON value, found end of input"),
        }
    }

    fn array(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.offset += 1;
        self.whitespace();
        let mut values = Vec::new();
        if self.consume(b']') {
            return Ok(JsonValue::Array(values));
        }
        loop {
            values.push(self.value(depth)?);
            self.whitespace();
            if self.consume(b']') {
                return Ok(JsonValue::Array(values));
            }
            self.expect(b',')?;
            self.whitespace();
        }
    }

    fn object(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.offset += 1;
        self.whitespace();
        let mut fields: Vec<(String, JsonValue)> = Vec::new();
        if self.consume(b'}') {
            return Ok(JsonValue::Object(fields));
        }
        loop {
            if self.peek() != Some(b'"') {
                return self.error("expected a quoted object field name");
            }
            let name = self.string()?;
            if fields.iter().any(|(existing, _)| existing == &name) {
                return self.error(format!("duplicate object field {name:?}"));
            }
            self.whitespace();
            self.expect(b':')?;
            self.whitespace();
            fields.push((name, self.value(depth)?));
            self.whitespace();
            if self.consume(b'}') {
                return Ok(JsonValue::Object(fields));
            }
            self.expect(b',')?;
            self.whitespace();
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.expect(b'"')?;
        let mut output = String::new();
        let mut run_start = self.offset;
        loop {
            let Some(byte) = self.peek() else {
                return self.error("unterminated string");
            };
            match byte {
                b'"' => {
                    self.push_utf8_run(run_start, self.offset, &mut output)?;
                    self.offset += 1;
                    return Ok(output);
                }
                b'\\' => {
                    self.push_utf8_run(run_start, self.offset, &mut output)?;
                    self.offset += 1;
                    self.escape(&mut output)?;
                    run_start = self.offset;
                }
                0x00..=0x1f => return self.error("unescaped control byte in string"),
                0x20..=0x7f => self.offset += 1,
                _ => {
                    let tail = &self.input[self.offset..];
                    let Some(character) = tail.chars().next() else {
                        return self.error("invalid UTF-8 in string");
                    };
                    self.offset += character.len_utf8();
                }
            }
        }
    }

    fn push_utf8_run(
        &self,
        start: usize,
        end: usize,
        output: &mut String,
    ) -> Result<(), JsonError> {
        // The complete input is &str and all boundaries above are character
        // boundaries, so this conversion cannot fail.
        output.push_str(&self.input[start..end]);
        Ok(())
    }

    fn escape(&mut self, output: &mut String) -> Result<(), JsonError> {
        let Some(byte) = self.peek() else {
            return self.error("unterminated escape sequence");
        };
        self.offset += 1;
        match byte {
            b'"' => output.push('"'),
            b'\\' => output.push('\\'),
            b'/' => output.push('/'),
            b'b' => output.push('\u{0008}'),
            b'f' => output.push('\u{000c}'),
            b'n' => output.push('\n'),
            b'r' => output.push('\r'),
            b't' => output.push('\t'),
            b'u' => {
                let first = self.hex_quad()?;
                let scalar = if (0xd800..=0xdbff).contains(&first) {
                    if !self.consume(b'\\') || !self.consume(b'u') {
                        return self.error("high surrogate is not followed by a low surrogate");
                    }
                    let second = self.hex_quad()?;
                    if !(0xdc00..=0xdfff).contains(&second) {
                        return self.error("invalid low surrogate");
                    }
                    0x10000 + (((first - 0xd800) as u32) << 10) + (second - 0xdc00) as u32
                } else if (0xdc00..=0xdfff).contains(&first) {
                    return self.error("low surrogate without a high surrogate");
                } else {
                    first as u32
                };
                let Some(character) = char::from_u32(scalar) else {
                    return self.error("invalid Unicode scalar");
                };
                output.push(character);
            }
            _ => return self.error("unknown string escape"),
        }
        Ok(())
    }

    fn hex_quad(&mut self) -> Result<u16, JsonError> {
        if self.offset + 4 > self.bytes.len() {
            return self.error("short Unicode escape");
        }
        let mut value = 0u16;
        for _ in 0..4 {
            let digit = match self.bytes[self.offset] {
                b'0'..=b'9' => (self.bytes[self.offset] - b'0') as u16,
                b'a'..=b'f' => (self.bytes[self.offset] - b'a' + 10) as u16,
                b'A'..=b'F' => (self.bytes[self.offset] - b'A' + 10) as u16,
                _ => return self.error("non-hex digit in Unicode escape"),
            };
            self.offset += 1;
            value = (value << 4) | digit;
        }
        Ok(value)
    }

    fn number(&mut self) -> Result<String, JsonError> {
        let start = self.offset;
        self.consume(b'-');
        match self.peek() {
            Some(b'0') => {
                self.offset += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return self.error("leading zero in number");
                }
            }
            Some(b'1'..=b'9') => {
                self.offset += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.offset += 1;
                }
            }
            _ => return self.error("expected an integer part"),
        }
        if self.consume(b'.') {
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return self.error("expected digits after decimal point");
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.offset += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.offset += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.offset += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return self.error("expected exponent digits");
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.offset += 1;
            }
        }
        Ok(self.input[start..self.offset].to_owned())
    }

    fn literal(&mut self, literal: &[u8]) -> Result<(), JsonError> {
        if self.bytes.get(self.offset..self.offset + literal.len()) == Some(literal) {
            self.offset += literal.len();
            Ok(())
        } else {
            self.error("invalid JSON literal")
        }
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.offset += 1;
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), JsonError> {
        if self.consume(expected) {
            Ok(())
        } else {
            self.error(format!("expected {:?}", expected as char))
        }
    }

    fn consume(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.offset += 1;
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.offset).copied()
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, JsonError> {
        Err(JsonError {
            offset: self.offset,
            message: message.into(),
        })
    }
}

fn write_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\u{0000}'..='\u{001f}' => {
                use std::fmt::Write;
                write!(output, "\\u{:04x}", character as u32)
                    .expect("writing to String cannot fail");
            }
            _ => output.push(character),
        }
    }
    output.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_json_kind_without_losing_integer_precision() {
        let source = r#"{"n":18446744073709551615,"a":[null,true,false,-0.25e+10],"s":"A\u00df\ud834\udd1e\n"}"#;
        let value = JsonValue::parse(source).unwrap();
        assert_eq!(value.get("n").unwrap().as_str(), None);
        assert_eq!(JsonValue::parse(&value.to_compact_string()).unwrap(), value);
    }

    #[test]
    fn rejects_malformed_and_ambiguous_documents() {
        for source in [
            "",
            "01",
            "1.",
            "[1,]",
            "{\"a\":1,}",
            "{\"a\":1,\"a\":2}",
            "\"\\ud800\"",
            "\"\\udc00\"",
            "true false",
            "\"\n\"",
        ] {
            assert!(JsonValue::parse(source).is_err(), "accepted {source:?}");
        }
    }

    #[test]
    fn accepts_the_empty_containers_and_all_escapes() {
        let value = JsonValue::parse(r#"{"empty":[],"object":{},"s":"\"\\\/\b\f\n\r\t"}"#).unwrap();
        assert_eq!(JsonValue::parse(&value.to_compact_string()).unwrap(), value);
    }
}
