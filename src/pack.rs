//! Collects assemblies and everything they reference, and writes one zip per
//! assembly into `<destination>/<date time>/` (default destination: `export`
//! in the first search folder). Two zip formats:
//! - Onshape: flat, every file at the top of the zip, as Onshape's import expects.
//! - Pack and Go: folders kept, and the drawings of the assembly and its parts added.

use crate::resolve::{norm, resolve, FileIndex, Resolution};
use crate::swfile::{is_virtual, read_references};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub const EXPORT_DIR: &str = "export";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    /// Flat zip named like the top assembly, for Onshape.
    Onshape,
    /// Folders kept, drawings included, for opening in SolidWorks elsewhere.
    PackAndGo,
}

/// `p` shown relative to the search folder it is in. With several search
/// folders the folder's own name comes first.
pub fn rel_to(roots: &[PathBuf], p: &Path) -> String {
    for r in roots {
        if let Ok(rest) = p.strip_prefix(r) {
            if roots.len() == 1 {
                return rest.display().to_string();
            }
            let name = r.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| r.display().to_string());
            return Path::new(&name).join(rest).display().to_string();
        }
    }
    p.display().to_string()
}

#[derive(Default)]
pub struct Report {
    pub top: PathBuf,
    pub zip_path: PathBuf,
    pub included: Vec<PathBuf>,
    pub missing: Vec<(String, PathBuf)>,
    /// What the assembly that uses it knows about each missing file (same order).
    pub missing_info: Vec<Option<crate::model::Info>>,
    /// The same for the files that were found.
    pub info: HashMap<PathBuf, crate::model::Info>,
    /// Outer size of the top assembly in mm, if stored.
    pub top_size_mm: Option<[f32; 3]>,
    pub ambiguous: Vec<(String, PathBuf, Vec<PathBuf>)>,
    /// Different files with the same name: only the first fits in a flat zip.
    pub name_clashes: Vec<(PathBuf, PathBuf)>,
    pub guessed: Vec<PathBuf>,
    pub unreadable: Vec<(PathBuf, String)>,
    pub warnings: Vec<String>,
    /// Drawings of the included files (Pack and Go only).
    pub drawings: Vec<PathBuf>,
    /// Sum of the sizes of the included files and drawings.
    pub bytes: u64,
    /// Name for the zip, without .zip. Empty: the assembly's file name.
    pub zip_stem: String,
}

impl Report {
    pub fn part_count(&self) -> usize {
        self.included.iter().filter(|p| !is_asm(p)).count()
    }
    pub fn sub_count(&self) -> usize {
        self.included.iter().skip(1).filter(|p| is_asm(p)).count()
    }
    /// Everything that goes into the zip.
    pub fn files(&self) -> Vec<PathBuf> {
        self.included.iter().chain(self.drawings.iter()).cloned().collect()
    }

