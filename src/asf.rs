//! Minimal ASF (Windows Media Audio) tag reader and writer.
//!
//! Lofty does not understand ASF containers, so `.wma` files were being
//! skipped by the folder scanner even though Tag:Rename advertises them.
//! This module handles the small part of ASF that the app needs: the header
//! objects that carry tags, duration, bitrate, sample rate and channels.
//! Everything after the header is copied through untouched.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const HEADER_GUID: [u8; 16] = [
    0x30, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0x00, 0xaa, 0x00, 0x62, 0xce,
    0x6c,
];
const FILE_PROPERTIES_GUID: [u8; 16] = [
    0xa1, 0xdc, 0xab, 0x8c, 0x47, 0xa9, 0xcf, 0x11, 0x8e, 0xe4, 0x00, 0xc0, 0x0c, 0x20, 0x53,
    0x65,
];
const STREAM_PROPERTIES_GUID: [u8; 16] = [
    0x91, 0x07, 0xdc, 0xb7, 0xb7, 0xa9, 0xcf, 0x11, 0x8e, 0xe6, 0x00, 0xc0, 0x0c, 0x20, 0x53,
    0x65,
];
const CONTENT_DESCRIPTION_GUID: [u8; 16] = [
    0x33, 0x26, 0xb2, 0x75, 0x8e, 0x66, 0xcf, 0x11, 0xa6, 0xd9, 0x00, 0xaa, 0x00, 0x62, 0xce,
    0x6c,
];
const EXTENDED_CONTENT_GUID: [u8; 16] = [
    0x40, 0xa4, 0xd0, 0xd2, 0x07, 0xe3, 0xd2, 0x11, 0x97, 0xf0, 0x00, 0xa0, 0xc9, 0x5e, 0xa8,
    0x50,
];
const METADATA_LIBRARY_GUID: [u8; 16] = [
    0x94, 0x1c, 0x23, 0x44, 0x98, 0x94, 0xd1, 0x49, 0xa1, 0x41, 0x1d, 0x13, 0x4e, 0x45, 0x70,
    0x54,
];
const AUDIO_STREAM_GUIDS: [&[u8; 16]; 2] = [
    // f8699e40-5b4d-11cf-a8fd-00805f5c442b
    &[
        0x40, 0x9e, 0x69, 0xf8, 0x4d, 0x5b, 0xcf, 0x11, 0xa8, 0xfd, 0x00, 0x80, 0x5f, 0x5c,
        0x44, 0x2b,
    ],
    // c1169d40-e75a-11d3-8d4d-00c04f342e30
    &[
        0x40, 0x9d, 0x16, 0xc1, 0x5a, 0xe7, 0xd3, 0x11, 0x8d, 0x4d, 0x00, 0xc0, 0x4f, 0x34,
        0x2e, 0x30,
    ],
];

const MAX_HEADER: u64 = 64 * 1024 * 1024;

/// Tag and audio properties read from an ASF/WMA file.
#[derive(Clone, Debug, Default)]
pub struct Info {
    pub duration_secs: f64,
    pub bitrate_kbps: u32,
    pub sample_rate: u32,
    pub channels: u8,
    /// The five plain strings in the Content Description object, in ASF
    /// order: title, author, copyright, description, rating.
    pub content: [String; 5],
    /// Attributes from Extended Content Description and Metadata Library.
    pub items: BTreeMap<String, String>,
}

#[derive(Clone)]
struct Item {
    name: String,
    typ: u16,
    language: u16,
    value: Vec<u8>,
}

