//! What an assembly knows about its components, also when their files are
//! missing: size, how many are used, configuration, and a picture.
//!
//! - `swXmlContents/COMPINSTANCETREE` has a `swModel` per component and
//!   configuration, with `swBoundingBox` (metres, min xyz then max xyz) and
//!   `swFileRef`, and a `swReference` per instance with `swModelRef` and
//!   `swTransform`. References inside a `swModel` element are the children of
//!   that sub-assembly.
//! - `Contents/DisplayLists` holds the graphics SolidWorks keeps for every
//!   part. After a UTF-16 record with the part's path come its faces. A face is
//!   the u32s `4, 8, 2, K` and K triangle strip lengths, then `12, 100, 2, N`
//!   and N points (3 × f32, part coordinates), then the same header and N
//!   normals. The data is not aligned.

use crate::swfile::{sections_where, xml_unescape};
use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Info {
    pub asm: bool,
    /// Outer size in mm, sorted as stored (x, y, z).
    pub size_mm: Option<[f32; 3]>,
    /// How many times it is used in the whole assembly.
    pub count: usize,
    pub config: String,
    /// Files below it (sub-assemblies only).
    pub files_below: usize,
}

impl Info {
    pub fn largest_mm(&self) -> f32 {
        self.size_mm.map(|s| s[0].max(s[1]).max(s[2])).unwrap_or(0.0)
    }
}

struct Model {
    config: String,
    file: String,
    bbox: Option<[f64; 6]>,
}

struct Ref {
    model: String,
    /// 3x3 rotation (row vectors) and translation: p' = p·R + T.
    rot: [[f64; 3]; 3],
    pos: [f64; 3],
    suppressed: bool,
}

#[derive(Default)]
pub struct Tree {
    /// The file id of the document itself (the first swFile).
    doc: String,
    files: HashMap<String, (bool, String)>,
    models: HashMap<String, Model>,
    /// Parent model id ("" = the document itself) → its references.
    children: HashMap<String, Vec<Ref>>,
}

