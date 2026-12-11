# Changelog

All notable changes to SW Pack. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.9.0] - 2026-12-11

### Added

- Pictures of missing files. SolidWorks keeps the 3D graphics of every part
  inside the assembly, so SW Pack can draw a part, or a whole sub-assembly,
  even when its file is not on this computer.
- The size of every missing file (outer size in mm), how many times it is
  used, whether it is a part or a sub-assembly (and how many files it holds),
  and its configuration. Missing files are listed largest first, so you see at
  once whether a bolt or a large component is missing.
- In the list of assemblies, the status shows the size of the largest missing
  file, for example "largest 6.5 m".
- Filter and sort the missing files of an assembly: all, larger than 50 mm,
  only sub-assemblies; largest first or by name.
- The PDF report shows every missing file with its picture, size and count.
  The text report lists them largest first, with size and count.
- The outer size of each file in the zip and of the assembly itself.

### Changed

- Opening an assembly in the list shows every file, both missing and in the
  zip. No more "+ 23 more".
- The folder where a missing file was last saved is now a small grey line;
  it only helps if you can reach that computer.
- Reading files is faster: only the parts of a file that are needed are
  unpacked.
- Download is easier for people new to GitHub: big download buttons for
  Windows and Mac that start the download at once, step-by-step install help
  for each system, and clearer release notes.

## [0.8.0] - 2026-12-11

### Added

- Filters on the list of assemblies: status (complete, missing files, older
  format), top assemblies only or sub-assemblies too, packed before (never,
  packed, changed since packed), when it changed, size, and search by name or
  folder. "Tick all shown" ticks every row that passes the filters.
- Pack history: SW Pack remembers when each assembly was packed and shows it
  in the list, or "Changed since" when a file of it changed after packing.
- Click a picture to see it large.
- Recent folders on the first page.

### Changed

- Check first, then choose: step 1 only chooses the folder, every assembly in
  it is checked, and you tick what to pack on the check page. The complete top
  assemblies are ticked to begin with. The "Whole folder" tab is gone.
- Assemblies with missing files can be packed: tick them, and the Pack page
  says what is missing. The "Pack only complete assemblies" box is gone.

## [0.7.0] - 2026-12-08

### Added

- A PDF report in every run folder (`report.pdf`, named in the app's
  language): an overview with every package, its picture and status, and the
  missing files grouped by the folder they were last saved in; then one page
  per package with a large picture, its contents, the files in the zip, its
  sub-assemblies and what to check. The text report stays.

### Changed

- The Done page is clearer: the title says how many zips are ready, a yellow
  box says what was not packed and links to step 3, each zip is listed with
  its picture, size and status and a "Show in folder" link, and the next steps
  are numbered. "Open report" opens the PDF.
- The same words on every page: "files missing" instead of "parts missing",
  "Check" instead of "Check references", "Finding the files" while checking.
- Swedish and German show sizes with a decimal comma (1,4 MB).

## [0.6.0] - 2026-12-07

### Added

- CONTRIBUTING.md, AGENTS.md and SECURITY.md, with issue forms and a pull
  request template: issues first, no automated or bulk issues and pull requests.

### Changed

- Clearer layout on every screen: each page title states the result or the
  task, with one line on what to do next, and every section has the same
  heading style.
