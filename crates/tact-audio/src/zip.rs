//! Minimal pure-Rust ZIP central-directory reader for local Mechvibes `.zip` imports.
//!
//! Supports Store (method 0) and Deflate (method 8) via `miniz_oxide` with strict
//! entry and total-size limits. Encrypted and zip64 archives are rejected cleanly.

use miniz_oxide::inflate::decompress_to_vec_with_limit;

const END_SIGNATURE: u32 = 0x0605_4b50;
const ENTRY_SIGNATURE: u32 = 0x0201_4b50;
const LOCAL_SIGNATURE: u32 = 0x0403_4b50;
const END_LEN: usize = 22;
const MAX_ENTRY: usize = 64 * 1024 * 1024;

#[derive(Debug)]
struct Entry {
    name: String,
    method: u16,
    compressed: usize,
    size: usize,
    offset: usize,
}

/// Read-only view of an in-memory ZIP archive.
pub(crate) struct Archive<'a> {
    bytes: &'a [u8],
    entries: Vec<Entry>,
}

/// Errors returned while reading a ZIP archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZipError {
    /// Archive is malformed or exceeds safety limits.
    Invalid,
    /// Archive uses zip64, encryption, or an unsupported compression method.
    Unsupported,
}

impl<'a> Archive<'a> {
    /// Parses the ZIP central directory from `bytes`.
    pub(crate) fn open(bytes: &'a [u8]) -> Result<Self, ZipError> {
        let end = find_end(bytes).ok_or(ZipError::Invalid)?;
        let count = usize::from(u16_at(bytes, end + 10).ok_or(ZipError::Invalid)?);
        let start = u32_at(bytes, end + 16).ok_or(ZipError::Invalid)?;
        if count == 0xffff || start == u32::MAX {
            return Err(ZipError::Unsupported);
        }

        let mut at = start as usize;
        let mut entries = Vec::with_capacity(count.min(4096));
        for _ in 0..count {
            if u32_at(bytes, at) != Some(ENTRY_SIGNATURE) {
                return Err(ZipError::Invalid);
            }
            let field = |offset: usize| u32_at(bytes, at + offset).ok_or(ZipError::Invalid);
            let short = |offset: usize| {
                u16_at(bytes, at + offset)
                    .map(usize::from)
                    .ok_or(ZipError::Invalid)
            };
            let flags = short(8)?;
            let method = short(10)? as u16;
            let (compressed, size) = (field(20)?, field(24)?);
            let (name_len, extra_len, comment_len) = (short(28)?, short(30)?, short(32)?);
            let offset = field(42)?;
            if compressed == u32::MAX || size == u32::MAX || offset == u32::MAX {
                return Err(ZipError::Unsupported);
            }
            let name = bytes
                .get(at + 46..at + 46 + name_len)
                .ok_or(ZipError::Invalid)?;
            if flags & 1 != 0 {
                return Err(ZipError::Unsupported);
            }
            entries.push(Entry {
                name: String::from_utf8_lossy(name).into_owned(),
                method,
                compressed: compressed as usize,
                size: size as usize,
                offset: offset as usize,
            });
            at = at
                .checked_add(46 + name_len + extra_len + comment_len)
                .ok_or(ZipError::Invalid)?;
        }

        Ok(Self { bytes, entries })
    }

    pub(crate) fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn entry_name(&self, index: usize) -> Option<&str> {
        self.entries.get(index).map(|e| e.name.as_str())
    }

    pub(crate) fn read_at_limit(
        &self,
        index: usize,
        max_bytes: usize,
    ) -> Option<Result<Vec<u8>, ZipError>> {
        let entry = self.entries.get(index)?;
        Some(self.extract(entry, max_bytes.min(MAX_ENTRY)))
    }

    fn extract(&self, entry: &Entry, max_bytes: usize) -> Result<Vec<u8>, ZipError> {
        let bytes = self.bytes;
        let at = entry.offset;
        if u32_at(bytes, at) != Some(LOCAL_SIGNATURE) {
            return Err(ZipError::Invalid);
        }
        let name_len = usize::from(u16_at(bytes, at + 26).ok_or(ZipError::Invalid)?);
        let extra_len = usize::from(u16_at(bytes, at + 28).ok_or(ZipError::Invalid)?);
        let start = at
            .checked_add(30)
            .and_then(|v| v.checked_add(name_len))
            .and_then(|v| v.checked_add(extra_len))
            .ok_or(ZipError::Invalid)?;
        let end = start
            .checked_add(entry.compressed)
            .ok_or(ZipError::Invalid)?;
        let data = bytes.get(start..end).ok_or(ZipError::Invalid)?;
        match entry.method {
            0 => {
                if data.len() > max_bytes {
                    return Err(ZipError::Invalid);
                }
                Ok(data.to_vec())
            }
            8 => {
                let limit = entry.size.min(max_bytes);
                decompress_to_vec_with_limit(data, limit).map_err(|_| ZipError::Invalid)
            }
            _ => Err(ZipError::Unsupported),
        }
    }
}

fn find_end(bytes: &[u8]) -> Option<usize> {
    let last = bytes.len().checked_sub(END_LEN)?;
    let first = last.saturating_sub(usize::from(u16::MAX));
    (first..=last)
        .rev()
        .find(|&at| u32_at(bytes, at) == Some(END_SIGNATURE))
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
pub(crate) fn build_test_zip(files: &[(&str, &[u8])], deflate: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for &(name, content) in files {
        let data = if deflate {
            miniz_oxide::deflate::compress_to_vec(content, 6)
        } else {
            content.to_vec()
        };
        let method: u16 = if deflate { 8 } else { 0 };
        let offset = out.len() as u32;
        out.extend_from_slice(&LOCAL_SIGNATURE.to_le_bytes());
        out.extend_from_slice(&[20, 0, 0, 0]);
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 8]);
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(content.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&data);

        central.extend_from_slice(&ENTRY_SIGNATURE.to_le_bytes());
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0]);
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&[0; 8]);
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(content.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&END_SIGNATURE.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}
