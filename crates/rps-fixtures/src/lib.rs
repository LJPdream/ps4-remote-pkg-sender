//! Synthetic but format-valid PS4 PKG / param.sfo fixtures, ported from
//! `bench/fixtures.js`. Layout: 0x20 header | 32-byte table entries |
//! param.sfo | icon0.png.

#[derive(Clone, Debug)]
pub enum SfoValue {
    Str(String),
    Int(u32),
}

pub fn s(v: &str) -> SfoValue {
    SfoValue::Str(v.to_string())
}

pub fn i(v: u32) -> SfoValue {
    SfoValue::Int(v)
}

fn align4(n: usize) -> usize {
    (n + 3) & !3
}

/// Build a minimal valid param.sfo buffer.
pub fn build_sfo(entries: &[(&str, SfoValue)]) -> Vec<u8> {
    let header_size = 20usize;
    let section_size = 16usize;
    let label_start = header_size + entries.len() * section_size;

    let mut label_cursor = 0usize;
    let mut label_layout: Vec<(usize, Vec<u8>)> = Vec::new();
    for (key, _) in entries {
        let mut bytes = key.as_bytes().to_vec();
        bytes.push(0);
        label_layout.push((label_cursor, bytes.clone()));
        label_cursor += bytes.len();
    }

    let label_ptr = label_start;
    let raw_data_ptr = label_ptr + label_cursor;
    let data_ptr = align4(raw_data_ptr);

    let mut data_cursor = 0usize;
    let mut data_layout: Vec<(usize, Vec<u8>, usize, u8)> = Vec::new();
    for (_, value) in entries {
        let (bytes, used, dtype) = match value {
            SfoValue::Int(v) => (v.to_le_bytes().to_vec(), 4usize, 4u8),
            SfoValue::Str(s) => {
                let mut b = s.as_bytes().to_vec();
                b.push(0);
                let used = b.len();
                (b, used, 2u8)
            }
        };
        data_layout.push((data_cursor, bytes.clone(), used, dtype));
        data_cursor += bytes.len();
    }

    let total = data_ptr + data_cursor;
    let mut buf = vec![0u8; total];
    buf[0..4].copy_from_slice(&0x4653_5000u32.to_le_bytes());
    buf[4..8].copy_from_slice(&0x0000_0101u32.to_le_bytes());
    buf[8..12].copy_from_slice(&(label_ptr as u32).to_le_bytes());
    buf[12..16].copy_from_slice(&(data_ptr as u32).to_le_bytes());
    buf[16..20].copy_from_slice(&(entries.len() as u32).to_le_bytes());

    for (idx, (_, entry)) in entries.iter().enumerate() {
        let off = header_size + idx * section_size;
        let (label_off, label_bytes) = &label_layout[idx];
        let (data_off, data_bytes, used, dtype) = &data_layout[idx];
        buf[label_ptr + label_off..label_ptr + label_off + label_bytes.len()]
            .copy_from_slice(label_bytes);
        buf[data_ptr + data_off..data_ptr + data_off + data_bytes.len()]
            .copy_from_slice(data_bytes);
        buf[off..off + 2].copy_from_slice(&(*label_off as u16).to_le_bytes());
        buf[off + 3] = *dtype;
        buf[off + 4..off + 8].copy_from_slice(&(*used as u32).to_le_bytes());
        buf[off + 8..off + 12].copy_from_slice(&(data_bytes.len() as u32).to_le_bytes());
        buf[off + 12..off + 16].copy_from_slice(&(*data_off as u32).to_le_bytes());
    }
    buf
}

pub fn default_sfo_entries(seed: u32) -> Vec<(String, SfoValue)> {
    let cusa = format!("CUSA{:05}", 10000 + (seed % 90000));
    vec![
        ("APP_TYPE".into(), SfoValue::Int(1)),
        ("APP_VER".into(), s("01.00")),
        ("CATEGORY".into(), s("gd")),
        (
            "CONTENT_ID".into(),
            s(&format!("UP0001-{}_00-TESTGAME{:04}", cusa, seed % 1000)),
        ),
        ("SYSTEM_VER".into(), SfoValue::Int(0x0505_0000)),
        ("TITLE".into(), s(&format!("Synthetic Test Game {}", seed))),
        ("TITLE_ID".into(), s(&cusa)),
        ("VERSION".into(), s("01.00")),
    ]
}

pub fn build_icon(seed: u32) -> Vec<u8> {
    let len = 2048 + (seed as usize % 7) * 128;
    let mut buf = vec![0u8; len];
    buf[0..8].copy_from_slice(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    for (i, b) in buf.iter_mut().enumerate().skip(8) {
        *b = ((i as u32 * 31 + seed) & 0xff) as u8;
    }
    buf
}

#[derive(Clone, Debug)]
pub struct PkgFixture {
    pub buf: Vec<u8>,
    pub sfo: Vec<u8>,
    pub icon: Vec<u8>,
}

/// Build a valid PKG buffer (header + table + param.sfo + icon0).
pub fn build_pkg(seed: u32) -> PkgFixture {
    let default_entries = default_sfo_entries(seed);
    let entries_ref: Vec<(&str, SfoValue)> = default_entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    let sfo = build_sfo(&entries_ref);
    let icon = build_icon(seed);

    let table_offset = 0x20usize;
    let entry_size = 32usize;
    let mut cursor = table_offset + 2 * entry_size;
    let sfo_offset = cursor;
    cursor = align4(cursor + sfo.len());
    let icon_offset = cursor;
    cursor = align4(cursor + icon.len());
    let total = cursor;

    let mut buf = vec![0u8; total];
    buf[0..4].copy_from_slice(b"\x7fCNT");
    buf[0x10..0x14].copy_from_slice(&2u32.to_be_bytes());
    buf[0x18..0x1c].copy_from_slice(&(table_offset as u32).to_be_bytes());

    let entries = [
        (0x1000u32, sfo_offset, sfo.len(), &sfo),
        (0x1200u32, icon_offset, icon.len(), &icon),
    ];
    for (idx, (id, offset, size, data)) in entries.iter().enumerate() {
        let off = table_offset + idx * entry_size;
        buf[off..off + 4].copy_from_slice(&id.to_be_bytes());
        buf[off + 16..off + 20].copy_from_slice(&(*offset as u32).to_be_bytes());
        buf[off + 20..off + 24].copy_from_slice(&(*size as u32).to_be_bytes());
        buf[*offset..*offset + data.len()].copy_from_slice(data);
    }

    PkgFixture { buf, sfo, icon }
}
