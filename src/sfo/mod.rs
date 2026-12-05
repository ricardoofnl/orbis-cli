use std::collections::BTreeMap;

use anyhow::{bail, Context, Result};

const MAGIC: u32 = 0x4653_5000;
const VERSION: u32 = 0x0000_0101;
const HEADER_LEN: usize = 0x14;
const ENTRY_LEN: usize = 0x10;

const FMT_UTF8_SPECIAL: u16 = 0x0004;
const FMT_UTF8: u16 = 0x0204;
const FMT_INT: u16 = 0x0404;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Int(u32),
}

#[derive(Debug, Default, Clone)]
pub struct Sfo {
    entries: BTreeMap<String, Value>,
}

impl Sfo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_str(&mut self, key: &str, value: impl Into<String>) {
        self.entries
            .insert(key.to_string(), Value::Str(value.into()));
    }

    pub fn set_int(&mut self, key: &str, value: u32) {
        self.entries.insert(key.to_string(), Value::Int(value));
    }

    pub fn entries(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.entries.iter()
    }

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let bytes = unwrap_container(bytes);
        if bytes.len() < HEADER_LEN {
            bail!("sfo is too short ({} bytes)", bytes.len());
        }
        let magic = read_u32(bytes, 0)?;
        if magic != MAGIC {
            bail!("not a param.sfo file (magic {magic:#010x})");
        }
        let key_table = read_u32(bytes, 8)? as usize;
        let data_table = read_u32(bytes, 12)? as usize;
        let count = read_u32(bytes, 16)? as usize;

        let mut sfo = Sfo::new();
        for index in 0..count {
            let base = HEADER_LEN + index * ENTRY_LEN;
            if base + ENTRY_LEN > bytes.len() {
                bail!("sfo entry table is truncated");
            }
            let key_offset = read_u16(bytes, base)? as usize;
            let format = read_u16(bytes, base + 2)?;
            let len = read_u32(bytes, base + 4)? as usize;
            let data_offset = read_u32(bytes, base + 12)? as usize;

            let key = read_cstr(bytes, key_table + key_offset)?;
            let start = data_table + data_offset;
            let end = start
                .checked_add(len)
                .filter(|end| *end <= bytes.len())
                .with_context(|| format!("sfo value for {key} is out of bounds"))?;
            let raw = &bytes[start..end];

            let value = match format {
                FMT_INT => Value::Int(read_u32(raw, 0)?),
                FMT_UTF8 | FMT_UTF8_SPECIAL => {
                    let text = raw.split(|b| *b == 0).next().unwrap_or_default();
                    Value::Str(String::from_utf8_lossy(text).into_owned())
                }
                other => bail!("sfo key {key} has unknown format {other:#06x}"),
            };
            sfo.entries.insert(key, value);
        }
        Ok(sfo)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let count = self.entries.len();
        let key_table_offset = HEADER_LEN + count * ENTRY_LEN;

        let mut keys = Vec::new();
        let mut key_offsets = Vec::with_capacity(count);
        for key in self.entries.keys() {
            key_offsets.push(keys.len());
            keys.extend_from_slice(key.as_bytes());
            keys.push(0);
        }
        let data_table_offset = align4(key_table_offset + keys.len());

        let mut data = Vec::new();
        let mut index = Vec::new();
        for (key_offset, value) in key_offsets.iter().zip(self.entries.values()) {
            let (format, param_len, max_len, payload) = match value {
                Value::Str(text) => {
                    let mut bytes = text.as_bytes().to_vec();
                    bytes.push(0);
                    (FMT_UTF8, bytes.len(), bytes.len(), bytes)
                }
                Value::Int(value) => (FMT_INT, 4, 4, value.to_le_bytes().to_vec()),
            };
            let data_offset = data.len();
            data.extend_from_slice(&payload);
            if payload.len() < max_len {
                data.resize(data_offset + max_len, 0);
            }
            index.extend_from_slice(&(*key_offset as u16).to_le_bytes());
            index.extend_from_slice(&format.to_le_bytes());
            index.extend_from_slice(&(param_len as u32).to_le_bytes());
            index.extend_from_slice(&(max_len as u32).to_le_bytes());
            index.extend_from_slice(&(data_offset as u32).to_le_bytes());
        }

        let mut out = Vec::with_capacity(data_table_offset + data.len());
        out.extend_from_slice(&MAGIC.to_le_bytes());
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&(key_table_offset as u32).to_le_bytes());
        out.extend_from_slice(&(data_table_offset as u32).to_le_bytes());
        out.extend_from_slice(&(count as u32).to_le_bytes());
        out.extend_from_slice(&index);
        out.extend_from_slice(&keys);
        out.resize(data_table_offset, 0);
        out.extend_from_slice(&data);
        out
    }
}

