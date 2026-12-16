//! Version-1 trace digests (`docs/TRACE-CONTRACT.md` §2).
//!
//! The byte operations mirror `08-trace.patch`'s `angband_trace_hash_*`
//! functions. They hash logical fields only: no Rust layout, padding or pointer
//! address is observable. Record-producing milestones supply their fields in
//! the C recipe's order through the tagged methods below.

use crate::diff::Difference;
use std::error::Error;
use std::fmt;
use std::str::FromStr;

pub const FNV1A64_OFFSET: u64 = 14_695_981_039_346_656_037;
pub const FNV1A64_PRIME: u64 = 1_099_511_628_211;
pub const TRACE_VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest(pub u64);

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigestParseError(pub String);

impl fmt::Display for DigestParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for DigestParseError {}

impl FromStr for Digest {
    type Err = DigestParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.len() != 16
            || !input
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(DigestParseError(format!(
                "digest {input:?} is not 16 lowercase hexadecimal digits"
            )));
        }
        u64::from_str_radix(input, 16)
            .map(Self)
            .map_err(|error| DigestParseError(error.to_string()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldEmission {
    pub path: String,
    pub digest: Digest,
}

#[derive(Clone, Debug)]
pub struct TraceHash {
    value: u64,
    audit: Option<Vec<FieldEmission>>,
    path: Vec<String>,
}

impl TraceHash {
    /// Starts with the domain's string tag and the one-byte contract version,
    /// exactly like `angband_trace_hash_init`.
    pub fn new(domain: &str) -> Self {
        let mut hash = Self {
            value: FNV1A64_OFFSET,
            audit: None,
            path: Vec::new(),
        };
        hash.tag(domain);
        hash.u8(TRACE_VERSION);
        hash
    }

    /// Starts an instrumented hash for mutation tests. Enabling the audit does
    /// not alter any encoded byte or the final digest.
    pub fn audited(domain: &str) -> Self {
        let mut hash = Self::new(domain);
        hash.audit = Some(Vec::new());
        hash
    }

    pub fn digest(&self) -> Digest {
        Digest(self.value)
    }

    pub fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.value ^= u64::from(byte);
            self.value = self.value.wrapping_mul(FNV1A64_PRIME);
        }
    }

    /// An untagged string used for a domain or field tag: u32 byte length then
    /// bytes, without a presence marker or terminating NUL.
    pub fn tag(&mut self, tag: &str) {
        self.u32(length_as_u32(tag.len()));
        self.bytes(tag.as_bytes());
    }

    pub fn u8(&mut self, value: u8) {
        self.bytes(&[value]);
    }

    pub fn bool(&mut self, value: bool) {
        self.u8(u8::from(value));
    }

    pub fn u16(&mut self, value: u16) {
        self.bytes(&value.to_le_bytes());
    }

    pub fn i16(&mut self, value: i16) {
        self.u16(value as u16);
    }

    pub fn u32(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }

    pub fn i32(&mut self, value: i32) {
        self.u32(value as u32);
    }

    pub fn u64(&mut self, value: u64) {
        self.bytes(&value.to_le_bytes());
    }

    /// A nullable C string. `None` and `Some("")` deliberately differ.
    pub fn string_bytes(&mut self, value: Option<&[u8]>) {
        match value {
            None => self.u8(0),
            Some(value) => {
                self.u8(1);
                self.u32(length_as_u32(value.len()));
                self.bytes(value);
            }
        }
    }

    pub fn string(&mut self, value: Option<&str>) {
        self.string_bytes(value.map(str::as_bytes));
    }

    pub fn field(&mut self, tag: &str, encode: impl FnOnce(&mut Self)) {
        self.tag(tag);
        if self.audit.is_some() {
            self.path.push(tag.to_owned());
        }
        encode(self);
        if let Some(audit) = &mut self.audit {
            let path = self.path.join(".");
            let digest = Digest(self.value);
            audit.push(FieldEmission { path, digest });
            self.path.pop();
        }
    }

    pub fn field_u8(&mut self, tag: &str, value: u8) {
        self.field(tag, |hash| hash.u8(value));
    }

    pub fn field_bool(&mut self, tag: &str, value: bool) {
        self.field(tag, |hash| hash.bool(value));
    }

    pub fn field_u16(&mut self, tag: &str, value: u16) {
        self.field(tag, |hash| hash.u16(value));
    }

    pub fn field_i16(&mut self, tag: &str, value: i16) {
        self.field(tag, |hash| hash.i16(value));
    }

    pub fn field_u32(&mut self, tag: &str, value: u32) {
        self.field(tag, |hash| hash.u32(value));
    }

    pub fn field_i32(&mut self, tag: &str, value: i32) {
        self.field(tag, |hash| hash.i32(value));
    }

    pub fn field_u64(&mut self, tag: &str, value: u64) {
        self.field(tag, |hash| hash.u64(value));
    }

    pub fn field_string(&mut self, tag: &str, value: Option<&str>) {
        self.field(tag, |hash| hash.string(value));
    }

    pub fn field_string_bytes(&mut self, tag: &str, value: Option<&[u8]>) {
        self.field(tag, |hash| hash.string_bytes(value));
    }

    /// `trace_loc` in the C patch hashes the outer tag, then `x`, then `y`.
    pub fn field_loc(&mut self, tag: &str, x: i32, y: i32) {
        self.field(tag, |hash| {
            hash.field_i32("x", x);
            hash.field_i32("y", y);
        });
    }

    /// A fixed C array has no synthetic length. Each element's C index and value
    /// are tagged; `element_tag` is normally the C field's dotted name.
    pub fn fixed_array<T>(
        &mut self,
        index_tag: &str,
        element_tag: &str,
        values: &[T],
        mut encode: impl FnMut(&mut Self, &str, &T),
    ) {
        for (index, value) in values.iter().enumerate() {
            self.field_u32(index_tag, length_as_u32(index));
            encode(self, element_tag, value);
        }
    }

    pub fn emissions(&self) -> Option<&[FieldEmission]> {
        self.audit.as_deref()
    }
}