fn le16(bytes: &[u8], at: usize) -> Option<u16> {
    let b = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn le64(bytes: &[u8], at: usize) -> Option<u64> {
    let b = bytes.get(at..at + 8)?;
    Some(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}

fn put16(out: &mut Vec<u8>, at: usize, value: u16) {
    out[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn push16(out: &mut Vec<u8>, value: u16) {
    let at = out.len();
    out.extend_from_slice(&[0, 0]);
    put16(out, at, value);
}

fn put32(out: &mut Vec<u8>, at: usize, value: u32) {
    out[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn put64(out: &mut Vec<u8>, at: usize, value: u64) {
    out[at..at + 8].copy_from_slice(&value.to_le_bytes());
}

fn is_guid(object: &[u8], guid: &[u8; 16]) -> bool {
    object.len() >= 16 && &object[..16] == guid
}

/// ASF strings are UTF-16LE, normally with a trailing NUL that is included
/// in the stored byte count.
fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

fn utf16_text(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 2 + 2);
    for unit in text.encode_utf16().chain(std::iter::once(0)) {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

fn value_text(typ: u16, bytes: &[u8]) -> String {
    match typ {
        0 => utf16(bytes),
        1 => bytes.iter().map(|b| format!("{b:02X}")).collect(),
        2 => if bytes.first().copied().unwrap_or(0) == 0 { "0" } else { "1" }.into(),
        3 => le32(bytes, 0).map(|v| v.to_string()).unwrap_or_default(),
        4 => le64(bytes, 0).map(|v| v.to_string()).unwrap_or_default(),
        5 if bytes.len() == 16 => {
            let d = bytes;
            format!(
                "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
                d[3], d[2], d[1], d[0], d[5], d[4], d[7], d[6], d[8], d[9], d[10], d[11],
                d[12], d[13], d[14], d[15]
            )
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Read the whole header object (not the media data) from `path`.
fn read_header(path: &Path) -> Option<(Vec<u8>, u64)> {
    let mut file = File::open(path).ok()?;
    let mut first = [0u8; 30];
    file.read_exact(&mut first).ok()?;
    if &first[..16] != &HEADER_GUID {
        return None;
    }
    let size = le64(&first, 16)?;
    if size < 30 || size > MAX_HEADER {
        return None;
    }
    let mut header = vec![0u8; size as usize];
    header[..30].copy_from_slice(&first);
    file.read_exact(&mut header[30..]).ok()?;
    Some((header, size))
}

/// True when `path` starts with an ASF header.
pub fn is_asf(path: &Path) -> bool {
    read_header(path).is_some()
}

fn parse_objects(header: &[u8]) -> Option<Vec<Vec<u8>>> {
    let count = le32(header, 24)? as usize;
    let mut at = 30;
    let mut objects = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        let size = le64(header, at + 16)? as usize;
        if size < 24 || at.checked_add(size)? > header.len() {
            return None;
        }
        objects.push(header[at..at + size].to_vec());
        at += size;
    }
    Some(objects)
}

fn parse_content(object: &[u8]) -> Option<[String; 5]> {
    // The five lengths come first, then the five strings.
    let lengths = [
        le16(object, 24)? as usize,
        le16(object, 26)? as usize,
        le16(object, 28)? as usize,
        le16(object, 30)? as usize,
        le16(object, 32)? as usize,
    ];
    let mut at = 34;
    let mut out: [String; 5] = Default::default();
    for (slot, len) in out.iter_mut().zip(lengths) {
        if at + len > object.len() {
            return None;
        }
        *slot = utf16(&object[at..at + len]);
        at += len;
    }
    Some(out)
}

fn parse_items(object: &[u8], library: bool) -> Option<Vec<Item>> {
    let count = le16(object, 24)? as usize;
    let mut at = 26;
    let mut items = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        // Metadata Library entries start with a language id.
        let language = if library {
            let v = le16(object, at)?;
            at += 2;
            v
        } else {
            0
        };
        let name_len = le16(object, at)? as usize;
        at += 2;
        if at + name_len > object.len() {
            return None;
        }
        let name = utf16(&object[at..at + name_len]);
        at += name_len;
        let typ = le16(object, at)?;
        let value_len = le16(object, at + 2)? as usize;
        at += 4;
        if at + value_len > object.len() {
            return None;
        }
        if !name.is_empty() {
            items.push(Item {
                name,
                typ,
                language,
                value: object[at..at + value_len].to_vec(),
            });
        }
        at += value_len;
    }
    Some(items)
}

fn parse_stream(object: &[u8], info: &mut Info) {
    // Stream Properties payload: stream type (16), error correction (16),
    // time offset (8), type-specific length (4), error length (4), flags
    // (2), reserved (4), then the audio WAVEFORMATEX at payload + 54.
    let at = 24 + 54;
    if object.len() < at + 18 {
        return;
    }
    let stream_type = &object[24..40];
    if !AUDIO_STREAM_GUIDS.iter().any(|g| &g[..] == stream_type) {
        return;
    }
    let channels = match le16(object, at + 2) {
        Some(v) if (1..=32).contains(&v) => v,
        _ => return,
    };
    let sample_rate = match le32(object, at + 4) {
        Some(v) if (1000..=384_000).contains(&v) => v,
        _ => return,
    };
    let avg_bytes = le32(object, at + 8).unwrap_or(0);
    info.channels = channels as u8;
    info.sample_rate = sample_rate;
    if avg_bytes > 0 {
        // WAVEFORMATEX stores average bytes per second; the UI shows kbps.
        info.bitrate_kbps = ((avg_bytes as u64 * 8) / 1000) as u32;
    }
}

/// Read tags and properties from a WMA/ASF file.
pub fn read(path: &Path) -> Option<Info> {
    let (header, _) = read_header(path)?;
    let objects = parse_objects(&header)?;
    let mut info = Info::default();
    let mut declared_bitrate = 0;
    for object in &objects {
        if is_guid(object, &FILE_PROPERTIES_GUID) {
            // Duration is in 100-nanosecond units; bitrate is a fallback
            // when the audio stream has no average bytes-per-second value.
            info.duration_secs = le64(object, 24 + 40)
                .map(|v| v as f64 / 10_000_000.0)
                .unwrap_or(0.0);
            declared_bitrate = le32(object, 24 + 76).unwrap_or(0) / 1000;
        } else if is_guid(object, &STREAM_PROPERTIES_GUID) {
            parse_stream(object, &mut info);
        } else if is_guid(object, &CONTENT_DESCRIPTION_GUID) {
            if let Some(content) = parse_content(object) {
                info.content = content;
            }
        } else if is_guid(object, &EXTENDED_CONTENT_GUID) || is_guid(object, &METADATA_LIBRARY_GUID) {
            if let Some(items) = parse_items(object, is_guid(object, &METADATA_LIBRARY_GUID)) {
                for item in items {
                    let text = value_text(item.typ, &item.value);
                    info.items.entry(item.name).or_insert(text);
                }
            }
        }
    }
    if info.bitrate_kbps == 0 {
        info.bitrate_kbps = declared_bitrate;
    }
    Some(info)
}

fn build_content(values: &[String; 5]) -> Vec<u8> {
    let strings: Vec<Vec<u8>> = values.iter().map(|s| utf16_text(s)).collect();
    let mut object = CONTENT_DESCRIPTION_GUID.to_vec();
    object.extend_from_slice(&[0u8; 8]);
    for s in &strings {
        push16(&mut object, s.len() as u16);
    }
    for s in &strings {
        object.extend_from_slice(s);
    }
    let size = object.len() as u64;
    put64(&mut object, 16, size);
    object
}

fn build_extended(items: &[Item]) -> Vec<u8> {
    let mut object = EXTENDED_CONTENT_GUID.to_vec();
    object.extend_from_slice(&[0u8; 8]);
    push16(&mut object, items.len() as u16);
    for item in items {
        let name = utf16_text(&item.name);
        push16(&mut object, name.len() as u16);
        object.extend_from_slice(&name);
        push16(&mut object, item.typ);
        push16(&mut object, item.value.len() as u16);
        object.extend_from_slice(&item.value);
    }
    let size = object.len() as u64;
    put64(&mut object, 16, size);
    object
}

fn build_library(items: &[Item]) -> Vec<u8> {
    let mut object = METADATA_LIBRARY_GUID.to_vec();
    object.extend_from_slice(&[0u8; 8]);
    push16(&mut object, items.len() as u16);
    for item in items {
        let name = utf16_text(&item.name);
        push16(&mut object, item.language);
        push16(&mut object, name.len() as u16);
        object.extend_from_slice(&name);
        push16(&mut object, item.typ);
        push16(&mut object, item.value.len() as u16);
        object.extend_from_slice(&item.value);
    }
    let size = object.len() as u64;
    put64(&mut object, 16, size);
    object
}

fn rewrite(path: &Path, updates: &BTreeMap<String, String>, clear: bool) -> Result<(), String> {
    let (header, old_header_size) =
        read_header(path).ok_or_else(|| "not a Windows Media Audio file".to_string())?;
    let objects = parse_objects(&header).ok_or_else(|| "invalid ASF header".to_string())?;
    let file_size = std::fs::metadata(path)
        .map_err(|e| e.to_string())?
        .len();
    if file_size < old_header_size {
        return Err("invalid ASF file size".into());
    }
    let body_len = file_size - old_header_size;

    let mut content: [String; 5] = Default::default();
    let mut had_content = false;
    for object in &objects {
        if is_guid(object, &CONTENT_DESCRIPTION_GUID) {
            if let Some(existing) = parse_content(object) {
                content = existing;
                had_content = true;
            }
        }
    }
    let content_keys = ["Title", "Author", "Copyright", "Description", "Rating"];
    for (slot, key) in content.iter_mut().zip(content_keys.iter().copied()) {
        if clear {
            slot.clear();
        } else if let Some(value) = updates.get(key) {
            *slot = value.clone();
        }
    }

    let mut new_objects: Vec<Vec<u8>> = Vec::with_capacity(objects.len() + 3);
    let mut extended = Vec::new();
    let mut had_extended = false;
    for object in objects {
        if is_guid(&object, &CONTENT_DESCRIPTION_GUID) {
            if !clear {
                new_objects.push(build_content(&content));
            }
        } else if is_guid(&object, &EXTENDED_CONTENT_GUID) {
            had_extended = true;
            if !clear {
                for item in parse_items(&object, false).unwrap_or_default() {
                    if !updates.contains_key(&item.name) {
                        extended.push(item);
                    }
                }
            }
        } else if is_guid(&object, &METADATA_LIBRARY_GUID) {
            if clear {
                continue;
            }
            let kept: Vec<Item> = parse_items(&object, true)
                .unwrap_or_default()
                .into_iter()
                .filter(|item| !updates.contains_key(&item.name))
                .collect();
            new_objects.push(build_library(&kept));
        } else {
            new_objects.push(object);
        }
    }
    if !clear {
        // Files without a Content Description still need one when a tag that
        // lives there (title, artist, ...) is saved, so other players see it.
        if !had_content && content_keys.iter().any(|key| updates.contains_key(*key)) {
            new_objects.push(build_content(&content));
        }
        for (name, value) in updates {
            if !value.is_empty() {
                extended.push(Item {
                    name: name.clone(),
                    typ: 0,
                    language: 0,
                    value: utf16_text(value),
                });
            }
        }
        if had_extended || !extended.is_empty() {
            new_objects.push(build_extended(&extended));
        }
    }

    let new_header_size = 30 + new_objects.iter().map(|o| o.len() as u64).sum::<u64>();
    let new_file_size = new_header_size + body_len;
    for object in &mut new_objects {
        if is_guid(object, &FILE_PROPERTIES_GUID) && object.len() >= 24 + 80 {
            // The File Properties object stores the total file size at
            // payload offset 16.
            put64(object, 24 + 16, new_file_size);
        }
    }

    let mut out = vec![0u8; 30];
    out[..16].copy_from_slice(&HEADER_GUID);
    put64(&mut out, 16, new_header_size);
    put32(&mut out, 24, new_objects.len() as u32);
    out[28] = 1;
    out[29] = 2;
    for object in &new_objects {
        out.extend_from_slice(object);
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut temp = path.to_path_buf();
    temp.set_extension(format!("tagrename-tmp-{}-{stamp}", std::process::id()));
    {
        let mut dst = File::create(&temp).map_err(|e| e.to_string())?;
        dst.write_all(&out).map_err(|e| e.to_string())?;
        let mut src = File::open(path).map_err(|e| e.to_string())?;
        src.seek(SeekFrom::Start(old_header_size))
            .map_err(|e| e.to_string())?;
        std::io::copy(&mut src, &mut dst).map_err(|e| e.to_string())?;
        dst.flush().map_err(|e| e.to_string())?;
        dst.sync_all().map_err(|e| e.to_string())?;
    }
    if let Ok(meta) = std::fs::metadata(path) {
        let _ = std::fs::set_permissions(&temp, meta.permissions());
    }
    match std::fs::rename(&temp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            let _ = std::fs::remove_file(path);
            std::fs::rename(&temp, path).map_err(|e| e.to_string())
        }
    }
}

/// Replace/add the named attributes. An empty value removes the attribute.
pub fn save(path: &Path, updates: &BTreeMap<String, String>) -> Result<(), String> {
    rewrite(path, updates, false)
}

/// Remove all ASF metadata objects.
pub fn clear(path: &Path) -> Result<(), String> {
    rewrite(path, &BTreeMap::new(), true)
}

#[cfg(test)]
fn assemble(objects: &[Vec<u8>], body: &[u8]) -> Vec<u8> {
    let header_size = 30 + objects.iter().map(|o| o.len() as u64).sum::<u64>();
    let mut out = vec![0u8; 30];
    out[..16].copy_from_slice(&HEADER_GUID);
    put64(&mut out, 16, header_size);
    put32(&mut out, 24, objects.len() as u32);
    out[28] = 1;
    out[29] = 2;
    for object in objects {
        out.extend_from_slice(object);
    }
    out.extend_from_slice(body);
    out
}

/// A small ASF file used by the tag round-trip tests.
#[cfg(test)]
pub fn fixture() -> Vec<u8> {
    fn file_properties() -> Vec<u8> {
        let mut o = FILE_PROPERTIES_GUID.to_vec();
        o.extend_from_slice(&[0u8; 8]);
        o.extend_from_slice(&[0u8; 16]); // file id
        o.resize(24 + 80, 0);
        put64(&mut o, 24 + 16, 0); // file size, fixed up by rewrite
        put64(&mut o, 24 + 40, 120 * 10_000_000); // two minutes
        put32(&mut o, 24 + 76, 192_000);
        let size = o.len() as u64;
        put64(&mut o, 16, size);
        o
    }

    fn stream_properties() -> Vec<u8> {
        let mut o = STREAM_PROPERTIES_GUID.to_vec();
        o.extend_from_slice(&[0u8; 8]);
        o.extend_from_slice(AUDIO_STREAM_GUIDS[0]);
        o.resize(24 + 54 + 18, 0);
        put32(&mut o, 24 + 40, 18); // WAVEFORMATEX size
        let at = 24 + 54;
        put16(&mut o, at, 0x0161);
        put16(&mut o, at + 2, 2);
        put32(&mut o, at + 4, 44_100);
        put32(&mut o, at + 8, 24_000);
        put16(&mut o, at + 12, 682);
        put16(&mut o, at + 14, 16);
        put16(&mut o, at + 16, 0);
        let size = o.len() as u64;
        put64(&mut o, 16, size);
        o
    }

    let mut updates = BTreeMap::new();
    updates.insert("album".to_string(), "Test Album".to_string());
    updates.insert("date".to_string(), "2024".to_string());
    updates.insert("track".to_string(), "3/12".to_string());

    let content = build_content(&[
        "Original Title".into(),
        "Original Artist".into(),
        String::new(),
        String::new(),
        String::new(),
    ]);
    let extended = build_extended(
        &updates
            .iter()
            .map(|(name, value)| Item {
                name: name.clone(),
                typ: 0,
                language: 0,
                value: utf16_text(value),
            })
            .collect::<Vec<_>>(),
    );
    let objects = vec![file_properties(), stream_properties(), content, extended];
    assemble(&objects, b"audio payload")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_asf_tags_and_audio_properties() {
        let info = read_fixture();
        assert_eq!(info.content[0], "Original Title");
        assert_eq!(info.content[1], "Original Artist");
        assert_eq!(info.items.get("album").map(String::as_str), Some("Test Album"));
        assert_eq!(info.items.get("track").map(String::as_str), Some("3/12"));
        assert_eq!(info.duration_secs, 120.0);
        assert_eq!(info.bitrate_kbps, 192);
        assert_eq!(info.sample_rate, 44_100);
        assert_eq!(info.channels, 2);
    }

    #[test]
    fn saving_updates_and_removes_asf_attributes() {
        let dir = std::env::temp_dir().join(format!("tagrename-asf-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("roundtrip.wma");
        std::fs::write(&path, fixture()).unwrap();

        let mut updates = BTreeMap::new();
        updates.insert("Title".to_string(), "New Title".to_string());
        updates.insert("artist".to_string(), "New Artist".to_string());
        updates.insert("album".to_string(), String::new());
        save(&path, &updates).unwrap();

        let info = read(&path).unwrap();
        assert_eq!(info.content[0], "New Title");
        assert_eq!(info.items.get("Title").map(String::as_str), Some("New Title"));
        assert_eq!(info.items.get("artist").map(String::as_str), Some("New Artist"));
        assert!(!info.items.contains_key("album"));
        assert_eq!(info.duration_secs, 120.0);
        assert!(std::fs::metadata(&path).unwrap().len() > 30);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saving_adds_a_missing_content_description() {
        let objects: Vec<Vec<u8>> = parse_objects(&fixture())
            .unwrap()
            .into_iter()
            .filter(|object| !is_guid(object, &CONTENT_DESCRIPTION_GUID))
            .collect();
        let dir = std::env::temp_dir().join(format!("tagrename-asf-content-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("no-content.wma");
        std::fs::write(&path, assemble(&objects, b"audio payload")).unwrap();
        assert!(read(&path).unwrap().content[0].is_empty());

        let mut updates = BTreeMap::new();
        updates.insert("Title".to_string(), "Saved Title".to_string());
        save(&path, &updates).unwrap();

        let info = read(&path).unwrap();
        assert_eq!(info.content[0], "Saved Title");
        assert_eq!(info.items.get("Title").map(String::as_str), Some("Saved Title"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn read_fixture() -> Info {
        let dir = std::env::temp_dir().join(format!("tagrename-asf-read-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("read.wma");
        std::fs::write(&path, fixture()).unwrap();
        let info = read(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        info
    }
}