fn attrs(s: &str) -> HashMap<String, String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"(\w+)="([^"]*)""#).unwrap());
    re.captures_iter(s).map(|c| (c[1].to_string(), c[2].to_string())).collect()
}

fn nums(s: &str) -> Vec<f64> {
    s.split_whitespace().filter_map(|x| x.parse().ok()).collect()
}

impl Tree {
    pub fn parse(xml: &str) -> Tree {
        static RE: OnceLock<Regex> = OnceLock::new();
        let re = RE.get_or_init(|| Regex::new(r"<(/?)(swFile|swModel|swReference)\b([^>]*?)(/?)>").unwrap());
        let mut t = Tree::default();
        let mut stack: Vec<String> = Vec::new();
        for c in re.captures_iter(xml) {
            let close = !c[1].is_empty();
            let selfc = !c[4].is_empty();
            match &c[2] {
                "swFile" if !close => {
                    let a = attrs(&c[3]);
                    if let (Some(id), Some(p)) = (a.get("id"), a.get("swPath")) {
                        let asm = a.get("swDocType").map(|d| d == "ASSEMBLY").unwrap_or(false);
                        if t.doc.is_empty() {
                            t.doc = id.clone();
                        }
                        t.files.insert(id.clone(), (asm, xml_unescape(p)));
                    }
                }
                "swModel" => {
                    if close {
                        stack.pop();
                        continue;
                    }
                    let a = attrs(&c[3]);
                    let Some(id) = a.get("id").cloned() else { continue };
                    let bbox = a.get("swBoundingBox").map(|b| nums(b)).filter(|v| v.len() == 6).map(|v| [v[0], v[1], v[2], v[3], v[4], v[5]]);
                    t.models.insert(
                        id.clone(),
                        Model {
                            config: a.get("swConfigurationName").cloned().unwrap_or_default(),
                            file: a.get("swFileRef").cloned().unwrap_or_default(),
                            bbox,
                        },
                    );
                    if !selfc {
                        stack.push(id);
                    }
                }
                "swReference" if !close => {
                    let a = attrs(&c[3]);
                    let Some(model) = a.get("swModelRef").cloned() else { continue };
                    let v = a.get("swTransform").map(|s| nums(s)).unwrap_or_default();
                    let (rot, pos) = if v.len() >= 15 {
                        ([[v[0], v[1], v[2]], [v[4], v[5], v[6]], [v[8], v[9], v[10]]], [v[12], v[13], v[14]])
                    } else {
                        ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3])
                    };
                    let suppressed = a.get("swSuppressed").map(|s| s == "YES").unwrap_or(false);
                    let parent = stack.last().cloned().unwrap_or_default();
                    t.children.entry(parent).or_default().push(Ref { model, rot, pos, suppressed });
                }
                _ => {}
            }
        }
        t
    }

    pub fn from_file(bytes: &[u8]) -> Option<Tree> {
        let s = sections_where(bytes, |n| n == "swXmlContents/COMPINSTANCETREE");
        let s = s.iter().max_by_key(|s| s.data.len())?;
        Some(Tree::parse(&String::from_utf8_lossy(&s.data)))
    }

    fn models_of(&self, saved_path: &str) -> Vec<&String> {
        let want = saved_path.to_lowercase();
        let mut ids: Vec<&String> = self
            .models
            .iter()
            .filter(|(_, m)| self.files.get(&m.file).map(|(_, p)| p.to_lowercase() == want).unwrap_or(false))
            .map(|(id, _)| id)
            .collect();
        ids.sort_by_key(|id| id.parse::<u64>().unwrap_or(u64::MAX));
        ids
    }

    /// How many times model `id` appears in the document.
    fn count(&self, id: &str, memo: &mut HashMap<String, usize>) -> usize {
        if let Some(&n) = memo.get(id) {
            return n;
        }
        memo.insert(id.to_string(), 0); // guards against loops
        let mut n = 0;
        let mut used = false;
        for (parent, refs) in &self.children {
            used |= refs.iter().any(|r| r.model == id);
            let k = refs.iter().filter(|r| r.model == id && !r.suppressed).count();
            if k > 0 {
                n += k * if parent.is_empty() { 1 } else { self.count(parent, memo) };
            }
        }
        if !used {
            n = 1; // the document's own model: nothing refers to it
        }
        memo.insert(id.to_string(), n);
        n
    }

    fn files_below(&self, id: &str, seen: &mut Vec<String>) {
        for r in self.children.get(id).map(|v| v.as_slice()).unwrap_or(&[]) {
            if let Some(m) = self.models.get(&r.model) {
                if !seen.contains(&m.file) {
                    seen.push(m.file.clone());
                }
                self.files_below(&r.model, seen);
            }
        }
    }

    /// What the document knows about the component saved at `saved_path`.
    pub fn info(&self, saved_path: &str) -> Option<Info> {
        let ids = self.models_of(saved_path);
        let first = self.models.get(*ids.first()?)?;
        let asm = self.files.get(&first.file).map(|f| f.0).unwrap_or(false);
        let mut memo = HashMap::new();
        let count = ids.iter().map(|id| self.count(id, &mut memo)).sum::<usize>().max(1);
        let size_mm = ids.iter().filter_map(|id| self.models[*id].bbox).max_by(|a, b| vol(a).total_cmp(&vol(b))).map(|b| {
            [((b[3] - b[0]) * 1000.0) as f32, ((b[4] - b[1]) * 1000.0) as f32, ((b[5] - b[2]) * 1000.0) as f32]
        });
        let mut configs: Vec<&str> = ids.iter().map(|id| self.models[*id].config.as_str()).collect();
        configs.dedup();
        let mut below = Vec::new();
        if asm {
            for id in &ids {
                self.files_below(id, &mut below);
            }
        }
        Some(Info { asm, size_mm, count, config: configs.join(", "), files_below: below.len() })
    }

    /// Outer size of the document itself: the box around its top-level
    /// components, in mm.
    pub fn own_size(&self) -> Option<[f32; 3]> {
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        let top = match self.children.get("") {
            Some(v) if !v.is_empty() => v.as_slice(),
            _ => self
                .models
                .iter()
                .filter(|(_, m)| m.file == self.doc)
                .find_map(|(id, _)| self.children.get(id))
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
        };
        for r in top {
            let Some(b) = self.models.get(&r.model).and_then(|m| m.bbox) else { continue };
            if r.suppressed {
                continue;
            }
            for c in 0..8 {
                let p = [b[if c & 1 == 0 { 0 } else { 3 }], b[if c & 2 == 0 { 1 } else { 4 }], b[if c & 4 == 0 { 2 } else { 5 }]];
                for j in 0..3 {
                    let v = p[0] * r.rot[0][j] + p[1] * r.rot[1][j] + p[2] * r.rot[2][j] + r.pos[j];
                    lo[j] = lo[j].min(v);
                    hi[j] = hi[j].max(v);
                }
            }
        }
        (lo[0] <= hi[0]).then(|| [((hi[0] - lo[0]) * 1000.0) as f32, ((hi[1] - lo[1]) * 1000.0) as f32, ((hi[2] - lo[2]) * 1000.0) as f32])
    }
}