/// Find the first changed emitted field. Since emission digests are cumulative,
/// the first changed path is the cause; later paths naturally change as well.
pub fn audit_difference(
    context: &str,
    reference: &[FieldEmission],
    actual: &[FieldEmission],
) -> Option<Difference> {
    for (index, (expected, found)) in reference.iter().zip(actual.iter()).enumerate() {
        if expected == found {
            continue;
        }
        return Some(Difference::new(
            context,
            if expected.path == found.path {
                format!("field {}", expected.path)
            } else {
                format!("field emission {index} path")
            },
            format!("{} ({})", expected.path, expected.digest),
            format!("{} ({})", found.path, found.digest),
        ));
    }
    if reference.len() != actual.len() {
        let index = reference.len().min(actual.len());
        return Some(Difference::new(
            context,
            format!("field emission {index} count"),
            reference
                .get(index)
                .map_or("<missing field>", |field| field.path.as_str()),
            actual
                .get(index)
                .map_or("<missing field>", |field| field.path.as_str()),
        ));
    }
    None
}

fn length_as_u32(length: usize) -> u32 {
    u32::try_from(length).expect("trace contract lengths are C uint32_t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_format_is_fixed_lowercase_hex() {
        assert_eq!(Digest(0x0123456789abcdef).to_string(), "0123456789abcdef");
        assert_eq!(
            "0123456789abcdef".parse::<Digest>().unwrap(),
            Digest(0x0123456789abcdef)
        );
        for invalid in [
            "",
            "0123456789abcde",
            "0123456789abcdeF",
            "g123456789abcdef",
        ] {
            assert!(invalid.parse::<Digest>().is_err(), "accepted {invalid}");
        }
    }

    #[test]
    fn tagged_hash_matches_an_independent_fnv_calculation() {
        let mut bytes = Vec::new();
        for value in ["player/v1", "hit-points"] {
            bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
            bytes.extend_from_slice(value.as_bytes());
            if value == "player/v1" {
                bytes.push(1);
            }
        }
        bytes.extend_from_slice(&(-123_i32).to_le_bytes());
        let mut expected = FNV1A64_OFFSET;
        for byte in bytes {
            expected = (expected ^ u64::from(byte)).wrapping_mul(FNV1A64_PRIME);
        }
        let mut actual = TraceHash::new("player/v1");
        actual.field_i32("hit-points", -123);
        assert_eq!(actual.digest(), Digest(expected));
    }

    #[test]
    fn null_empty_and_signed_widths_are_not_interchangeable() {
        let mut null = TraceHash::new("object/v1");
        null.field_string("note", None);
        let mut empty = TraceHash::new("object/v1");
        empty.field_string("note", Some(""));
        assert_ne!(null.digest(), empty.digest());

        let mut signed = TraceHash::new("object/v1");
        signed.field_i16("pval", -1);
        let mut wide = TraceHash::new("object/v1");
        wide.field_i32("pval", -1);
        assert_ne!(signed.digest(), wide.digest());
    }

    #[test]
    fn changing_one_tagged_field_changes_the_digest_and_names_the_field() {
        let mut reference = TraceHash::audited("player/v1");
        reference.field_loc("grid", 4, 3);
        reference.field_i16("chp", 20);
        let mut changed = TraceHash::audited("player/v1");
        changed.field_loc("grid", 4, 3);
        changed.field_i16("chp", 19);
        assert_ne!(reference.digest(), changed.digest());
        let difference = audit_difference(
            "player",
            reference.emissions().unwrap(),
            changed.emissions().unwrap(),
        )
        .unwrap();
        assert_eq!(difference.field, "field chp");

        let mut unaudited = TraceHash::new("player/v1");
        unaudited.field_loc("grid", 4, 3);
        unaudited.field_i16("chp", 20);
        assert_eq!(unaudited.digest(), reference.digest());
    }
}
