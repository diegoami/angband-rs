//! Structural reader for the pinned `SaveVNLA` container.
//!
//! This validates committed reference containers and localizes differences. It
//! is not M9's game loader and does not claim C-compatible loading or continued
//! play. In particular, standalone integrity checks are deliberately separate
//! from upstream's more permissive read behavior.

use crate::diff::Difference;
use crate::error::{ParityError, Result};
use crate::reference::read_bytes;
use std::path::Path;

const MAGIC: &[u8; 8] = b"SaveVNLA";
const HEADER_SIZE: usize = 28;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveBlock {
    pub name: String,
    pub version: u32,
    pub checksum: u32,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFile {
    pub blocks: Vec<SaveBlock>,
}

impl SaveFile {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.get(..8) != Some(MAGIC) {
            return Err(ParityError::new("save does not start with SaveVNLA"));
        }
        let mut offset = 8usize;
        let mut blocks = Vec::new();
        while offset < bytes.len() {
            let header = bytes.get(offset..offset + HEADER_SIZE).ok_or_else(|| {
                ParityError::new(format!("truncated save block header at byte {offset}"))
            })?;
            let name = parse_name(&header[..16])?;
            let version = read_u32(&header[16..20]);
            let size = read_u32(&header[20..24]) as usize;
            let checksum = read_u32(&header[24..28]);
            let payload_start = offset + HEADER_SIZE;
            let payload_end = payload_start
                .checked_add(size)
                .ok_or_else(|| ParityError::new(format!("save block {name:?} size overflows")))?;
            let payload = bytes.get(payload_start..payload_end).ok_or_else(|| {
                ParityError::new(format!(
                    "save block {name:?} declares {size} bytes, but the file is truncated"
                ))
            })?;
            let padding = (4 - size % 4) % 4;
            let padding_bytes = bytes
                .get(payload_end..payload_end + padding)
                .ok_or_else(|| {
                    ParityError::new(format!("save block {name:?} has truncated padding"))
                })?;
            if padding_bytes.iter().any(|&byte| byte != b'x') {
                return Err(ParityError::new(format!(
                    "save block {name:?} has non-`x` padding"
                )));
            }
            let actual_checksum = payload
                .iter()
                .fold(0u32, |sum, &byte| sum.wrapping_add(u32::from(byte)));
            if checksum != actual_checksum {
                return Err(ParityError::new(format!(
                    "save block {name:?} checksum {checksum:#010x}, calculated {actual_checksum:#010x}"
                )));
            }
            blocks.push(SaveBlock {
                name,
                version,
                checksum,
                payload: payload.to_vec(),
            });
            offset = payload_end + padding;
        }
        if blocks.is_empty() {
            return Err(ParityError::new("save contains no blocks"));
        }
        Ok(Self { blocks })
    }

    pub fn load(path: &Path) -> Result<Self> {
        let bytes = read_bytes(path)?;
        Self::parse(&bytes).map_err(|error| ParityError::at(path, error))
    }

    pub fn difference(&self, context: &str, actual: &Self) -> Option<Difference> {
        for (index, (expected, found)) in self.blocks.iter().zip(actual.blocks.iter()).enumerate() {
            let block = format!("block {index} {:?}", expected.name);
            if expected.name != found.name {
                return Some(Difference::new(
                    context,
                    format!("{block} name"),
                    &expected.name,
                    &found.name,
                ));
            }
            if expected.version != found.version {
                return Some(Difference::new(
                    context,
                    format!("{block} version"),
                    expected.version.to_string(),
                    found.version.to_string(),
                ));
            }
            let common = expected.payload.len().min(found.payload.len());
            let offset = expected
                .payload
                .iter()
                .zip(found.payload.iter())
                .position(|(left, right)| left != right)
                .unwrap_or(common);
            if offset != common || expected.payload.len() != found.payload.len() {
                return Some(Difference::new(
                    context,
                    format!("{block} payload byte {offset}"),
                    expected
                        .payload
                        .get(offset)
                        .map_or("<end of block>".to_owned(), |byte| format!("0x{byte:02x}")),
                    found
                        .payload
                        .get(offset)
                        .map_or("<end of block>".to_owned(), |byte| format!("0x{byte:02x}")),
                ));
            }
        }
        if self.blocks.len() != actual.blocks.len() {
            let index = self.blocks.len().min(actual.blocks.len());
            return Some(Difference::new(
                context,
                format!(
                    "block {index} (counts {} and {})",
                    self.blocks.len(),
                    actual.blocks.len()
                ),
                self.blocks
                    .get(index)
                    .map_or("<missing block>", |block| &block.name),
                actual
                    .blocks
                    .get(index)
                    .map_or("<missing block>", |block| &block.name),
            ));
        }
        None
    }
}

