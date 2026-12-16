//! Minimal PKG header / param.sfo reader, ported from `src/shared/pkg-info.js`.
//! One open file descriptor and exact-range reads replace the old stream-per-range
//! approach.

use serde_json::{Map, Value};
use std::path::Path;
use thiserror::Error;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};

pub const PKG_MAGIC: &[u8; 4] = b"\x7fCNT";
pub const HEADER_SIZE: usize = 0x20;
pub const TABLE_TOTAL_POS: usize = 0x10;
pub const TABLE_OFFSET_POS: usize = 0x18;
pub const TABLE_ENTRY_SIZE: usize = 32;
pub const ID_PARAM_SFO: u32 = 0x1000;
pub const ID_ICON0: u32 = 0x1200;
pub const MAX_TABLE_ENTRIES: u32 = 100_000;
pub const MAX_SFO_SIZE: u32 = 1024 * 1024;
pub const MAX_ICON_SIZE: u32 = 8 * 1024 * 1024;

pub type SfoMap = Map<String, Value>;

#[derive(Debug, Error)]
pub enum PkgError {
    #[error("Invalid file format")]
    InvalidFormat,
    #[error("PKG file table too large: {0}")]
    TableTooLarge(u32),
    #[error("customTableEntryStruct is not found")]
    EntryNotFound,
    #[error("param.sfo too large: {0}")]
    SfoTooLarge(u32),
    #[error("icon0.png too large: {0}")]
    IconTooLarge(u32),
    #[error("Unexpected end of PKG file")]
    UnexpectedEof,
    #[error("Invalid SFO header")]
    InvalidSfo,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy)]
pub struct ReadPkgOptions {
    pub generate_param_sfo: bool,
    pub generate_icon0: bool,
}

impl Default for ReadPkgOptions {
    fn default() -> Self {
        Self {
            generate_param_sfo: true,
            generate_icon0: true,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct PkgInfo {
    pub param_sfo: Option<SfoMap>,
    pub icon0_raw: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy)]
pub struct TableEntry {
    pub offset: u64,
    pub size: u32,
}

#[derive(Debug, Default, Clone)]
pub struct PkgTable {
    pub param_sfo: Option<TableEntry>,
    pub icon0: Option<TableEntry>,
}

async fn read_exact_at(
    handle: &mut File,
    position: u64,
    length: usize,
) -> Result<Vec<u8>, PkgError> {
    let mut buf = vec![0u8; length];
    let mut read = 0usize;
    while read < length {
        handle.seek(SeekFrom::Start(position + read as u64)).await?;
        let n = handle.read(&mut buf[read..]).await?;
        if n == 0 {
            return Err(PkgError::UnexpectedEof);
        }
        read += n;
    }
    Ok(buf)
}

fn be_u32(buf: &[u8], pos: usize) -> u32 {
    u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]])
}

fn le_u32(buf: &[u8], pos: usize) -> u32 {
    u32::from_le_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]])
}

fn le_u16(buf: &[u8], pos: usize) -> u16 {
    u16::from_le_bytes([buf[pos], buf[pos + 1]])
}

