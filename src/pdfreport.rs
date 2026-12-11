//! The PDF report: an overview page, then one page per assembly with its
//! preview picture, what is in the zip and what is missing. Written in the
//! app's language next to the zips (the text report stays as well).
//!
//! The pages are first laid out as lists of drawing operations, so that the
//! footer can say "Page n of N", and then drawn with krilla.

use crate::gui::{fmt_bytes, fmt_dims, FONT_LIGHT, FONT_MONO, FONT_REGULAR, FONT_SEMI};
use crate::i18n::{t, tf, tn};
use crate::pack::{rel_to, Format, Report, RunResult};
use crate::swfile;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::text::{Font, TextDirection};
use krilla::{Data, Document};
use skrifa::instance::{LocationRef, Size as FontSize};
use skrifa::{FontRef, MetadataProvider};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

// A4 in points.
const W: f32 = 595.28;
const H: f32 = 841.89;
const M: f32 = 42.0;
const TOP: f32 = 42.0;
/// Content stops here; the footer is below.
const BOTTOM: f32 = H - 56.0;
const CW: f32 = W - 2.0 * M;

type Rgb = (u8, u8, u8);
const T1: Rgb = (0x16, 0x16, 0x16);
const T2: Rgb = (0x52, 0x52, 0x52);
const LINE: Rgb = (0xe0, 0xe0, 0xe0);
const THUMB_BG: Rgb = (0xf4, 0xf4, 0xf4);
const RED: Rgb = (0xda, 0x1e, 0x28);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum F {
    Regular,
    Semi,
    Light,
    Mono,
}

#[derive(Clone, Copy)]
enum Tone {
    Green,
    Red,
    Blue,
}

impl Tone {
    fn colors(self) -> (Rgb, Rgb) {
        match self {
            Tone::Green => ((0xa7, 0xf0, 0xba), (0x0e, 0x60, 0x27)),
            Tone::Red => ((0xff, 0xd7, 0xd9), (0xa2, 0x19, 0x1f)),
            Tone::Blue => ((0xd0, 0xe2, 0xff), (0x00, 0x43, 0xce)),
        }
    }
}

enum Op {
    /// `y` is the baseline.
    Text { x: f32, y: f32, size: f32, font: F, color: Rgb, text: String },
    Rect { x: f32, y: f32, w: f32, h: f32, color: Rgb, radius: f32 },
    Image { x: f32, y: f32, w: f32, h: f32, img: usize },
}

/// Text widths, from the font's advance widths (no kerning: close enough to
/// decide where to wrap or cut).
struct Measure {
    fonts: HashMap<F, FontRef<'static>>,
}

impl Measure {
    fn new() -> Option<Self> {
        let mut fonts = HashMap::new();
        for (f, b) in [(F::Regular, FONT_REGULAR), (F::Semi, FONT_SEMI), (F::Light, FONT_LIGHT), (F::Mono, FONT_MONO)] {
            fonts.insert(f, FontRef::new(b).ok()?);
        }
        Some(Measure { fonts })
    }

    fn width(&self, f: F, size: f32, s: &str) -> f32 {
        let font = &self.fonts[&f];
        let cm = font.charmap();
        let gm = font.glyph_metrics(FontSize::new(size), LocationRef::default());
        s.chars().map(|c| cm.map(c).and_then(|g| gm.advance_width(g)).unwrap_or(size * 0.5)).sum()
    }

    /// `s` cut at the end with "…" to fit `w`.
    fn fit(&self, f: F, size: f32, s: &str, w: f32) -> String {
        if self.width(f, size, s) <= w {
            return s.to_string();
        }
        let mut out: String = s.to_string();
        while !out.is_empty() && self.width(f, size, &format!("{out}…")) > w {
            out.pop();
        }
        format!("{}…", out.trim_end())
    }

