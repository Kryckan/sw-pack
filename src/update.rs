//! Looks for a newer SW Pack on the project's GitHub releases page.
//!
//! One HTTPS request to the public GitHub API, made only by the window:
//! once a day at most when automatic checks are on, or when asked.
//! Nothing about the computer or its files is sent. The app never
//! installs anything by itself: it links to the right download.

use std::sync::Arc;
use std::time::Duration;

pub const REPO: &str = "Kryckan/sw-pack";
const API: &str = "https://api.github.com/repos/Kryckan/sw-pack/releases/latest";

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    /// "0.3.1", without the v.
    pub version: String,
    /// The release page.
    pub page: String,
    /// Direct link to the file for this computer, when the release has one.
    pub download: Option<String>,
    /// The release notes, as written on the release page (Markdown).
    pub notes: String,
}

/// Asks GitHub for the latest release. `Ok(None)` means this copy is up to date.
pub fn check() -> Result<Option<Release>, String> {
    let body = fetch(API)?;
    let rel = parse(&body)?;
    Ok(newer(&rel.version, env!("CARGO_PKG_VERSION")).then_some(rel))
}

// ring keeps every dependency under permissive licences (aws-lc-rs would not);
// it lacks only post-quantum key exchange, which a version check does not need.
#[allow(deprecated)]
fn fetch(url: &str) -> Result<String, String> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(Duration::from_secs(15)))
        .user_agent(concat!("sw-pack/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut resp = agent
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .map_err(|e| e.to_string())?;
    resp.body_mut().with_config().limit(2 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())
}

fn parse(body: &str) -> Result<Release, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().ok_or("no tag_name")?;
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    if parse_version(&version).is_none() {
        return Err(format!("unexpected tag {tag}"));
    }
    let page = v["html_url"].as_str().map(str::to_string).unwrap_or_else(|| format!("https://github.com/{REPO}/releases/tag/{tag}"));
    let download = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str().is_some_and(fits_this_computer)))
        .and_then(|x| x["browser_download_url"].as_str())
        .map(str::to_string);
    let notes = v["body"].as_str().unwrap_or_default().replace("\r\n", "\n");
    Ok(Release { version, page, download, notes })
}

/// True for a release file made for this computer. Files are named
/// `SW-Pack-<version>-<system>` (from 0.6.0) or `SW-Pack-<system>` (before).
fn fits_this_computer(name: &str) -> bool {
    let system = asset_system();
    name.strip_prefix("SW-Pack-")
        .and_then(|rest| rest.strip_suffix(system))
        .is_some_and(|ver| ver.is_empty() || (ver.ends_with('-') && parse_version(&ver[..ver.len() - 1]).is_some()))
}

/// The system part of the release file name for this computer.
pub fn asset_system() -> &'static str {
    if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") { "macOS-AppleSilicon.zip" } else { "macOS-Intel.zip" }
    } else if cfg!(windows) {
        if cfg!(target_arch = "aarch64") { "Windows-ARM64.exe" } else { "Windows-x64.exe" }
    } else if std::env::var_os("APPIMAGE").is_some() {
        "Linux-x86_64.AppImage"
    } else {
        "Linux-x86_64.deb"
    }
}

fn parse_version(s: &str) -> Option<(u64, u64, u64, bool)> {
    let (core, pre) = match s.split_once('-') {
        Some((c, _)) => (c, true),
        None => (s, false),
    };
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    let v = (it.next()??, it.next().unwrap_or(Some(0))?, it.next().unwrap_or(Some(0))?);
    it.next().is_none().then_some((v.0, v.1, v.2, pre))
}

/// True when `latest` is a later version than `current` (x.y.z, a "-pre" suffix sorts first).
pub fn newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => (l.0, l.1, l.2, !l.3) > (c.0, c.1, c.2, !c.3),
        _ => false,
    }
}

/// The release notes as (is_heading, text) lines, without the download table
/// the release workflow appends and without Markdown marks, wrapped lines
/// joined, cut to `max_lines` items.
pub fn short_notes(notes: &str, max_lines: usize) -> Vec<(bool, String)> {
    let body = notes.split("\n### Downloads").next().unwrap_or(notes);
    let mut out: Vec<(bool, String)> = Vec::new();
    for l in body.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let clean = |x: &str| x.replace("**", "").replace('`', "");
        let line = if let Some(h) = l.strip_prefix('#') {
            (true, clean(h.trim_start_matches('#').trim()))
        } else if let Some(i) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
            (false, format!("\u{2022}  {}", clean(i)))
        } else if let Some(last) = out.last_mut().filter(|x| !x.0) {
            // a wrapped line continues the item above
            last.1.push(' ');
            last.1.push_str(&clean(l));
            continue;
        } else {
            (false, clean(l))
        };
        if out.len() == max_lines {
            out.push((false, "\u{2026}".into()));
            break;
        }
        out.push(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(newer("0.3.0", "0.2.0"));
        assert!(newer("1.0.0", "0.9.9"));
        assert!(newer("0.10.0", "0.9.0"));
        assert!(newer("0.3.0", "0.3.0-beta"));
        assert!(!newer("0.3.0-beta", "0.3.0"));
        assert!(!newer("0.2.0", "0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
        assert!(!newer("latest", "0.2.0"));
    }

    #[test]
    fn parses_a_release() {
        let body = r####"{"tag_name":"v9.1.0","html_url":"https://github.com/Kryckan/sw-pack/releases/tag/v9.1.0",
            "body":"### Added\r\n- **Update**\r\n  check\r\n\r\n### Downloads\r\n| a | b |",
            "assets":[{"name":"SW-Pack-Windows-x64.exe","browser_download_url":"https://x/w.exe"},
                      {"name":"SW-Pack-macOS-AppleSilicon.zip","browser_download_url":"https://x/m.zip"},
                      {"name":"SW-Pack-macOS-Intel.zip","browser_download_url":"https://x/i.zip"},
                      {"name":"SW-Pack-Windows-ARM64.exe","browser_download_url":"https://x/a.exe"},
                      {"name":"SW-Pack-Linux-x86_64.deb","browser_download_url":"https://x/l.deb"},
                      {"name":"SW-Pack-Linux-x86_64.AppImage","browser_download_url":"https://x/l.AppImage"}]}"####;
        let r = parse(body).unwrap();
        assert_eq!(r.version, "9.1.0");
        assert!(r.download.is_some());
        assert_eq!(short_notes(&r.notes, 5), vec![(true, "Added".to_string()), (false, "\u{2022}  Update check".to_string())]);
        assert!(parse(r#"{"message":"Not Found"}"#).is_err());
    }

    #[test]
    fn file_names() {
        let sys = asset_system();
        assert!(fits_this_computer(&format!("SW-Pack-{sys}")));
        assert!(fits_this_computer(&format!("SW-Pack-0.6.0-{sys}")));
        assert!(!fits_this_computer(&format!("SW-Pack-x-{sys}")));
        assert!(!fits_this_computer("SW-Pack-0.6.0-Something-else.zip"));
        assert!(!fits_this_computer("THIRD-PARTY-LICENSES.txt"));
    }
}

#[cfg(test)]
mod live {
    #[test]
    #[ignore]
    fn reaches_github() {
        let b = super::fetch("https://api.github.com/repos/Kryckan/sw-pack/releases/latest").unwrap_or_default();
        let r = super::parse(&b);
        eprintln!("latest {:?} body {}", r, &b[..b.len().min(200)]);
        eprintln!("ours: {:?}", super::check());
    }
}
