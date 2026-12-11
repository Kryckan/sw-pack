//! Reads the list of referenced component files from a SolidWorks document,
//! without SolidWorks. Works on the SolidWorks 2015+ file format.
//!
//! The file is a series of sections. Each section starts with the bytes
//! `14 00 06 00 08 00`, followed by: u32, u32, u32 compressed size,
//! u32 uncompressed size, u32 name length, the name (each byte has its two
//! nibbles swapped) and the raw-deflate data. The section
//! `swXmlContents/COMPINSTANCETREE` is an XML list of every component
//! (`<swFile swDocType=".." swPath=".."/>`).

use flate2::read::DeflateDecoder;
use regex::Regex;
use std::io::Read;
use std::sync::OnceLock;

const MARKER: [u8; 6] = [0x14, 0x00, 0x06, 0x00, 0x08, 0x00];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// The path as SolidWorks saved it (usually a Windows path).
    pub saved_path: String,
}

pub struct Section {
    #[allow(dead_code)]
    pub name: String,
    pub data: Vec<u8>,
}

fn u32_at(b: &[u8], i: usize) -> Option<usize> {
    b.get(i..i + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
}

/// All sections of the file that could be read.
pub fn sections(b: &[u8]) -> Vec<Section> {
    sections_where(b, |_| true)
}

/// The sections whose name passes `want`; the others are skipped without
/// being unpacked.
pub fn sections_where(b: &[u8], want: impl Fn(&str) -> bool) -> Vec<Section> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + MARKER.len() <= b.len() {
        let Some(pos) = find(&b[i..], &MARKER) else { break };
        let start = i + pos;
        i = start + 1;
        let (Some(csz), Some(usz), Some(nl)) =
            (u32_at(b, start + 14), u32_at(b, start + 18), u32_at(b, start + 22))
        else {
            continue;
        };
        if nl == 0 || nl > 1024 {
            continue;
        }
        let name_start = start + 26;
        let data_start = name_start + nl;
        let Some(data_end) = data_start.checked_add(csz) else { continue };
        if data_end > b.len() || usz > 512 * 1024 * 1024 {
            continue;
        }
        let name: String = b[name_start..data_start]
            .iter()
            .map(|x| x.rotate_left(4) as char)
            .collect();
        if !name.chars().all(|c| (' '..='~').contains(&c)) {
            continue;
        }
        if !want(&name) {
            i = data_end;
            continue;
        }
        let raw = &b[data_start..data_end];
        let data = if csz == usz {
            raw.to_vec()
        } else {
            let mut d = Vec::with_capacity(usz);
            if DeflateDecoder::new(raw).read_to_end(&mut d).is_err() {
                continue;
            }
            d
        };
        out.push(Section { name, data });
        i = data_end;
    }
    out
}

/// The 640x480 picture SolidWorks saves in the file, as PNG bytes.
pub fn preview_png(bytes: &[u8]) -> Option<Vec<u8>> {
    sections_where(bytes, |n| n == "PreviewPNG")
        .into_iter()
        .filter(|s| s.data.starts_with(b"\x89PNG"))
        .max_by_key(|s| s.data.len())
        .map(|s| s.data)
}

pub(crate) fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