fn vol(b: &[f64; 6]) -> f64 {
    (b[3] - b[0]).abs() * (b[4] - b[1]).abs() * (b[5] - b[2]).abs()
}

// ------------------------------------------------------------------ geometry

#[derive(Default)]
pub struct Mesh {
    pub tris: Vec<[[f32; 3]; 3]>,
    pub normals: Vec<[f32; 3]>,
}

/// The cached graphics of a document: kept unpacked so that several
/// pictures can be made from one read.
pub struct Graphics {
    data: Vec<u8>,
    /// Start of every UTF-16 ".sldprt" / ".sldasm" in `data`.
    names: Vec<usize>,
}

const HDR: [u8; 12] = [12, 0, 0, 0, 100, 0, 0, 0, 2, 0, 0, 0];

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    b.get(i..i + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn f32s(b: &[u8], i: usize, n: usize) -> Option<Vec<f32>> {
    let s = b.get(i..i + 4 * n)?;
    Some(s.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

fn find_from(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if from >= hay.len() || needle.is_empty() {
        return None;
    }
    let first = needle[0];
    let mut i = from;
    while i + needle.len() <= hay.len() {
        let p = hay[i..hay.len() - needle.len() + 1].iter().position(|&c| c == first)?;
        let j = i + p;
        if &hay[j..j + needle.len()] == needle {
            return Some(j);
        }
        i = j + 1;
    }
    None
}

impl Graphics {
    pub fn from_file(bytes: &[u8]) -> Option<Graphics> {
        let s = sections_where(bytes, |n| n == "Contents/DisplayLists");
        let data = s.into_iter().max_by_key(|s| s.data.len())?.data;
        let mut names = Vec::new();
        let low: [&[u8]; 2] = [b".sldprt", b".sldasm"];
        let mut i = 0;
        while i + 14 <= data.len() {
            if data[i] == b'.' && data[i + 1] == 0 {
                let ok = low.iter().any(|ext| (0..7).all(|k| data[i + 2 * k].to_ascii_lowercase() == ext[k] && data[i + 2 * k + 1] == 0));
                if ok {
                    names.push(i);
                    i += 14;
                    continue;
                }
            }
            i += 1;
        }
        Some(Graphics { data, names })
    }

    /// Faces stored for the part saved at `saved_path`, in part coordinates.
    fn part(&self, saved_path: &str) -> Vec<(Vec<u32>, Vec<f32>, Vec<f32>)> {
        let key: Vec<u8> = saved_path.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let d = &self.data;
        let Some(at) = find_from(d, &key, 0) else { return Vec::new() };
        let start = at + key.len();
        let end = self.names.iter().copied().find(|&p| p > start + 20).unwrap_or(d.len());
        let mut out = Vec::new();
        let mut p = find_from(&d[..end], &HDR, start);
        while let Some(h) = p {
            let n = u32_at(d, h + 12).unwrap_or(0) as usize;
            let pts = h + 16;
            let nxt = pts + 12 * n;
            if (3..4_000_000).contains(&n) && d.get(nxt..nxt + 12) == Some(&HDR[..]) && u32_at(d, nxt + 12) == Some(n as u32) {
                if let (Some(strips), Some(v), Some(nr)) = (strips_before(d, h, n), f32s(d, pts, 3 * n), f32s(d, nxt + 16, 3 * n)) {
                    out.push((strips, v, nr));
                }
                p = find_from(&d[..end], &HDR, nxt + 16 + 12 * n);
            } else {
                p = find_from(&d[..end], &HDR, h + 1);
            }
        }
        out
    }

    /// The picture geometry of a component, put together from its parts
    /// for a sub-assembly. None if nothing was stored.
    pub fn mesh(&self, tree: &Tree, saved_path: &str) -> Option<Mesh> {
        let id = tree.models_of(saved_path).first().map(|s| s.to_string())?;
        let mut m = Mesh::default();
        let id3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut cache: HashMap<String, Vec<(Vec<u32>, Vec<f32>, Vec<f32>)>> = HashMap::new();
        self.add(tree, &id, id3, [0.0; 3], &mut m, &mut cache, 0);
        (!m.tris.is_empty()).then_some(m)
    }

    #[allow(clippy::too_many_arguments)]
    fn add(&self, tree: &Tree, id: &str, rot: [[f64; 3]; 3], pos: [f64; 3], m: &mut Mesh, cache: &mut HashMap<String, Vec<(Vec<u32>, Vec<f32>, Vec<f32>)>>, depth: usize) {
        if depth > 32 || m.tris.len() > 3_000_000 {
            return;
        }
        let Some(model) = tree.models.get(id) else { return };
        let Some((asm, path)) = tree.files.get(&model.file) else { return };
        if !asm {
            let faces = cache.entry(path.clone()).or_insert_with(|| self.part(path));
            let tf = |p: [f32; 3]| -> [f32; 3] {
                let mut o = [0.0f32; 3];
                for (j, oj) in o.iter_mut().enumerate() {
                    *oj = (p[0] as f64 * rot[0][j] + p[1] as f64 * rot[1][j] + p[2] as f64 * rot[2][j] + pos[j]) as f32;
                }
                o
            };
            let tn = |p: [f32; 3]| -> [f32; 3] {
                let mut o = [0.0f32; 3];
                for (j, oj) in o.iter_mut().enumerate() {
                    *oj = (p[0] as f64 * rot[0][j] + p[1] as f64 * rot[1][j] + p[2] as f64 * rot[2][j]) as f32;
                }
                o
            };
            for (strips, v, nr) in faces.iter() {
                let pt = |i: usize| [v[3 * i], v[3 * i + 1], v[3 * i + 2]];
                let nn = |i: usize| [nr[3 * i], nr[3 * i + 1], nr[3 * i + 2]];
                let mut s = 0usize;
                for &l in strips {
                    let l = l as usize;
                    for k in 0..l.saturating_sub(2) {
                        let (a, b, c) = if k % 2 == 0 { (s + k, s + k + 1, s + k + 2) } else { (s + k + 1, s + k, s + k + 2) };
                        m.tris.push([tf(pt(a)), tf(pt(b)), tf(pt(c))]);
                        let (na, nb, nc) = (nn(a), nn(b), nn(c));
                        m.normals.push(tn([na[0] + nb[0] + nc[0], na[1] + nb[1] + nc[1], na[2] + nb[2] + nc[2]]));
                    }
                    s += l;
                }
            }
            return;
        }
        let refs = match tree.children.get(id) {
            Some(r) => r,
            None => return,
        };
        for r in refs {
            if r.suppressed {
                continue;
            }
            // child' = p·Rc + Tc, then ·R + T
            let mut nr = [[0.0; 3]; 3];
            for (i, row) in nr.iter_mut().enumerate() {
                for (j, x) in row.iter_mut().enumerate() {
                    *x = (0..3).map(|k| r.rot[i][k] * rot[k][j]).sum();
                }
            }
            let mut np = [0.0; 3];
            for (j, x) in np.iter_mut().enumerate() {
                *x = (0..3).map(|k| r.pos[k] * rot[k][j]).sum::<f64>() + pos[j];
            }
            self.add(tree, &r.model, nr, np, m, cache, depth + 1);
        }
    }
}

/// The strip lengths written just before a point list of `n` points:
/// `4, 8, 2, K, L1..LK` with L1 + … + LK = n.
fn strips_before(d: &[u8], h: usize, n: usize) -> Option<Vec<u32>> {
    let mut sum = 0usize;
    for k in 1..=4096usize {
        let q = h.checked_sub(4 * k)?;
        sum += u32_at(d, q)? as usize;
        if sum == n {
            let kk = u32_at(d, q.checked_sub(4)?)? as usize;
            let head = (u32_at(d, q.checked_sub(16)?)?, u32_at(d, q - 12)?, u32_at(d, q - 8)?);
            if kk == k && head == (4, 8, 2) {
                return (0..k).map(|i| u32_at(d, q + 4 * i)).collect();
            }
        }
        if sum > n {
            return None;
        }
    }
    None
}

// ------------------------------------------------------------------ drawing

/// Draws the mesh in the isometric view SolidWorks uses for its own
/// pictures (Y up), grey and shaded, on white. RGBA, `w` × `h`.
pub fn render(m: &Mesh, w: usize, h: usize) -> Vec<u8> {
    let mut img = vec![255u8; w * h * 4];
    if m.tris.is_empty() {
        return img;
    }
    // view: rotate 45° about Y, then tilt 35.26° about X (isometric)
    let (a, b) = (std::f32::consts::FRAC_PI_4, 35.264f32.to_radians());
    let view = |p: [f32; 3]| -> [f32; 3] {
        let x = p[0] * a.cos() + p[2] * a.sin();
        let z = -p[0] * a.sin() + p[2] * a.cos();
        let y = p[1];
        let y2 = y * b.cos() - z * b.sin();
        let z2 = y * b.sin() + z * b.cos();
        [x, y2, z2]
    };
    let tris: Vec<[[f32; 3]; 3]> = m.tris.iter().map(|t| [view(t[0]), view(t[1]), view(t[2])]).collect();
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for t in &tris {
        for p in t {
            if p[0].is_finite() && p[1].is_finite() {
                lo = [lo[0].min(p[0]), lo[1].min(p[1])];
                hi = [hi[0].max(p[0]), hi[1].max(p[1])];
            }
        }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if !(span > 0.0) {
        return img;
    }
    let sc = 0.88 * (w as f32 / (hi[0] - lo[0]).max(1e-9)).min(h as f32 / (hi[1] - lo[1]).max(1e-9));
    let (cx, cy) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
    let light = {
        let l = [-0.35f32, 0.75, 0.55];
        let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        [l[0] / n, l[1] / n, l[2] / n]
    };
    let mut zb = vec![f32::MIN; w * h];
    for (t, n) in tris.iter().zip(&m.normals) {
        let nv = view(*n);
        let len = (nv[0] * nv[0] + nv[1] * nv[1] + nv[2] * nv[2]).sqrt();
        let shade = if len > 0.0 { 0.38 + 0.62 * ((nv[0] * light[0] + nv[1] * light[1] + nv[2] * light[2]) / len).abs() } else { 0.6 };
        let col = [(138.0 * shade + 20.0) as u8, (144.0 * shade + 20.0) as u8, (166.0 * shade + 22.0) as u8];
        let px: [[f32; 3]; 3] = [0, 1, 2].map(|i| [(t[i][0] - cx) * sc + w as f32 / 2.0, h as f32 / 2.0 - (t[i][1] - cy) * sc, t[i][2]]);
        let x0 = px.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor().max(0.0) as isize;
        let x1 = px.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil().min(w as f32 - 1.0) as isize;
        let y0 = px.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor().max(0.0) as isize;
        let y1 = px.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil().min(h as f32 - 1.0) as isize;
        if x1 < x0 || y1 < y0 {
            continue;
        }
        let [p0, p1, p2] = px;
        let den = (p1[1] - p2[1]) * (p0[0] - p2[0]) + (p2[0] - p1[0]) * (p0[1] - p2[1]);
        if den.abs() < 1e-12 || !den.is_finite() {
            continue;
        }
        for y in y0..=y1 {
            let fy = y as f32 + 0.5;
            for x in x0..=x1 {
                let fx = x as f32 + 0.5;
                let w1 = ((p1[1] - p2[1]) * (fx - p2[0]) + (p2[0] - p1[0]) * (fy - p2[1])) / den;
                let w2 = ((p2[1] - p0[1]) * (fx - p2[0]) + (p0[0] - p2[0]) * (fy - p2[1])) / den;
                let w3 = 1.0 - w1 - w2;
                if w1 < 0.0 || w2 < 0.0 || w3 < 0.0 {
                    continue;
                }
                let z = w1 * p0[2] + w2 * p1[2] + w3 * p2[2];
                let i = y as usize * w + x as usize;
                if z > zb[i] {
                    zb[i] = z;
                    img[4 * i..4 * i + 3].copy_from_slice(&col);
                }
            }
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<swSolidWorks><swHeader>
<swFile id="3" swDocType="ASSEMBLY" swPath="D:\x\Top.SLDASM"/>
<swFile id="6" swDocType="ASSEMBLY" swPath="D:\x\Sub.SLDASM"/>
<swFile id="9" swDocType="PART" swPath="D:\x\Bolt.sldprt"/>
</swHeader><swModelList>
<swModel id="5" swName="Sub" swConfigurationName="Default" swFileRef="6" swBoundingBox="0 0 0 1 0.5 0.25">
<swReference id="20" swModelRef="8" swSuppressed="NO" swTransform="1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1"/>
<swReference id="21" swModelRef="8" swSuppressed="NO" swTransform="1 0 0 0 0 1 0 0 0 0 1 0 0.1 0 0 1"/>
</swModel>
<swModel id="8" swName="Bolt" swConfigurationName="M8" swFileRef="9" swBoundingBox="-0.004 -0.004 0 0.004 0.004 0.03"/>
</swModelList>
<swModel id="2" swName="Top" swConfigurationName="Default" swFileRef="3">
<swReference id="30" swModelRef="5" swSuppressed="NO" swTransform="1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1"/>
<swReference id="31" swModelRef="5" swSuppressed="NO" swTransform="1 0 0 0 0 1 0 0 0 0 1 0 2 0 0 1"/>
<swReference id="32" swModelRef="8" swSuppressed="YES" swTransform="1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1"/>
</swModel>
</swSolidWorks>"#;

    #[test]
    fn info_from_tree() {
        let t = Tree::parse(XML);
        let b = t.info(r"D:\x\bolt.SLDPRT").unwrap();
        assert!(!b.asm);
        assert_eq!(b.count, 4); // 2 in each of 2 sub-assemblies; the suppressed one not
        assert_eq!(b.config, "M8");
        let s = b.size_mm.unwrap();
        assert!((s[0] - 8.0).abs() < 0.01 && (s[2] - 30.0).abs() < 0.01);
        let s = t.info(r"D:\x\Sub.SLDASM").unwrap();
        assert!(s.asm);
        assert_eq!(s.count, 2);
        assert_eq!(s.files_below, 1);
        assert_eq!(s.largest_mm(), 1000.0);
        assert!(t.info(r"D:\x\Other.sldprt").is_none());
        let top = t.own_size().unwrap();
        assert!((top[0] - 3000.0).abs() < 0.01 && (top[1] - 500.0).abs() < 0.01);
    }

    fn face(pts: &[[f32; 3]]) -> Vec<u8> {
        let mut d = Vec::new();
        for v in [4u32, 8, 2, 1, pts.len() as u32] {
            d.extend(v.to_le_bytes());
        }
        for _ in 0..2 {
            d.extend(HDR);
            d.extend((pts.len() as u32).to_le_bytes());
            for p in pts {
                for c in p {
                    d.extend(c.to_le_bytes());
                }
            }
        }
        d
    }

    #[test]
    fn mesh_of_sub_assembly() {
        let t = Tree::parse(XML);
        let mut data = vec![7u8]; // unaligned on purpose
        data.extend(r"D:\x\Bolt.sldprt".encode_utf16().flat_map(|u| u.to_le_bytes()));
        data.extend([0u8; 30]);
        data.extend(face(&[[0.0, 0.0, 0.0], [0.01, 0.0, 0.0], [0.0, 0.01, 0.0], [0.01, 0.01, 0.0]]));
        data.extend(r"D:\x\Other.sldprt".encode_utf16().flat_map(|u| u.to_le_bytes()));
        data.extend(face(&[[5.0, 5.0, 5.0], [6.0, 5.0, 5.0], [5.0, 6.0, 5.0]]));
        let mut names = Vec::new();
        for (i, w) in data.windows(14).enumerate() {
            if w == ".sldprt".encode_utf16().flat_map(|u| u.to_le_bytes()).collect::<Vec<u8>>().as_slice() {
                names.push(i);
            }
        }
        let g = Graphics { data, names };
        let bolt = g.mesh(&t, r"D:\x\Bolt.sldprt").unwrap();
        assert_eq!(bolt.tris.len(), 2); // one strip of 4 points
        let sub = g.mesh(&t, r"D:\x\Sub.SLDASM").unwrap();
        assert_eq!(sub.tris.len(), 4); // two bolts
        assert!(sub.tris.iter().any(|t| (t[0][0] - 0.1).abs() < 1e-6)); // second one moved 0.1 m
        let img = render(&sub, 64, 48);
        assert_eq!(img.len(), 64 * 48 * 4);
        assert!(img.chunks_exact(4).any(|p| p[0] < 250)); // something was drawn
    }
}