    /// Indexes into `missing`, largest first (unknown size last, then by name).
    pub fn missing_by_size(&self) -> Vec<usize> {
        let size = |i: usize| self.missing_info.get(i).and_then(|x| x.as_ref()).map(|x| x.largest_mm()).unwrap_or(-1.0);
        let mut v: Vec<usize> = (0..self.missing.len()).collect();
        v.sort_by(|&a, &b| size(b).total_cmp(&size(a)).then_with(|| self.missing[a].0.to_lowercase().cmp(&self.missing[b].0.to_lowercase())));
        v
    }

    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.ambiguous.is_empty() && self.name_clashes.is_empty()
            && self.unreadable.is_empty()
    }

    pub fn to_text(&self, roots: &[PathBuf]) -> String {
        let rel = |p: &Path| rel_to(roots, p);
        let mut s = String::new();
        let zip = self.zip_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "(not written)".into());
        s += &format!("Top assembly: {}\nZip: {zip}\nFiles in zip: {}\n", rel(&self.top), self.included.len() + self.drawings.len());
        s += if self.is_clean() { "Result: OK, all references found.\n" } else { "Result: CHECK THE PROBLEMS BELOW.\n" };
        if !self.missing.is_empty() {
            s += &format!("\nMISSING ({}) - not found in any search folder. Largest first.\nSize is the outer size stored in the assembly; \"saved in\" is where it was last saved.\n", self.missing.len());
            for i in self.missing_by_size() {
                let saved = &self.missing[i].0;
                let (dir, name) = match saved.rfind(['\\', '/']) {
                    Some(k) => (&saved[..k], &saved[k + 1..]),
                    None => ("(no folder)", saved.as_str()),
                };
                let mut line = format!("  {name}");
                if let Some(inf) = self.missing_info.get(i).and_then(|x| x.as_ref()) {
                    if let Some(sz) = inf.size_mm {
                        line += &format!("  {:.0} x {:.0} x {:.0} mm", sz[0], sz[1], sz[2]);
                    }
                    line += &format!("  {}x", inf.count);
                    if inf.asm {
                        line += &format!("  sub-assembly, {} files", inf.files_below);
                    }
                    if !inf.config.is_empty() && inf.config != "Default" {
                        line += &format!("  configuration {}", inf.config);
                    }
                }
                s += &format!("{line}\n      saved in: {dir}\n");
            }
        }
        if !self.ambiguous.is_empty() {
            s += &format!("\nAMBIGUOUS ({}) - several different files fit; the first was used:\n", self.ambiguous.len());
            for (saved, used, others) in &self.ambiguous {
                s += &format!("  {saved}\n      used:  {}\n", rel(used));
                for o in others {
                    s += &format!("      other: {}\n", rel(o));
                }
            }
        }
        if !self.name_clashes.is_empty() {
            s += "\nSAME NAME, DIFFERENT FILES - a flat zip holds only one of them:\n";
            for (kept, dropped) in &self.name_clashes {
                s += &format!("  kept:    {}\n  dropped: {}\n", rel(kept), rel(dropped));
            }
        }
        if !self.unreadable.is_empty() {
            s += "\nCOULD NOT READ:\n";
            for (p, e) in &self.unreadable {
                s += &format!("  {}: {e}\n", rel(p));
            }
        }
        if !self.guessed.is_empty() {
            s += "\nOLDER FILE FORMAT - references were guessed from text in these files, check the result:\n";
            for p in &self.guessed {
                s += &format!("  {}\n", rel(p));
            }
        }
        for w in &self.warnings {
            s += &format!("\nNote: {w}\n");
        }
        s += "\nIncluded files:\n";
        for p in &self.included {
            s += &format!("  {}\n", rel(p));
        }
        if !self.drawings.is_empty() {
            s += "\nIncluded drawings:\n";
            for p in &self.drawings {
                s += &format!("  {}\n", rel(p));
            }
        }
        s
    }
}

pub enum Event {
    Log(String),
    /// Checking or zipping assembly `n` (1-based) of `total`.
    Assembly { n: usize, total: usize, name: String },
    /// Adding file `n` (1-based) of `total` to the current zip.
    File { n: usize, total: usize, name: String, from: String, bytes: u64 },
}

pub struct RunResult {
    pub run_dir: Option<PathBuf>,
    pub report_path: Option<PathBuf>,
    pub reports: Vec<Report>,
    /// Assemblies left out because another selected assembly already uses them.
    pub skipped_sub: Vec<PathBuf>,
    /// The user stopped packing before every zip was written.
    pub stopped: bool,
    /// The PDF report and its number of pages (written by the app).
    pub pdf: Option<(PathBuf, usize)>,
    /// Why the PDF report could not be written.
    pub pdf_error: Option<String>,
}

impl RunResult {
    pub fn ok_count(&self) -> usize {
        self.reports.iter().filter(|r| r.is_clean()).count()
    }
}

/// Every .SLDASM under `folder`, sorted.
pub fn assemblies_in(folder: &Path, export_dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = walkdir::WalkDir::new(folder)
        .into_iter()
        .filter_entry(|e| e.path() != export_dir && !(e.depth() > 0 && e.file_name().to_string_lossy().starts_with('.')))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".sldasm") && !n.starts_with("~$")
        })
        .map(|e| e.into_path())
        .collect();
    v.sort_by_key(|p| p.to_string_lossy().to_lowercase());
    v
}