    /// `s` cut at the start with "…" to fit `w` (for paths: the end matters most).
    fn fit_start(&self, f: F, size: f32, s: &str, w: f32) -> String {
        if self.width(f, size, s) <= w {
            return s.to_string();
        }
        let mut chars: Vec<char> = s.chars().collect();
        while !chars.is_empty() && self.width(f, size, &format!("…{}", chars.iter().collect::<String>())) > w {
            chars.remove(0);
        }
        format!("…{}", chars.iter().collect::<String>())
    }

    /// `s` broken into lines no wider than `w`.
    fn wrap(&self, f: F, size: f32, s: &str, w: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in s.split(' ') {
            let cand = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.width(f, size, &cand) <= w {
                line = cand;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            // A word longer than the line (a long path): break it anywhere.
            let mut part = String::new();
            for c in word.chars() {
                part.push(c);
                if self.width(f, size, &part) > w {
                    part.pop();
                    lines.push(std::mem::take(&mut part));
                    part.push(c);
                }
            }
            line = part;
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }
}

/// Builds the pages.
struct Layout<'a> {
    m: &'a Measure,
    pages: Vec<Vec<Op>>,
    images: Vec<Vec<u8>>,
    y: f32,
    /// Right-hand text of the page header ("Pack report", "Package 2 of 5").
    header: String,
}

impl<'a> Layout<'a> {
    fn page(&mut self, header: &str) {
        self.header = header.to_string();
        self.pages.push(Vec::new());
        self.y = TOP;
        self.text(M, 9.0, F::Semi, T1, "SW Pack");
        let hw = self.m.width(F::Regular, 9.0, header);
        self.text(W - M - hw, 9.0, F::Regular, T2, header);
        self.y += 9.0 * 1.4 + 18.0;
    }

    /// Room for `h` more points, or a new page with the same header.
    fn need(&mut self, h: f32) {
        if self.y + h > BOTTOM {
            let hd = self.header.clone();
            self.page(&hd);
        }
    }

    fn op(&mut self, op: Op) {
        self.pages.last_mut().expect("a page").push(op);
    }

    /// One line of text whose top is at `self.y` (does not move `y`).
    fn text(&mut self, x: f32, size: f32, font: F, color: Rgb, s: &str) {
        let y = self.y + size * 1.0;
        self.op(Op::Text { x, y, size, font, color, text: s.to_string() });
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgb) {
        self.op(Op::Rect { x, y, w, h, color, radius: 0.0 });
    }

    fn hline(&mut self, y: f32, color: Rgb, width: f32) {
        self.rect(M, y, CW, width, color);
    }

    /// Wrapped text, moving `y` below it.
    fn para(&mut self, x: f32, w: f32, size: f32, font: F, color: Rgb, s: &str) {
        let lines = self.m.wrap(font, size, s, w);
        for l in lines {
            self.need(size * 1.5);
            self.text(x, size, font, color, &l);
            self.y += size * 1.5;
        }
    }

    fn heading(&mut self, s: &str) {
        self.need(12.0 * 1.4 + 40.0);
        self.text(M, 12.0, F::Semi, T1, s);
        self.y += 12.0 * 1.4 + 6.0;
    }

    /// A tag (pill) with its left edge at `x`, vertically centred on `cy`. Returns its width.
    fn tag(&mut self, x: f32, cy: f32, s: &str, tone: Tone, max_w: f32) -> f32 {
        let size = 7.5;
        let s = self.m.fit(F::Regular, size, s, max_w - 12.0);
        let w = self.m.width(F::Regular, size, &s) + 12.0;
        let h = 13.5;
        let (bg, fg) = tone.colors();
        self.op(Op::Rect { x, y: cy - h / 2.0, w, h, color: bg, radius: h / 2.0 });
        self.op(Op::Text { x: x + 6.0, y: cy + size * 0.36, size, font: F::Regular, color: fg, text: s });
        w
    }