- The check page shows its result in the title ("1 of 2 assemblies miss
  files") and scrolls as a whole, so an opened assembly is fully visible. The
  number tiles are gone; the filter chips show the counts.
- The zip format is chosen on the Pack page, as two cards with their
  descriptions. Changing it checks again and keeps the zip names.
  "Pack only complete assemblies" moved there too.
- The welcome page shows all five steps.
- Download files carry the version in their name, for example
  `SW-Pack-0.6.0-Windows-x64.exe`. The update check finds both the new and the
  old names.
- The Flat format tip says it suits Onshape and other CAD programs that import
  a whole assembly as one zip.

### Fixed

- The Done page named Onshape after a Pack and Go, and did not count drawings
  in the number of files.

## [0.5.0] - 2026-12-07

### Added

- Step 4 is now its own page. Before anything is written it shows where the
  zips will be saved, with a button to choose another folder, and the name of
  every zip. Each zip starts with the assembly's file name and can be renamed;
  two zips with the same name, or a renamed Onshape zip, get a warning.
  Nothing is packed until you press **Pack**.

### Changed

- SW Pack is no longer only about Onshape: the welcome page, tagline and README
  now describe packing an assembly with every file it uses, to send, archive or
  import anywhere. The flat zip format is called **Flat** (it is still the zip
  Onshape imports).

## [0.4.0] - 2026-12-07

### Changed

- Five steps that follow how you work: **1 Choose** the assemblies, **2 Check**
  what they need, **3 Find missing** by adding folders to look in, **4 Pack**,
  **5 Done**. Step 1 asks only for the folder with your assemblies; the folders
  to look in for parts are added in step 3, when something is missing, and SW
  Pack checks again right away. Those folders are remembered.
- Click a step at the top to go back to it.
- The build uses GitHub Actions versions that run on Node.js 24.
- README: how to open the app the first time on macOS 15 and later.

### Fixed

- macOS: the app could quit while a folder dialog was open (for example when
  scrolling or swiping on the trackpad in it). Folder dialogs now open without
  blocking the window.

## [0.3.0] - 2026-12-07

### Added

- Update check: SW Pack asks GitHub for the latest release at most once a day
  and shows a bar with the new version, what changed and a download button for
  your computer. Click the version number in the header to check now or turn
  the automatic check off. Nothing about your files is sent, and nothing is
  installed without you.

## [0.2.0] - 2026-12-07

### Added

- A new window built around four steps: Select, Check, Pack and Done, with a
  short welcome page that explains the tool.
- Previews of assemblies and parts, read from the picture SolidWorks saves in
  each file.
- Several search folders: add every folder where parts may be, instead of one
  folder that holds everything.
- Pack and Go format: keeps the folder structure and adds the drawings of the
  assembly and its parts. The flat Onshape format is still the default.
- Live progress while packing, with the current file, time left and a Stop
  button. Finished zips are kept when you stop.
- Languages: English, Swedish and German, chosen in the header. Each language is
  a plain text file, and extra languages can be added without rebuilding.
- Light and dark mode.
- Downloads for macOS (Apple silicon and Intel), Windows (x64 and ARM64) and
  Linux (.deb and AppImage).
- App icon.
- Command line: `--root` can be given more than once, and `--pack-and-go`
  writes Pack and Go zips.

### Changed

- Bundled IBM Plex fonts (SIL Open Font License) replace the default fonts.
- Every dependency is checked against a list of permissive licences on each
  build, and `THIRD-PARTY-LICENSES.txt` ships with every download.
- Dates use the `jiff` crate instead of `chrono`, which is no longer maintained.

## [0.1.0] - 2026-12-07

### Added

- First version: finds every part and sub-assembly a SolidWorks assembly uses,
  in a chosen folder and its subfolders, and writes one flat zip per assembly
  for Onshape import.
- Pack one assembly or every assembly in a folder, with timestamped run folders
  and an `export_report.txt` that lists what worked and what did not.
- Choosable destination folder.
- Command line with `--root`, `--asm`, `--folder`, `--top-only`, `--out` and `--check`.

[Unreleased]: https://github.com/Kryckan/sw-pack/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/Kryckan/sw-pack/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Kryckan/sw-pack/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Kryckan/sw-pack/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Kryckan/sw-pack/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Kryckan/sw-pack/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Kryckan/sw-pack/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Kryckan/sw-pack/releases/tag/v0.2.0
[0.1.0]: https://github.com/Kryckan/sw-pack/commits/v0.2.0
