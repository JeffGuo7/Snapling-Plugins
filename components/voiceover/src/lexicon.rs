//! Bring the pinned ModelScope dictionary to the exact upstream Kokoro revision.
//! lexicon.delta contains only changes to sherpa-onnx lexicon-zh.txt (Apache-2.0).
//! Upstream generator copyright 2025 Xiaomi Corp. (Fangjun Kuang).
//! See scripts/make_lexicon_delta.py for sources and reproduction instructions.
use sha2::{Digest, Sha256};
use std::io::{self, ErrorKind::InvalidData};

pub(crate) const BASE: (&str, u64, &str) = (
    "lexicon-zh.txt",
    2_120_131,
    "fea060803db3e59193987f1a3436f56917bda09f3b3595b6588e46ae60cebf93",
);
pub(crate) const TARGET: (&str, u64, &str) = (
    "lexicon-zh.txt",
    2_122_145,
    "b8a5355d282c26b2e6b739c79dcf9a899f92abd7af3361f4039684b384da9486",
);

fn matches(data: &[u8], (_, len, hash): (&str, u64, &str)) -> bool {
    data.len() as u64 == len && format!("{:x}", Sha256::digest(data)) == hash
}

pub(crate) fn upgrade(old: &[u8]) -> io::Result<Vec<u8>> {
    if !matches(old, BASE) {
        return Err(InvalidData.into());
    }
    let new = apply(old, include_bytes!("lexicon.delta"))?;
    if !matches(&new, TARGET) {
        return Err(InvalidData.into());
    }
    Ok(new)
}

// Each edit replaces bytes at an absolute offset in the original. Only the
// embedded patch supplies instructions. Downloaded bytes are never parsed.
fn apply(old: &[u8], delta: &[u8]) -> io::Result<Vec<u8>> {
    let mut edits = delta.strip_prefix(b"SLX1\0").ok_or(InvalidData)?;
    let mut out = Vec::with_capacity(TARGET.1 as usize);
    let mut cursor = 0;
    while !edits.is_empty() {
        let (&[a, b, c, d, e, f, g, h], rest) = edits.split_first_chunk().ok_or(InvalidData)?;
        let start = u32::from_le_bytes([a, b, c, d]) as usize;
        let remove = u16::from_le_bytes([e, f]) as usize;
        let insert = u16::from_le_bytes([g, h]) as usize;
        let (replacement, remaining) = rest.split_at_checked(insert).ok_or(InvalidData)?;
        out.extend_from_slice(old.get(cursor..start).ok_or(InvalidData)?);
        out.extend_from_slice(replacement);
        cursor = start.checked_add(remove).ok_or(InvalidData)?;
        edits = remaining;
    }
    out.extend_from_slice(old.get(cursor..).ok_or(InvalidData)?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_use_original_byte_offsets() {
        let patch = b"SLX1\0\x01\0\0\0\x01\0\x02\0XY\x03\0\0\0\x01\0\0\0";
        assert_eq!(apply(b"abcdef", patch).unwrap(), b"aXYcef");
    }

    #[test]
    fn rejects_truncated_overlapping_and_out_of_bounds_edits() {
        for patch in [
            &b"SLX1\0\x01"[..],
            b"SLX1\0\x01\0\0\0\x01\0\x02\0X",
            b"SLX1\0\x01\0\0\0\x02\0\0\0\x02\0\0\0\0\0\0\0",
            b"SLX1\0\x03\0\0\0\x01\0\0\0",
        ] {
            assert_eq!(apply(b"abc", patch).unwrap_err().kind(), InvalidData);
        }
        assert_eq!(
            upgrade(&vec![0; BASE.1 as usize]).unwrap_err().kind(),
            InvalidData
        );
    }
}