pub async fn read_pkg_table(handle: &mut File) -> Result<PkgTable, PkgError> {
    // Short files are allowed to fail on the magic check, matching the old
    // "Invalid file format" error for non-PKG data.
    let mut magic = [0u8; 4];
    let mut read = 0usize;
    while read < 4 {
        let n = handle.read(&mut magic[read..]).await?;
        if n == 0 {
            break;
        }
        read += n;
    }
    if read < 4 || &magic != PKG_MAGIC {
        return Err(PkgError::InvalidFormat);
    }
    let rest = read_exact_at(handle, 4, HEADER_SIZE - 4).await?;
    let mut base = Vec::with_capacity(HEADER_SIZE);
    base.extend_from_slice(&magic);
    base.extend_from_slice(&rest);

    let total = be_u32(&base, TABLE_TOTAL_POS);
    let table_offset = be_u32(&base, TABLE_OFFSET_POS) as u64;
    if total > MAX_TABLE_ENTRIES {
        return Err(PkgError::TableTooLarge(total));
    }
    let table = read_exact_at(handle, table_offset, total as usize * TABLE_ENTRY_SIZE).await?;
    let mut entries = PkgTable::default();
    for i in 0..total as usize {
        let off = i * TABLE_ENTRY_SIZE;
        let id = be_u32(&table, off);
        if id != ID_PARAM_SFO && id != ID_ICON0 {
            continue;
        }
        let offset = be_u32(&table, off + 16) as u64;
        let size = be_u32(&table, off + 20);
        let entry = TableEntry { offset, size };
        if id == ID_PARAM_SFO {
            entries.param_sfo = Some(entry);
        } else {
            entries.icon0 = Some(entry);
        }
        if entries.param_sfo.is_some() && entries.icon0.is_some() {
            break;
        }
    }
    if entries.param_sfo.is_none() && entries.icon0.is_none() {
        return Err(PkgError::EntryNotFound);
    }
    Ok(entries)
}

/// Parse a param.sfo buffer into a `{ KEY: value }` map, mirroring the behaviour
/// of `@njzy/ps4-pkg-info`'s parser (string + integer sections).
pub fn parse_sfo(buf: &[u8]) -> Result<SfoMap, PkgError> {
    if buf.len() < 20 {
        return Err(PkgError::InvalidSfo);
    }
    let label_ptr = le_u32(buf, 8) as usize;
    let data_ptr = le_u32(buf, 12) as usize;
    let section_total = le_u32(buf, 16) as usize;
    let mut data = SfoMap::new();

    for i in 0..section_total {
        let off = 20usize.saturating_add(i * 16);
        if off + 16 > buf.len() {
            break;
        }
        let label_offset = le_u16(buf, off) as usize;
        let data_type = buf[off + 3];
        let used_data_field = le_u32(buf, off + 4);
        let data_offset = le_u32(buf, off + 12) as usize;

        let label_start = label_ptr.saturating_add(label_offset);
        if label_start >= buf.len() {
            continue;
        }
        let label_end = buf[label_start..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| label_start + p)
            .unwrap_or(buf.len());
        let label = String::from_utf8_lossy(&buf[label_start..label_end]).into_owned();

        let mut value = Value::String(String::new());
        let start = data_ptr.saturating_add(data_offset);
        if start <= buf.len() {
            if data_type == 2 {
                let end = start
                    .saturating_add(used_data_field.saturating_sub(1) as usize)
                    .min(buf.len());
                value = Value::String(String::from_utf8_lossy(&buf[start..end]).into_owned());
            } else if data_type == 4 && start + 4 <= buf.len() {
                value = Value::Number(le_u32(buf, start).into());
            }
        }
        data.insert(label, value);
    }
    Ok(data)
}

/// Read PKG metadata. One `open()` + exact-range reads.
pub async fn read_pkg_info(path: &Path, options: ReadPkgOptions) -> Result<PkgInfo, PkgError> {
    if !options.generate_param_sfo && !options.generate_icon0 {
        return Ok(PkgInfo::default());
    }
    let mut handle = File::open(path).await?;
    let table = read_pkg_table(&mut handle).await?;
    let mut out = PkgInfo::default();
    if options.generate_param_sfo {
        if let Some(entry) = table.param_sfo {
            if entry.size > MAX_SFO_SIZE {
                return Err(PkgError::SfoTooLarge(entry.size));
            }
            let sfo_buf = read_exact_at(&mut handle, entry.offset, entry.size as usize).await?;
            out.param_sfo = Some(parse_sfo(&sfo_buf)?);
        }
    }
    if options.generate_icon0 {
        if let Some(entry) = table.icon0 {
            if entry.size > MAX_ICON_SIZE {
                return Err(PkgError::IconTooLarge(entry.size));
            }
            out.icon0_raw =
                Some(read_exact_at(&mut handle, entry.offset, entry.size as usize).await?);
        }
    }
    Ok(out)
}