    /// A key-value row: key in the left column, value wrapped on the right.
    fn kv(&mut self, x: f32, w: f32, key: &str, value: &str, mono: bool) {
        let size = 9.0;
        let kw = 105.0;
        let (f, vs) = if mono { (F::Mono, 8.25) } else { (F::Regular, size) };
        let lines = self.m.wrap(f, vs, value, w - kw);
        let h = lines.len().max(1) as f32 * size * 1.45 + 9.0;
        self.need(h);
        let top = self.y;
        self.y += 4.5;
        self.text(x, size, F::Regular, T2, key);
        for l in &lines {
            self.text(x + kw, vs, f, T1, l);
            self.y += size * 1.45;
        }
        self.y = top + h;
        self.rect(x, self.y - 0.75, w, 0.75, LINE);
    }

    /// A preview picture fitted into the box, on a light background.
    fn thumb(&mut self, x: f32, y: f32, w: f32, h: f32, png: Option<&Vec<u8>>, label: bool) {
        self.rect(x, y, w, h, THUMB_BG);
        match png.and_then(|p| png_size(p).map(|s| (p, s))) {
            Some((p, (pw, ph))) => {
                let s = (w / pw as f32).min(h / ph as f32);
                let (iw, ih) = (pw as f32 * s, ph as f32 * s);
                let idx = match self.images.iter().position(|i| i == p) {
                    Some(i) => i,
                    None => {
                        self.images.push(p.clone());
                        self.images.len() - 1
                    }
                };
                self.op(Op::Image { x: x + (w - iw) / 2.0, y: y + (h - ih) / 2.0, w: iw, h: ih, img: idx });
            }
            None if label => {
                let s = t("pdf.preview_none");
                let tw = self.m.width(F::Regular, 8.25, &s);
                self.op(Op::Text { x: x + (w - tw) / 2.0, y: y + h / 2.0 + 3.0, size: 8.25, font: F::Regular, color: T2, text: s });
            }
            None => {}
        }
    }
}

/// Pictures of the missing files of `r`, drawn from the 3D data stored in the
/// assemblies that use them, as PNG (same order as `r.missing`).
fn missing_pictures(r: &Report) -> Vec<Option<Vec<u8>>> {
    use crate::model::{render, Graphics, Tree};
    let mut out: Vec<Option<Vec<u8>>> = vec![None; r.missing.len()];
    let mut parents: Vec<&PathBuf> = r.missing.iter().map(|m| &m.1).collect();
    parents.sort();
    parents.dedup();
    for parent in parents {
        let Ok(bytes) = std::fs::read(parent) else { continue };
        let (Some(tree), Some(g)) = (Tree::from_file(&bytes), Graphics::from_file(&bytes)) else { continue };
        drop(bytes);
        for (i, (saved, p)) in r.missing.iter().enumerate() {
            if p != parent {
                continue;
            }
            let Some(mesh) = g.mesh(&tree, saved) else { continue };
            let (w, h) = (400u32, 300u32);
            let rgba = render(&mesh, w as usize, h as usize);
            let Some(img) = image::RgbaImage::from_raw(w, h, rgba) else { continue };
            let mut png = Vec::new();
            if image::DynamicImage::ImageRgba8(img).to_rgb8().write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).is_ok() {
                out[i] = Some(png);
            }
        }
    }
    out
}