/// Reads every assembly in `tops` and finds the files it uses, searching
/// every folder in `roots`. Writes nothing.
/// `top_only`: leave out assemblies that another one in `tops` already uses.
pub fn check(roots: &[PathBuf], tops: &[PathBuf], top_only: bool, format: Format, ev: &mut dyn FnMut(Event)) -> RunResult {
    let skip: Vec<PathBuf> = roots.iter().map(|r| r.join(EXPORT_DIR)).collect();
    for r in roots {
        ev(Event::Log(format!("Searching {} for SolidWorks files…", r.display())));
    }
    let index = FileIndex::build(roots, &skip);
    ev(Event::Log(format!("Found {} part and assembly files.", index.file_count)));

    let mut reports: Vec<Report> = Vec::new();
    for (i, top) in tops.iter().enumerate() {
        let name = top.file_name().unwrap_or_default().to_string_lossy().to_string();
        ev(Event::Assembly { n: i + 1, total: tops.len(), name });
        let mut log = |l: String| ev(Event::Log(l));
        reports.push(collect(&index, top, format == Format::Onshape, &mut log));
    }

    let mut skipped_sub = Vec::new();
    if top_only && tops.len() > 1 {
        let used: HashSet<PathBuf> = reports
            .iter()
            .flat_map(|r| r.included.iter().filter(move |p| **p != r.top).cloned())
            .collect();
        let (keep, drop): (Vec<Report>, Vec<Report>) = reports.into_iter().partition(|r| !used.contains(&r.top));
        skipped_sub = drop.into_iter().map(|r| r.top).collect();
        reports = keep;
    }

    if format == Format::PackAndGo {
        add_drawings(&index, &mut reports, ev);
    }
    RunResult { run_dir: None, report_path: None, reports, skipped_sub, stopped: false, pdf: None, pdf_error: None }
}

/// Finds the drawings that show any file in each report and adds them.
fn add_drawings(index: &FileIndex, reports: &mut [Report], ev: &mut dyn FnMut(Event)) {
    let wanted: HashSet<&PathBuf> = reports.iter().flat_map(|r| r.included.iter()).collect();
    let mut shows: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    let total = index.drawings.len();
    ev(Event::Log(format!("Reading {total} drawings to find the ones that belong to these assemblies…")));
    for (i, d) in index.drawings.iter().enumerate() {
        ev(Event::Assembly { n: i + 1, total, name: d.file_name().unwrap_or_default().to_string_lossy().to_string() });
        let Ok(bytes) = std::fs::read(d) else {
            ev(Event::Log(format!("Could not read drawing {}", d.display())));
            continue;
        };
        for r in read_references(&bytes).references {
            if is_virtual(&r.saved_path) {
                continue;
            }
            let model = match resolve(index, &r.saved_path, d) {
                Resolution::Found(p) | Resolution::Ambiguous(p, _) => p,
                Resolution::Missing => continue,
            };
            if wanted.contains(&model) {
                let v = shows.entry(model).or_default();
                if !v.contains(d) {
                    v.push(d.clone());
                }
            }
        }
    }
    for rep in reports.iter_mut() {
        let mut ds: Vec<PathBuf> = rep.included.iter().filter_map(|f| shows.get(f)).flatten().cloned().collect();
        ds.sort();
        ds.dedup();
        rep.bytes += ds.iter().map(|d| std::fs::metadata(d).map(|m| m.len()).unwrap_or(0)).sum::<u64>();
        rep.drawings = ds;
    }
    let n: usize = reports.iter().map(|r| r.drawings.len()).sum();
    ev(Event::Log(format!("Added {n} drawings.")));
}

/// A zip name typed by the user, made safe as a file name on every system:
/// no folder separators or reserved characters, no trailing dots or spaces,
/// and no ".zip" at the end (it is added when writing).
pub fn clean_zip_stem(s: &str) -> String {
    let s = s.trim();
    let n = s.len();
    let s = if n >= 4 && s.is_char_boundary(n - 4) && s[n - 4..].eq_ignore_ascii_case(".zip") { &s[..n - 4] } else { s };
    let s: String = s.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '_' } else { c }).collect();
    s.trim_end_matches(['.', ' ']).trim().to_string()
}