pub(crate) fn xml_unescape(s: &str) -> String {
    static NUM: OnceLock<Regex> = OnceLock::new();
    let num = NUM.get_or_init(|| Regex::new(r"&#(x[0-9a-fA-F]+|[0-9]+);").unwrap());
    let s = num.replace_all(s, |c: &regex::Captures| {
        let v = &c[1];
        let n = if let Some(h) = v.strip_prefix('x') {
            u32::from_str_radix(h, 16).ok()
        } else {
            v.parse().ok()
        };
        n.and_then(char::from_u32).map(String::from).unwrap_or_default()
    });
    s.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Virtual components are stored inside the assembly itself
/// (SolidWorks writes them with a temp path containing `\VC~~\`).
pub fn is_virtual(path: &str) -> bool {
    path.contains("\\VC~~\\") || path.contains("/VC~~/")
}

pub fn has_sw_extension(path: &str) -> bool {
    let l = path.to_lowercase();
    l.ends_with(".sldprt") || l.ends_with(".sldasm")
}

/// Every external (non-virtual) component file referenced by a document.
/// `used_component_tree` tells whether the reliable component list was found;
/// if not, references were guessed from text strings in the file.
pub struct ReadResult {
    pub references: Vec<Reference>,
    pub used_component_tree: bool,
}

pub fn read_references(bytes: &[u8]) -> ReadResult {
    static SWFILE: OnceLock<Regex> = OnceLock::new();
    let swfile = SWFILE.get_or_init(|| Regex::new(r#"<swFile\b[^>]*?\bswPath="([^"]*)""#).unwrap());

    let mut refs: Vec<Reference> = Vec::new();
    let push = |p: String, refs: &mut Vec<Reference>| {
        if has_sw_extension(&p) && !is_virtual(&p) && !refs.iter().any(|r| r.saved_path == p) {
            refs.push(Reference { saved_path: p });
        }
    };

    let tree = sections_where(bytes, |n| n == "swXmlContents/COMPINSTANCETREE");
    if let Some(tree) = tree.iter().max_by_key(|s| s.data.len()) {
        let xml = String::from_utf8_lossy(&tree.data);
        // The first swFile is the document itself (possibly under an older name).
        for c in swfile.captures_iter(&xml).skip(1) {
            push(xml_unescape(&c[1]), &mut refs);
        }
        return ReadResult { references: refs, used_component_tree: true };
    }

    // Fallback: look for file names in UTF-16 and 8-bit text, both in the
    // raw file and in every readable section.
    let secs = sections(bytes);
    let mut blobs: Vec<&[u8]> = vec![bytes];
    blobs.extend(secs.iter().map(|s| s.data.as_slice()));
    for blob in blobs {
        for s in text_strings(blob) {
            push(s, &mut refs);
        }
    }
    // A bare name with no folder that is the tail of a longer name found
    // (e.g. "07.SLDPRT" inside "1-07.SLDPRT") is a fragment, not a reference.
    let names: Vec<String> = refs
        .iter()
        .map(|r| r.saved_path.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase())
        .collect();
    let refs = refs
        .into_iter()
        .filter(|r| {
            let p = r.saved_path.to_lowercase();
            if p.contains(['\\', '/']) {
                return true;
            }
            !names.iter().any(|n| n.len() > p.len() && n.ends_with(&p))
        })
        .collect();
    ReadResult { references: refs, used_component_tree: false }
}

/// Strings ending in .sldprt / .sldasm, as UTF-16LE or as 8-bit text.
fn text_strings(b: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let exts: [&[u8]; 2] = [b".sldprt", b".sldasm"];
    // 8-bit
    let lower: Vec<u8> = b.iter().map(|c| c.to_ascii_lowercase()).collect();
    for ext in exts {
        let mut i = 0;
        while let Some(p) = find(&lower[i..], ext) {
            let end = i + p + ext.len();
            let mut s = i + p;
            while s > 0 && is_path_byte(b[s - 1]) && (i + p - s) < 400 {
                s -= 1;
            }
            if s < i + p {
                let txt: String = b[s..end].iter().map(|&c| c as char).collect();
                out.push(trim_to_path(&txt));
            }
            i = end;
        }
    }
    // UTF-16LE
    for ext in ["sldprt", "sldasm"] {
        let pat: Vec<u8> = format!(".{ext}").bytes().flat_map(|c| [c, 0]).collect();
        let mut i = 0;
        while let Some(p) = find(&lower[i..], &pat) {
            let end = i + p + pat.len();
            let mut s = i + p;
            while s >= 2 && (i + p - s) < 800 {
                let u = u16::from_le_bytes([b[s - 2], b[s - 1]]);
                if u < 0x20 || u == 0xFFFF || matches!(u, 0x22 | 0x3C | 0x3E | 0x7C) {
                    break;
                }
                s -= 2;
            }
            if s < i + p && (end - s) % 2 == 0 {
                let units: Vec<u16> = b[s..end]
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                out.push(trim_to_path(&String::from_utf16_lossy(&units)));
            }
            i = end;
        }
    }
    out
}

fn is_path_byte(c: u8) -> bool {
    c >= 0x20 && !matches!(c, b'"' | b'<' | b'>' | b'|' | 0x7F)
}

/// Text before a drive letter or path start is noise; keep from there.
fn trim_to_path(s: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"([A-Za-z]:\\|\\\\)").unwrap());
    match re.find_iter(s).last() {
        Some(m) => s[m.start()..].to_string(),
        None => s.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unescape() {
        assert_eq!(xml_unescape("a&amp;b&#229;"), "a&bå");
    }
    #[test]
    fn virtual_detect() {
        assert!(is_virtual(r"C:\Users\x\AppData\Local\Temp\swx1\VC~~\A\P^A.sldprt"));
        assert!(!is_virtual(r"D:\x\A.sldprt"));
    }
}