fn align4(value: usize) -> usize {
    (value + 3) & !3
}

fn unwrap_container(bytes: &[u8]) -> &[u8] {
    if bytes.len() > 0x800 && read_u32(bytes, 0).ok() == Some(0x5343_4543) {
        &bytes[0x800..]
    } else {
        bytes
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let slice = bytes
        .get(offset..offset + 2)
        .context("unexpected end of sfo")?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let slice = bytes
        .get(offset..offset + 4)
        .context("unexpected end of sfo")?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_cstr(bytes: &[u8], offset: usize) -> Result<String> {
    let rest = bytes.get(offset..).context("sfo key is out of bounds")?;
    let end = rest.iter().position(|b| *b == 0).unwrap_or(rest.len());
    Ok(String::from_utf8_lossy(&rest[..end]).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Sfo {
        let mut sfo = Sfo::new();
        sfo.set_int("APP_TYPE", 1);
        sfo.set_str("APP_VER", "01.00");
        sfo.set_int("ATTRIBUTE", 0);
        sfo.set_str("CATEGORY", "gd");
        sfo.set_str("CONTENT_ID", "UP0000-CUSA00000_00-0000000000000000");
        sfo.set_int("DOWNLOAD_DATA_SIZE", 0);
        sfo.set_int("SYSTEM_VER", 0);
        sfo.set_str("TITLE", "Hello");
        sfo.set_str("TITLE_ID", "CUSA00000");
        sfo.set_str("VERSION", "1.00");
        sfo
    }

    #[test]
    fn header_magic_is_psf() {
        let bytes = sample().to_bytes();
        assert_eq!(&bytes[..4], b"\0PSF");
        assert_eq!(read_u32(&bytes, 4).unwrap(), VERSION);
    }

    fn value<'a>(sfo: &'a Sfo, key: &str) -> &'a Value {
        sfo.entries()
            .find(|(name, _)| name.as_str() == key)
            .map(|(_, value)| value)
            .unwrap()
    }

    #[test]
    fn roundtrip_preserves_values() {
        let original = sample();
        let parsed = Sfo::parse(&original.to_bytes()).unwrap();
        assert_eq!(value(&parsed, "TITLE"), &Value::Str("Hello".into()));
        assert_eq!(value(&parsed, "APP_TYPE"), &Value::Int(1));
        assert_eq!(
            value(&parsed, "CONTENT_ID"),
            &Value::Str("UP0000-CUSA00000_00-0000000000000000".into())
        );
    }

    #[test]
    fn data_table_is_aligned() {
        let bytes = sample().to_bytes();
        let data_table = read_u32(&bytes, 12).unwrap() as usize;
        assert_eq!(data_table % 4, 0);
    }

    #[test]
    fn keys_are_sorted() {
        let bytes = sample().to_bytes();
        let count = read_u32(&bytes, 16).unwrap() as usize;
        let key_table = read_u32(&bytes, 8).unwrap() as usize;
        let mut previous = String::new();
        for index in 0..count {
            let base = HEADER_LEN + index * ENTRY_LEN;
            let offset = read_u16(&bytes, base).unwrap() as usize;
            let key = read_cstr(&bytes, key_table + offset).unwrap();
            assert!(key > previous, "{key} is out of order");
            previous = key;
        }
    }

    #[test]
    fn rejects_short_input() {
        assert!(Sfo::parse(b"\0PSF").is_err());
    }
}