/// Writes one zip per report into a new folder `<dest>/<date time>/`
/// (default `dest`: `export` in the first search folder) and `export_report.txt` beside them.
/// `only_complete`: skip reports with problems (they stay in the report).
/// `stop`: set it to stop after the current file; finished zips stay.
pub fn write(
    roots: &[PathBuf],
    res: &mut RunResult,
    dest: Option<&Path>,
    only_complete: bool,
    format: Format,
    stop: &AtomicBool,
    ev: &mut dyn FnMut(Event),
) -> std::io::Result<()> {
    let base = dest.map(Path::to_path_buf).unwrap_or_else(|| default_dest(roots));
    let stamp = jiff::Zoned::now().strftime("%Y-%m-%d %H.%M.%S").to_string();
    let mut run_dir = base.join(&stamp);
    let mut k = 2;
    while run_dir.exists() {
        run_dir = base.join(format!("{stamp} ({k})"));
        k += 1;
    }
    std::fs::create_dir_all(&run_dir)?;
    res.run_dir = Some(run_dir.clone());
    let mut used_names: HashSet<String> = HashSet::new();
    let todo: Vec<usize> = (0..res.reports.len()).filter(|&i| !only_complete || res.reports[i].is_clean()).collect();
    for (n, &i) in todo.iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            res.stopped = true;
            break;
        }
        let rep = &mut res.reports[i];
        let default_stem = rep.top.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let custom = clean_zip_stem(&rep.zip_stem);
        let stem = if custom.is_empty() { default_stem.clone() } else { custom };
        if format == Format::Onshape && norm(&stem) != norm(&default_stem) {
            rep.warnings.push(format!("The zip was renamed to \"{stem}.zip\". Onshape expects the zip to have the same name as the top assembly (\"{default_stem}.zip\")."));
        }
        let mut zip_name = format!("{stem}.zip");
        let mut k = 2;
        while !used_names.insert(norm(&zip_name)) {
            zip_name = format!("{stem} ({k}).zip");
            k += 1;
        }
        if k > 2 && format == Format::Onshape {
            rep.warnings.push(format!(
                "Another assembly in this run has the same name, so this zip is called \"{zip_name}\". Rename it to \"{stem}.zip\" before importing into Onshape."
            ));
        }
        let zip_path = run_dir.join(&zip_name);
        ev(Event::Assembly { n: n + 1, total: todo.len(), name: zip_name.clone() });
        match write_zip(roots, &zip_path, &rep.files(), format, stop, ev) {
            Ok(true) => rep.zip_path = zip_path,
            Ok(false) => {
                res.stopped = true;
                break;
            }
            Err(e) => rep.unreadable.push((rep.top.clone(), format!("zip not written: {e}"))),
        }
    }
    let report_path = run_dir.join("export_report.txt");
    std::fs::write(&report_path, run_report(roots, &stamp, res, format))?;
    ev(Event::Log(format!("Report saved: {}", report_path.display())));
    res.report_path = Some(report_path);
    Ok(())
}

/// Where runs are saved unless another folder is chosen.
pub fn default_dest(roots: &[PathBuf]) -> PathBuf {
    roots.first().map(|r| r.join(EXPORT_DIR)).unwrap_or_else(|| PathBuf::from(EXPORT_DIR))
}

/// Check and write in one go (the command line).
pub fn run(
    roots: &[PathBuf],
    tops: &[PathBuf],
    top_only: bool,
    write_zips: bool,
    dest: Option<&Path>,
    format: Format,
    ev: &mut dyn FnMut(Event),
) -> std::io::Result<RunResult> {
    let mut res = check(roots, tops, top_only, format, ev);
    if write_zips {
        write(roots, &mut res, dest, false, format, &AtomicBool::new(false), ev)?;
    }
    Ok(res)
}

fn is_asm(p: &Path) -> bool {
    p.extension().map(|e| e.eq_ignore_ascii_case("sldasm")).unwrap_or(false)
}

