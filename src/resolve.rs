//! Finds the files on disk that a saved SolidWorks path points to, by
//! searching one or more chosen folders and all their subfolders.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;
use walkdir::WalkDir;

pub fn norm(s: &str) -> String {
    s.nfc().collect::<String>().to_lowercase()
}

/// Splits a saved (Windows or Unix) path into normalized components.
pub fn saved_components(saved: &str) -> Vec<String> {
    saved
        .split(['\\', '/'])
        .filter(|c| !c.is_empty())
        .map(norm)
        .collect()
}

fn path_components(p: &Path) -> Vec<String> {
    p.components()
        .map(|c| norm(&c.as_os_str().to_string_lossy()))
        .collect()
}

pub struct FileIndex {
    by_name: HashMap<String, Vec<PathBuf>>,
    pub file_count: usize,
    /// Every drawing (.slddrw) found, for Pack and Go.
    pub drawings: Vec<PathBuf>,
}

/// Drops folders that are inside another one in the list, and duplicates.
pub fn top_folders(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    for r in roots {
        if !v.iter().any(|o| r.starts_with(o)) {
            v.retain(|o| !o.starts_with(r));
            v.push(r.clone());
        }
    }
    v
}

impl FileIndex {
    /// Indexes every .sldprt / .sldasm (and .slddrw) under each of `roots`,
    /// skipping the folders in `skip` (export folders).
    pub fn build(roots: &[PathBuf], skip: &[PathBuf]) -> FileIndex {
        let mut by_name: HashMap<String, Vec<PathBuf>> = HashMap::new();
        let mut file_count = 0;
        let mut drawings = Vec::new();
        for root in top_folders(roots) {
            let walker = WalkDir::new(&root).follow_links(false).into_iter().filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                !skip.iter().any(|s| e.path() == s) && !(e.depth() > 0 && name.starts_with('.'))
            });
            for e in walker.filter_map(Result::ok) {
                if !e.file_type().is_file() {
                    continue;
                }
                let name = e.file_name().to_string_lossy();
                if name.starts_with("~$") {
                    continue;
                }
                if name.to_lowercase().ends_with(".slddrw") {
                    drawings.push(e.into_path());
                    continue;
                }
                if !crate::swfile::has_sw_extension(&name) {
                    continue;
                }
                file_count += 1;
                by_name.entry(norm(&name)).or_default().push(e.into_path());
            }
        }
        FileIndex { by_name, file_count, drawings }
    }

    pub fn candidates(&self, file_name: &str) -> &[PathBuf] {
        self.by_name.get(&norm(file_name)).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

#[derive(Debug, Clone)]
pub enum Resolution {
    Found(PathBuf),
    /// Several different files fit equally well; the first is used.
    Ambiguous(PathBuf, Vec<PathBuf>),
    Missing,
}

/// Picks the best file for `saved`, referenced from `from_file`:
/// 1. the most trailing folder names in common with the saved path,
/// 2. then the most folders in common with the referencing file,
/// 3. then the shortest path.
pub fn resolve(index: &FileIndex, saved: &str, from_file: &Path) -> Resolution {
    let comps = saved_components(saved);
    let Some(name) = comps.last() else { return Resolution::Missing };
    let cands = index.candidates(name);
    if cands.is_empty() {
        return Resolution::Missing;
    }
    let from = path_components(from_file.parent().unwrap_or(from_file));
    let mut scored: Vec<((usize, usize, std::cmp::Reverse<usize>), &PathBuf)> = cands
        .iter()
        .map(|c| {
            let cc = path_components(c);
            let suffix = cc.iter().rev().zip(comps.iter().rev()).take_while(|(a, b)| a == b).count();
            let parent = &cc[..cc.len().saturating_sub(1)];
            let near = parent.iter().zip(from.iter()).take_while(|(a, b)| a == b).count();
            ((suffix, near, std::cmp::Reverse(cc.len())), c)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let best = scored[0].1.clone();
    // Other candidates that score as well on folder names and are different files.
    let best_len = std::fs::metadata(&best).map(|m| m.len()).ok();
    let rivals: Vec<PathBuf> = scored[1..]
        .iter()
        .filter(|(s, _)| s.0 == scored[0].0 .0 && s.1 == scored[0].0 .1)
        .filter(|(_, p)| std::fs::metadata(p).map(|m| m.len()).ok() != best_len)
        .map(|(_, p)| (*p).clone())
        .collect();
    if rivals.is_empty() {
        Resolution::Found(best)
    } else {
        Resolution::Ambiguous(best, rivals)
    }
}