fn parse_name(bytes: &[u8]) -> Result<String> {
    // savefile.c:next_blockheader rejects a header whose sixteenth byte is not
    // NUL, so a name may use at most fifteen bytes.
    if bytes.len() == 16 && bytes[15] != 0 {
        return Err(ParityError::new(
            "save block name is not NUL-terminated within its 16 bytes",
        ));
    }
    let end = bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len());
    if bytes[end..].iter().any(|&byte| byte != 0) {
        return Err(ParityError::new(
            "save block name has bytes after its NUL terminator",
        ));
    }
    let name = std::str::from_utf8(&bytes[..end])
        .map_err(|error| ParityError::new(format!("save block name is not UTF-8: {error}")))?;
    if name.is_empty() {
        return Err(ParityError::new("save block has an empty name"));
    }
    Ok(name.to_owned())
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().expect("four-byte save field"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save(payload: &[u8]) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        let mut name = [0u8; 16];
        name[..11].copy_from_slice(b"description");
        bytes.extend_from_slice(&name);
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        let checksum = payload
            .iter()
            .fold(0u32, |sum, &byte| sum.wrapping_add(u32::from(byte)));
        bytes.extend_from_slice(&checksum.to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes.extend(std::iter::repeat_n(b'x', (4 - payload.len() % 4) % 4));
        bytes
    }

    #[test]
    fn parses_and_localizes_a_block_payload_difference() {
        let reference = SaveFile::parse(&save(b"abc")).unwrap();
        let actual = SaveFile::parse(&save(b"abd")).unwrap();
        let difference = reference.difference("save/Test", &actual).unwrap();
        assert!(difference.field.contains("description"));
        assert!(difference.field.contains("payload byte 2"));
    }

    #[test]
    fn a_block_name_needs_its_nul_within_sixteen_bytes() {
        // savefile.c:next_blockheader: `savefile_head[15] != 0` is an error.
        let name_at = MAGIC.len();
        let mut full = save(b"abc");
        full[name_at..name_at + 16].copy_from_slice(b"abcdefghijklmnop");
        let error = SaveFile::parse(&full).unwrap_err();
        assert!(error.to_string().contains("NUL-terminated"), "{error}");
        let mut longest = save(b"abc");
        longest[name_at..name_at + 16].copy_from_slice(b"abcdefghijklmno\0");
        assert_eq!(
            SaveFile::parse(&longest).unwrap().blocks[0].name,
            "abcdefghijklmno"
        );
    }

    #[test]
    fn rejects_truncation_bad_padding_and_bad_checksums() {
        assert!(SaveFile::parse(b"not a save").is_err());
        let mut bad = save(b"abc");
        *bad.last_mut().unwrap() = b'y';
        assert!(SaveFile::parse(&bad).is_err());
        let mut bad = save(b"abc");
        bad[32] ^= 1;
        assert!(SaveFile::parse(&bad).is_err());
        assert!(SaveFile::parse(&save(b"abc")[..20]).is_err());
    }
}