/// The text of `export_report.txt`.
pub fn run_report(roots: &[PathBuf], stamp: &str, res: &RunResult, format: Format) -> String {
    let rel = |p: &Path| rel_to(roots, p);
    let ok = res.ok_count();
    let bad = res.reports.len() - ok;
    let mut s = String::new();
    s += "SW PACK - EXPORT REPORT\n=======================\n";
    s += &format!("Run:            {stamp}\n");
    for (i, r) in roots.iter().enumerate() {
        s += &format!("{}{}\n", if i == 0 { "Search folders: " } else { "                " }, r.display());
    }
    s += &format!(
        "Zip format:     {}\n",
        match format {
            Format::Onshape => "Onshape (flat, every file at the top of the zip)",
            Format::PackAndGo => "Pack and Go (folders kept, drawings included)",
        }
    );
    if let Some(d) = &res.run_dir {
        s += &format!("Saved in:       {}\n", d.display());
    }
    s += &format!("Assemblies:     {}  ({ok} complete, {bad} need checking)\n", res.reports.len());
    if !res.skipped_sub.is_empty() {
        s += &format!("Left out:       {} sub-assemblies already inside another zip\n", res.skipped_sub.len());
    }
    if res.stopped {
        s += "Stopped:        packing was stopped before all zips were written\n";
    }
    s += "\nSUMMARY\n-------\n";
    for r in &res.reports {
        let status = if r.is_clean() { "OK   ".to_string() } else { "CHECK".to_string() };
        let mut notes = Vec::new();
        if !r.missing.is_empty() { notes.push(format!("{} missing", r.missing.len())); }
        if !r.ambiguous.is_empty() { notes.push(format!("{} ambiguous", r.ambiguous.len())); }
        if !r.name_clashes.is_empty() { notes.push(format!("{} name clashes", r.name_clashes.len())); }
        if !r.unreadable.is_empty() { notes.push(format!("{} unreadable", r.unreadable.len())); }
        if !r.guessed.is_empty() { notes.push("older format, guessed".to_string()); }
        let zip = r.zip_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "(not packed)".into());
        s += &format!("{status}  {:<40}  {:>3} files  {}{}\n", zip, r.included.len() + r.drawings.len(), rel(&r.top),
            if notes.is_empty() { String::new() } else { format!("  [{}]", notes.join(", ")) });
    }
    if !res.skipped_sub.is_empty() {
        s += "\nLEFT OUT (used inside another assembly of this run)\n";
        for p in &res.skipped_sub {
            s += &format!("  {}\n", rel(p));
        }
    }
    let (bad_r, ok_r): (Vec<&Report>, Vec<&Report>) = res.reports.iter().partition(|r| !r.is_clean());
    if !bad_r.is_empty() {
        s += "\n\nWHAT DID NOT WORK\n=================\n";
        for r in bad_r {
            s += &format!("\n--- {} ---\n", rel(&r.top));
            s += &r.to_text(roots);
        }
    }
    if !ok_r.is_empty() {
        s += "\n\nWHAT WORKED\n===========\n";
        for r in ok_r {
            s += &format!("\n--- {} ---\n", rel(&r.top));
            s += &r.to_text(roots);
        }
    }
    s += match format {
        Format::Onshape => "\nBefore importing into Onshape: open the top assembly in SolidWorks, set lightweight components to resolved, mark all configurations Rebuild on Save, and save. The zip must keep its name.\n",
        Format::PackAndGo => "\nPack and Go zips keep the folders, so unzip one and open the top assembly in SolidWorks; parts and drawings are found where they were. Files outside the shared folder are stored under the name of their search folder.\n",
    };
    s
}

/// Finds the assembly and everything it uses.
/// `flat`: the zip will be flat, so two different files with the same name clash.
pub fn collect(index: &FileIndex, top: &Path, flat: bool, log: &mut dyn FnMut(String)) -> Report {
    let mut rep = Report { top: top.to_path_buf(), ..Default::default() };
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut by_name: HashMap<String, PathBuf> = HashMap::new();
    let mut queue: VecDeque<PathBuf> = VecDeque::new();
    let mut missing_seen: HashSet<String> = HashSet::new();
    queue.push_back(top.to_path_buf());
    seen.insert(top.to_path_buf());

    while let Some(file) = queue.pop_front() {
        let name = norm(&file.file_name().unwrap_or_default().to_string_lossy());
        if let Some(kept) = by_name.get(&name) {
            if flat {
                rep.name_clashes.push((kept.clone(), file.clone()));
                continue;
            }
        }
        by_name.insert(name.clone(), file.clone());
        rep.bytes += std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
        rep.included.push(file.clone());
        if !name.ends_with(".sldasm") {
            continue;
        }
        log(format!("Reading {}", file.file_name().unwrap_or_default().to_string_lossy()));
        let bytes = match std::fs::read(&file) {
            Ok(b) => b,
            Err(e) => {
                rep.unreadable.push((file.clone(), e.to_string()));
                continue;
            }
        };
        let rr = read_references(&bytes);
        let tree = crate::model::Tree::from_file(&bytes);
        if file == top {
            if let Some(i) = tree.as_ref().and_then(|t| t.own_size()) {
                rep.top_size_mm = Some(i);
            }
        }
        if !rr.used_component_tree {
            rep.guessed.push(file.clone());
        }
        for r in rr.references {
            if is_virtual(&r.saved_path) {
                continue;
            }
            let saved_name = crate::resolve::saved_components(&r.saved_path).pop().unwrap_or_default();
            if saved_name == name {
                continue; // the assembly itself
            }
            match resolve(index, &r.saved_path, &file) {
                Resolution::Found(p) => {
                    if !rep.info.contains_key(&p) {
                        if let Some(i) = tree.as_ref().and_then(|t| t.info(&r.saved_path)) {
                            rep.info.insert(p.clone(), i);
                        }
                    }
                    if seen.insert(p.clone()) {
                        queue.push_back(p);
                    }
                }
                Resolution::Ambiguous(p, others) => {
                    if seen.insert(p.clone()) {
                        rep.ambiguous.push((r.saved_path.clone(), p.clone(), others));
                        queue.push_back(p);
                    }
                }
                Resolution::Missing => {
                    if missing_seen.insert(norm(&r.saved_path)) {
                        rep.missing_info.push(tree.as_ref().and_then(|t| t.info(&r.saved_path)));
                        rep.missing.push((r.saved_path.clone(), file.clone()));
                    }
                }
            }
        }
    }

    let stem = top.file_stem().unwrap_or_default().to_string_lossy().to_string();
    if flat && !stem.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.')) {
        rep.warnings.push(format!(
            "Onshape asks for no special characters in the top assembly name; \"{stem}\" has some. If the import fails, rename it in SolidWorks."
        ));
    }
    rep
}