/// Width and height from a PNG header.
fn png_size(p: &[u8]) -> Option<(u32, u32)> {
    if p.len() < 24 || !p.starts_with(b"\x89PNG") {
        return None;
    }
    let w = u32::from_be_bytes(p[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(p[20..24].try_into().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

fn preview(p: &Path) -> Option<Vec<u8>> {
    std::fs::read(p).ok().and_then(|b| swfile::preview_png(&b))
}

fn ext_is(p: &Path, e: &str) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e))
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

fn packed(r: &Report) -> bool {
    !r.zip_path.as_os_str().is_empty()
}

/// The name a package goes by: its zip, or the assembly if it was not packed.
fn package_name(r: &Report) -> String {
    if packed(r) {
        file_name(&r.zip_path)
    } else {
        r.top.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
    }
}

/// Same wording as the app's status tags.
fn status(r: &Report) -> (String, Tone) {
    let (s, tone) = if !r.missing.is_empty() {
        (tn("status.missing", r.missing.len(), &[]), Tone::Red)
    } else if !r.unreadable.is_empty() {
        (t("status.unreadable"), Tone::Red)
    } else if !r.name_clashes.is_empty() {
        (t("status.clash"), Tone::Red)
    } else if !r.ambiguous.is_empty() {
        (t("status.same_name"), Tone::Red)
    } else if !r.guessed.is_empty() {
        (t("status.old"), Tone::Blue)
    } else {
        (t("status.complete"), Tone::Green)
    };
    if packed(r) {
        (s, tone)
    } else {
        (tf("pdf.not_packed_tag", &[("why", &s.to_lowercase())]), Tone::Red)
    }
}

/// The folder part of a path as SolidWorks saved it (Windows or Unix style).
fn saved_dir(saved: &str) -> String {
    match saved.rfind(['\\', '/']) {
        Some(i) => saved[..i].to_string(),
        None => saved.to_string(),
    }
}

fn contents(r: &Report) -> String {
    let mut v = vec![tn("details.parts", r.part_count(), &[])];
    if r.sub_count() > 0 {
        v.push(tn("details.subs", r.sub_count(), &[]));
    }
    if !r.drawings.is_empty() {
        v.push(tn("details.drawings", r.drawings.len(), &[]));
    }
    v.join(", ")
}

/// What the report needs besides the run result.
pub struct Context<'a> {
    /// Folders searched, for showing paths relative to them.
    pub roots: &'a [PathBuf],
    /// The folder the assemblies were chosen from.
    pub project: Option<&'a Path>,
    /// Other folders looked in for missing files.
    pub extra: &'a [PathBuf],
    pub format: Format,
    pub lang: String,
}

/// Writes the PDF into the run folder. Returns its path and number of pages.
pub fn write(cx: &Context, res: &RunResult) -> Result<(PathBuf, usize), String> {
    let dir = res.run_dir.as_ref().ok_or("no run folder")?;
    let (bytes, pages) = render(cx, res)?;
    let path = dir.join(t("pdf.file"));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok((path, pages))
}

fn render(cx: &Context, res: &RunResult) -> Result<(Vec<u8>, usize), String> {
    let m = Measure::new().ok_or("font")?;
    let mut l = Layout { m: &m, pages: Vec::new(), images: Vec::new(), y: TOP, header: String::new() };
    let stamp = res.run_dir.as_ref().map(|d| file_name(d)).unwrap_or_default();
    let rel = |p: &Path| rel_to(cx.roots, p);
    let previews: Vec<Option<Vec<u8>>> = res.reports.iter().map(|r| preview(&r.top)).collect();

    // ---- overview
    let done: Vec<&Report> = res.reports.iter().filter(|r| packed(r)).collect();
    let not_packed = res.reports.len() - done.len();
    l.page(&t("pdf.header"));
    l.text(M, 24.0, F::Light, T1, &tn("pdf.title", done.len(), &[]));
    l.y += 24.0 * 1.3 + 4.0;
    let mut sub = vec![stamp.clone()];
    if not_packed > 0 {
        sub.push(tn("pdf.not_packed", not_packed, &[]));
    }
    if res.stopped {
        sub.push(t("pdf.stopped"));
    }
    l.para(M, CW, 10.5, F::Regular, T2, &sub.join(" · "));
    l.y += 16.0;
    let fmt = match cx.format {
        Format::Onshape => t("pdf.format_flat"),
        Format::PackAndGo => t("pdf.format_pg"),
    };
    l.kv(M, CW, &t("pdf.format"), &fmt, false);
    if let Some(p) = cx.project {
        l.kv(M, CW, &t("pdf.from"), &p.display().to_string(), true);
    }
    let also = t("pdf.also");
    for (i, e) in cx.extra.iter().enumerate() {
        l.kv(M, CW, if i == 0 { &also } else { "" }, &e.display().to_string(), true);
    }
    if let Some(d) = &res.run_dir {
        l.kv(M, CW, &t("done.saved_in"), &d.display().to_string(), true);
    }
    let files: usize = done.iter().map(|r| r.included.len() + r.drawings.len()).sum();
    let bytes: u64 = done.iter().map(|r| r.bytes).sum();
    l.kv(M, CW, &t("pdf.total"), &format!("{}, {}", tn("details.files", files, &[]), fmt_bytes(bytes)), false);
    l.y += 24.0;

    // Packages table: picture, name, files, size, status.
    l.heading(&t("pdf.packages"));
    l.hline(l.y, T1, 0.75);
    let row_h = 38.0;
    let (c_files, c_size, c_tag) = (M + CW - 255.0, M + CW - 195.0, M + CW - 130.0);
    for (i, r) in res.reports.iter().enumerate() {
        if l.y + row_h > BOTTOM {
            let hd = l.header.clone();
            l.page(&hd);
            l.hline(l.y, T1, 0.75);
        }
        let top = l.y;
        l.thumb(M, top + 5.0, 42.0, 28.0, previews[i].as_ref(), false);
        let cy = top + row_h / 2.0;
        let name = m.fit(F::Regular, 9.0, &package_name(r), c_files - (M + 54.0) - 8.0);
        l.op(Op::Text { x: M + 54.0, y: cy + 3.2, size: 9.0, font: F::Regular, color: T1, text: name });
        if packed(r) {
            let f = tn("details.files", r.included.len() + r.drawings.len(), &[]);
            l.op(Op::Text { x: c_files, y: cy + 3.0, size: 8.25, font: F::Mono, color: T1, text: f });
            l.op(Op::Text { x: c_size, y: cy + 3.0, size: 8.25, font: F::Mono, color: T1, text: fmt_bytes(r.bytes) });
        } else {
            for x in [c_files, c_size] {
                l.op(Op::Text { x, y: cy + 3.0, size: 8.25, font: F::Mono, color: T2, text: "–".into() });
            }
        }
        let (s, tone) = status(r);
        l.tag(c_tag, cy, &s, tone, M + CW - c_tag);
        l.y = top + row_h;
        l.hline(l.y - 0.75, LINE, 0.75);
    }

    // Missing files, grouped by the folder they were last saved in.
    let mut groups: HashMap<String, std::collections::HashSet<String>> = HashMap::new();
    for r in &res.reports {
        for (saved, _) in &r.missing {
            groups.entry(saved_dir(saved)).or_default().insert(saved.to_lowercase());
        }
    }
    if !groups.is_empty() {
        let mut g: Vec<(String, usize)> = groups.into_iter().map(|(d, s)| (d, s.len())).collect();
        g.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        l.y += 24.0;
        l.heading(&t("pdf.missing"));
        l.para(M, CW, 9.0, F::Regular, T2, &t("pdf.missing_help"));
        l.y += 4.0;
        for (d, n) in g {
            l.need(22.0);
            let top = l.y;
            let c = tn("details.files", n, &[]);
            let cw = m.width(F::Regular, 9.0, &c);
            let d = m.fit_start(F::Mono, 8.25, &d, CW - cw - 16.0);
            l.op(Op::Text { x: M, y: top + 14.0, size: 8.25, font: F::Mono, color: T1, text: d });
            l.op(Op::Text { x: M + CW - cw, y: top + 14.0, size: 9.0, font: F::Regular, color: T1, text: c });
            l.y = top + 22.0;
            l.hline(l.y - 0.75, LINE, 0.75);
        }
    }

    // ---- one page per package
    let total = res.reports.len();
    for (i, r) in res.reports.iter().enumerate() {
        l.page(&tf("pdf.package_n", &[("n", &(i + 1)), ("total", &total)]));
        let top = l.y;
        let (pw, ph) = (225.0, 169.0);
        l.thumb(M, top, pw, ph, previews[i].as_ref(), true);
        let x = M + pw + 18.0;
        let w = M + CW - x;
        let name_lines = m.wrap(F::Regular, 18.0, &package_name(r), w);
        for nl in name_lines.iter().take(2) {
            l.text(x, 18.0, F::Regular, T1, nl);
            l.y += 18.0 * 1.3;
        }
        l.y += 4.0;
        let (s, tone) = status(r);
        let cy = l.y + 7.0;
        l.tag(x, cy, &s, tone, w);
        l.y += 13.5 + 10.0;
        l.kv(x, w, &t("pdf.assembly"), &rel(&r.top), false);
        l.kv(x, w, &t("pdf.contents"), &contents(r), false);
        if packed(r) {
            l.kv(x, w, &t("pdf.size"), &fmt_bytes(r.bytes), false);
        }
        if let Some(p) = cx.project.filter(|_| !cx.extra.is_empty()) {
            let outside = r.included.iter().chain(&r.drawings).filter(|f| !f.starts_with(p)).count();
            l.kv(x, w, &t("pdf.other_folders"), &tn("details.files", outside, &[]), false);
        }
        l.y = l.y.max(top + ph) + 24.0;

        // What to check: missing files and other problems.
        if !r.missing.is_empty() {
            // Every missing file with a picture drawn from the stored 3D data,
            // its size and how many are used. Largest first.
            l.heading(&tf("details.missing_section", &[("n", &tn("details.files", r.missing.len(), &[]))]));
            l.para(M, CW, 9.0, F::Regular, T2, &t("pdf.missing_pics_help"));
            l.y += 6.0;
            let pics = missing_pictures(r);
            let cols = 4usize;
            let gap = 12.0;
            let tw = (CW - (cols - 1) as f32 * gap) / cols as f32;
            let th = tw * 0.75;
            let cell_h = th + 4.0 + 4.0 * 11.5 + 14.0;
            let order = r.missing_by_size();
            for row in order.chunks(cols) {
                l.need(cell_h);
                let top = l.y;
                for (k, &i) in row.iter().enumerate() {
                    let x = M + k as f32 * (tw + gap);
                    l.rect(x, top, tw, 2.0, RED);
                    l.thumb(x, top + 2.0, tw, th, pics[i].as_ref(), true);
                    let saved = &r.missing[i].0;
                    let name = saved.rsplit(['\\', '/']).next().unwrap_or(saved).to_string();
                    let mut y = top + 2.0 + th + 12.0;
                    let n = m.fit(F::Semi, 8.25, &name, tw);
                    l.op(Op::Text { x, y, size: 8.25, font: F::Semi, color: T1, text: n });
                    if let Some(inf) = r.missing_info[i].as_ref() {
                        if let Some(d) = inf.size_mm {
                            y += 11.5;
                            let d = m.fit(F::Mono, 7.5, &fmt_dims(d), tw);
                            l.op(Op::Text { x, y, size: 7.5, font: F::Mono, color: T1, text: d });
                        }
                        let what = if inf.asm {
                            tf("details.sub", &[("files", &tn("details.files", inf.files_below, &[]))])
                        } else if !inf.config.is_empty() && inf.config != "Default" {
                            tf("details.config", &[("c", &inf.config)])
                        } else {
                            t("details.part")
                        };
                        y += 11.5;
                        let w = m.fit(F::Regular, 7.5, &format!("{} · {}", tn("details.count", inf.count, &[]), what), tw);
                        l.op(Op::Text { x, y, size: 7.5, font: F::Regular, color: T2, text: w });
                    }
                    y += 11.5;
                    let dir = m.fit_start(F::Mono, 7.0, &saved_dir(saved), tw);
                    l.op(Op::Text { x, y, size: 7.0, font: F::Mono, color: T2, text: dir });
                }
                l.y = top + cell_h;
            }
            l.y += 12.0;
        }
        let mut check: Vec<(String, String)> = Vec::new();
        for (p, why) in &r.unreadable {
            check.push((file_name(p), why.clone()));
        }
        for (a, b) in &r.name_clashes {
            check.push((file_name(a), format!("{} · {}", t("status.clash"), rel(b))));
        }
        for (saved, _, cands) in &r.ambiguous {
            let name = saved.rsplit(['\\', '/']).next().unwrap_or(saved).to_string();
            check.push((name, format!("{} · {}", t("status.same_name"), cands.len())));
        }
        if !check.is_empty() {
            l.heading(&t("pdf.check"));
            l.hline(l.y, T1, 0.75);
            for (name, why) in check {
                l.need(20.0);
                let top = l.y;
                let nw = (CW * 0.42).min(m.width(F::Mono, 8.25, &name) + 12.0);
                let n = m.fit(F::Mono, 8.25, &name, nw - 12.0);
                l.op(Op::Text { x: M, y: top + 13.0, size: 8.25, font: F::Mono, color: T1, text: n });
                let why = m.fit_start(F::Regular, 8.25, &why, CW - nw);
                l.op(Op::Text { x: M + nw, y: top + 13.0, size: 8.25, font: F::Regular, color: T2, text: why });
                l.y = top + 20.0;
                l.hline(l.y - 0.75, LINE, 0.75);
            }
            l.y += 24.0;
        }

        if !packed(r) {
            continue;
        }
        // Files in the zip, as many as fit above the sub-assemblies.
        let subs: Vec<&PathBuf> = r.included.iter().skip(1).filter(|p| ext_is(p, "sldasm")).collect();
        let reserve = if subs.is_empty() { 0.0 } else { 140.0 };
        let all: Vec<&PathBuf> = r.included.iter().chain(&r.drawings).collect();
        l.heading(&t("pdf.files_in"));
        l.hline(l.y, T1, 0.75);
        let rh = 17.0;
        let room = ((BOTTOM - reserve - l.y) / rh).floor().max(6.0) as usize;
        let shown = if all.len() > room { room - 1 } else { all.len() };
        for (k, f) in all.iter().take(shown).enumerate() {
            l.need(rh);
            let top = l.y;
            let kind = if k == 0 {
                t("pdf.kind.top")
            } else if ext_is(f, "sldasm") {
                t("pdf.kind.sub")
            } else if ext_is(f, "slddrw") {
                t("pdf.kind.drawing")
            } else {
                t("pdf.kind.part")
            };
            let size = std::fs::metadata(f).map(|md| fmt_bytes(md.len())).unwrap_or_default();
            let sw = m.width(F::Mono, 8.25, &size);
            let name = m.fit(F::Mono, 8.25, &file_name(f), CW - 230.0);
            l.op(Op::Text { x: M, y: top + 12.0, size: 8.25, font: F::Mono, color: T1, text: name });
            l.op(Op::Text { x: M + CW - 220.0, y: top + 12.0, size: 8.25, font: F::Regular, color: T2, text: kind });
            l.op(Op::Text { x: M + CW - sw, y: top + 12.0, size: 8.25, font: F::Mono, color: T1, text: size });
            l.y = top + rh;
            l.hline(l.y - 0.75, LINE, 0.75);
        }
        if shown < all.len() {
            l.need(rh);
            l.text(M, 8.25, F::Regular, T2, &tf("pdf.files_more", &[("n", &(all.len() - shown))]));
            l.y += rh;
        }

        // Sub-assemblies with their pictures.
        if !subs.is_empty() {
            l.y += 20.0;
            l.need(12.0 * 1.4 + 6.0 + 100.0);
            l.heading(&t("pdf.subs"));
            let n = subs.len().min(4);
            let tw = (CW - 3.0 * 12.0) / 4.0;
            let th = tw * 0.75;
            let top = l.y;
            for (k, s) in subs.iter().take(n).enumerate() {
                let x = M + k as f32 * (tw + 12.0);
                let png = preview(s);
                l.thumb(x, top, tw, th, png.as_ref(), true);
                let name = m.fit(F::Semi, 8.25, &file_name(s), tw);
                l.op(Op::Text { x, y: top + th + 12.0, size: 8.25, font: F::Semi, color: T1, text: name });
                let size = std::fs::metadata(s).map(|md| fmt_bytes(md.len())).unwrap_or_default();
                l.op(Op::Text { x, y: top + th + 24.0, size: 8.25, font: F::Regular, color: T2, text: size });
            }
            l.y = top + th + 30.0;
            if subs.len() > n {
                l.text(M, 8.25, F::Regular, T2, &tf("pdf.subs_more", &[("n", &(subs.len() - n))]));
                l.y += 14.0;
            }
        }
    }

    // ---- draw
    let pages = l.pages;
    let images = l.images;
    let n_pages = pages.len();
    let font = |b: &'static [u8]| Font::new(Data::from(b), 0).ok_or("font");
    let fonts: HashMap<F, Font> = [(F::Regular, font(FONT_REGULAR)?), (F::Semi, font(FONT_SEMI)?), (F::Light, font(FONT_LIGHT)?), (F::Mono, font(FONT_MONO)?)].into_iter().collect();
    let images: Vec<Option<Image>> = images.into_iter().map(|p| Image::from_png(Data::from(p), true).ok()).collect();
    let mut doc = Document::new();
    let ver = env!("CARGO_PKG_VERSION");
    doc.set_metadata(
        Metadata::new()
            .title(format!("SW Pack – {} {stamp}", t("pdf.header")))
            .creator(format!("SW Pack {ver}"))
            .language(cx.lang.clone()),
    );
    let foot_l = tf("pdf.footer", &[("ver", &ver), ("date", &stamp)]);
    for (pi, ops) in pages.iter().enumerate() {
        let mut page = doc.start_page_with(PageSettings::from_wh(W, H).ok_or("page size")?);
        let mut s = page.surface();
        let fill = |s: &mut krilla::surface::Surface, c: Rgb| {
            s.set_fill(Some(Fill { paint: rgb::Color::new(c.0, c.1, c.2).into(), ..Default::default() }));
        };
        let text = |s: &mut krilla::surface::Surface, x: f32, y: f32, size: f32, f: F, c: Rgb, txt: &str| {
            fill(s, c);
            s.draw_text(Point::from_xy(x, y), fonts[&f].clone(), size, txt, false, TextDirection::Auto);
        };
        for op in ops {
            match op {
                Op::Text { x, y, size, font, color, text: tx } => text(&mut s, *x, *y, *size, *font, *color, tx),
                Op::Rect { x, y, w, h, color, radius } => {
                    let mut pb = PathBuilder::new();
                    if *radius > 0.0 {
                        rounded(&mut pb, *x, *y, *w, *h, *radius);
                    } else if let Some(r) = Rect::from_xywh(*x, *y, *w, *h) {
                        pb.push_rect(r);
                    }
                    if let Some(path) = pb.finish() {
                        fill(&mut s, *color);
                        s.draw_path(&path);
                    }
                }
                Op::Image { x, y, w, h, img } => {
                    if let (Some(Some(im)), Some(size)) = (images.get(*img), Size::from_wh(*w, *h)) {
                        s.push_transform(&Transform::from_translate(*x, *y));
                        s.draw_image(im.clone(), size);
                        s.pop();
                    }
                }
            }
        }
        // Footer.
        let fy = H - 30.0;
        fill(&mut s, LINE);
        if let Some(p) = Rect::from_xywh(M, fy - 14.0, CW, 0.75).and_then(|r| {
            let mut pb = PathBuilder::new();
            pb.push_rect(r);
            pb.finish()
        }) {
            s.draw_path(&p);
        }
        text(&mut s, M, fy, 7.5, F::Regular, T2, &foot_l);
        let right = tf("pdf.page", &[("n", &(pi + 1)), ("total", &n_pages)]);
        let rw = m.width(F::Regular, 7.5, &right);
        text(&mut s, W - M - rw, fy, 7.5, F::Regular, T2, &right);
        s.finish();
        page.finish();
    }
    let bytes = doc.finish().map_err(|e| format!("{e:?}"))?;
    Ok((bytes, n_pages))
}

fn rounded(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = 0.5523 * r;
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
}