/// The deepest folder that holds every file, if it is more than a drive or `/`.
fn common_dir(files: &[PathBuf]) -> Option<PathBuf> {
    let mut common: Option<PathBuf> = None;
    for f in files {
        let d = f.parent()?.to_path_buf();
        common = Some(match common {
            None => d,
            Some(c) => c.components().zip(d.components()).take_while(|(a, b)| a == b).map(|(a, _)| a).collect(),
        });
    }
    let c = common?;
    let normal = c.components().filter(|x| matches!(x, std::path::Component::Normal(_))).count();
    (normal > 0).then_some(c)
}

/// The name of `f` inside the zip: the file name (flat), or its path below
/// `base` (Pack and Go), always with `/` and in NFC.
fn entry_name(f: &Path, format: Format, base: Option<&Path>, roots: &[PathBuf]) -> String {
    let s = match format {
        Format::Onshape => f.file_name().unwrap_or_default().to_string_lossy().to_string(),
        Format::PackAndGo => {
            let rel: PathBuf = match base.and_then(|b| f.strip_prefix(b).ok()) {
                Some(r) => r.to_path_buf(),
                None => PathBuf::from(rel_to(roots, f)),
            };
            rel.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/")
        }
    };
    s.nfc_string()
}

/// Returns false if stopped (the unfinished zip is removed).
fn write_zip(roots: &[PathBuf], zip_path: &Path, files: &[PathBuf], format: Format, stop: &AtomicBool, ev: &mut dyn FnMut(Event)) -> std::io::Result<bool> {
    let tmp = zip_path.with_extension("zip.part");
    let base = common_dir(files);
    {
        let mut zw = zip::ZipWriter::new(BufWriter::new(File::create(&tmp)?));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .large_file(true);
        let mut bytes = 0u64;
        for (i, f) in files.iter().enumerate() {
            if stop.load(Ordering::Relaxed) {
                drop(zw);
                let _ = std::fs::remove_file(&tmp);
                return Ok(false);
            }
            let name = entry_name(f, format, base.as_deref(), roots);
            let shown = f.file_name().unwrap_or_default().to_string_lossy().to_string();
            let from = f.parent().map(|d| rel_to(roots, d)).unwrap_or_default();
            ev(Event::File { n: i + 1, total: files.len(), name: shown, from, bytes });
            let data = std::fs::read(f)?;
            bytes += data.len() as u64;
            zw.start_file(name, opts).map_err(std::io::Error::other)?;
            zw.write_all(&data)?;
        }
        zw.finish().map_err(std::io::Error::other)?.flush()?;
    }
    std::fs::rename(&tmp, zip_path)?;
    Ok(true)
}

trait Nfc {
    fn nfc_string(&self) -> String;
}
impl Nfc for str {
    fn nfc_string(&self) -> String {
        use unicode_normalization::UnicodeNormalization;
        self.nfc().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_names() {
        assert_eq!(clean_zip_stem("  Pump station.ZIP "), "Pump station");
        assert_eq!(clean_zip_stem("a/b\\c:d*?"), "a_b_c_d__");
        assert_eq!(clean_zip_stem("name. "), "name");
        assert_eq!(clean_zip_stem("Gärdsgård åäö"), "Gärdsgård åäö");
        assert_eq!(clean_zip_stem(""), "");
    }
}
