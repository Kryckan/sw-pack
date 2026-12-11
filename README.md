<p align="center">
  <img src="packaging/icons/icon-128.png" width="96" alt="">
</p>

<h1 align="center">SW Pack</h1>

<p align="center">
  Find every file a SolidWorks assembly uses and pack it into one zip,<br>
  to send, archive, open in SolidWorks elsewhere, or import into <b>Onshape</b>.
</p>

<p align="center">
  <a href="https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-Windows-x64.exe"><img src="docs/buttons/download-windows.svg" width="300" alt="Download for Windows"></a>
  &nbsp;
  <a href="https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-macOS-AppleSilicon.zip"><img src="docs/buttons/download-mac.svg" width="300" alt="Download for Mac (Apple M1 or later)"></a>
</p>

<p align="center">
  Free. Version 0.9.0. Mac with an Intel chip, Windows on ARM or Linux? See <a href="#linux-and-all-other-files">all downloads</a>.<br>
  The first time you open it, your computer asks if you trust it: <a href="#download-and-install">here is what to click</a>.
</p>

<p align="center">
  <a href="#how-to-use-it">How to use it</a> ·
  <a href="#command-line">Command line</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img src="docs/screenshots/choose.png" width="820" alt="Step 3, Choose: the folders to look in, filters, and the list of assemblies with tick boxes, pictures, status and when each was last packed">
</p>

---

## Why

A SolidWorks assembly is only useful together with **every part and
sub-assembly it uses**, and those files are often spread over project folders
and shared libraries. Collecting them by hand is slow, and one missing part is
enough to break the assembly for whoever gets it: a colleague, a supplier, an
archive, or another CAD program such as Onshape, which imports a SolidWorks
assembly from one flat zip.

SW Pack reads each assembly, finds every file it references in the folders you
point it to, and writes the zip for you. It tells you exactly what is missing,
and shows it: a picture, the size and how many are used, even when the file
itself is nowhere to be found.

- **No SolidWorks needed.** SW Pack reads the files directly. Your files are
  only read, never changed.
- **Looks only where you say.** It starts in the folder with your assemblies.
  If files are missing, add the folders they are in, such as a part library;
  SW Pack remembers them and looks nowhere else.
- **Check first, then choose.** SW Pack checks every assembly in the folder,
  then you filter the list (complete, missing files, never packed, changed
  since packed, age, size, name) and tick what to pack, incomplete ones too.
- **See what is missing.** Every missing file is shown with a picture, drawn
  from the 3D graphics SolidWorks keeps inside the assembly, its outer size
  and how many are used, largest first. A missing bolt and a missing
  6-metre tank look very different, and that helps you decide whether to
  pack anyway.
- **Remembers what you packed**, and shows when each assembly was last packed
  or whether it changed since.
- **Two zip formats.**
  - **Flat:** every file at the top, named after the top assembly. Good for
    importing into Onshape or other CAD programs that take a whole assembly as
    one zip.
  - **Pack and Go:** folders kept, and the drawings of the assembly and its
    parts added.
- **A report for every run**, as PDF and text. The PDF has an overview and one
  page per package with its picture, the files in the zip, and every missing
  file with its picture, size and count.
- **Previews** of assemblies and parts, from the picture SolidWorks saves in
  each file. Click any picture to see it large.
- **macOS, Windows and Linux.** English, Swedish and German. Light and dark mode.

## Download and install

SW Pack is free. There is nothing to sign up for and no installer to click
through. Pick your computer below and follow the steps; it takes about a minute.

### Windows

<a href="https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-Windows-x64.exe"><img src="docs/buttons/download-windows.svg" width="300" alt="Download for Windows"></a>

1. Click the blue button. Your browser saves **SW-Pack-0.9.0-Windows-x64.exe**
   in your **Downloads** folder.
2. Move the file to where you want to keep it, for example the Desktop.
   It is the whole program; there is nothing to install.
3. Double-click it. The first time, Windows may show a blue box that says
   **Windows protected your PC**. Click **More info**, then **Run anyway**.
   Windows only asks this once.

Your browser may also say the file *is not commonly downloaded*. Choose
**Keep** (in Edge: click **…** next to the file, then **Keep**).

### Mac

**Which Mac do I have?** Click the Apple menu → **About This Mac**. If it
says **Chip: Apple M1** (or M2, M3, M4 …), use the blue button. If it says
**Processor: … Intel**, use the Intel download below it.

<a href="https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-macOS-AppleSilicon.zip"><img src="docs/buttons/download-mac.svg" width="300" alt="Download for Mac (Apple M1 or later)"></a>

Mac with an Intel chip: [download for Intel Macs](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-macOS-Intel.zip)

1. Click the download. Safari unzips it for you; in your **Downloads** folder
   you now have **SW Pack**. (Other browsers: double-click the zip first.)
2. Drag **SW Pack** into your **Applications** folder and open it.
3. The first time, macOS says it *could not verify "SW Pack.app"*.
   Click **Done** (not Move to Bin).
4. Open **System Settings → Privacy & Security**, scroll down to **Security**,
   and click **Open Anyway** next to *"SW Pack.app" was blocked*. Enter your
   password.

   <img src="docs/screenshots/macos-open-anyway.png" width="620" alt="System Settings, Privacy &amp; Security: &quot;SW Pack.app&quot; was blocked to protect your Mac, with an Open Anyway button">

5. Open SW Pack again and click **Open Anyway**. From now on it opens like any
   other app.

On macOS 14 and older, right-click SW Pack, choose **Open**, then **Open**
again. Prefer Terminal? This does the same:
`xattr -dr com.apple.quarantine "/Applications/SW Pack.app"`

### Why does my computer warn me?

Apple and Microsoft warn about every app that is not signed with a paid
certificate, not because something is wrong with it. SW Pack is open source:
anyone can read the code in this repository, and every download is built from
it by GitHub. SW Pack only reads your SolidWorks files and never changes them.

### Linux and all other files

| System | File |
|---|---|
| Windows, x64 (most PCs) | [SW-Pack-0.9.0-Windows-x64.exe](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-Windows-x64.exe) |
| Windows on ARM (for example Surface Pro X) | [SW-Pack-0.9.0-Windows-ARM64.exe](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-Windows-ARM64.exe) |
| Mac, Apple M1 and later | [SW-Pack-0.9.0-macOS-AppleSilicon.zip](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-macOS-AppleSilicon.zip) |
| Mac, Intel | [SW-Pack-0.9.0-macOS-Intel.zip](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-macOS-Intel.zip) |
| Linux, Debian and Ubuntu | [SW-Pack-0.9.0-Linux-x86_64.deb](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-Linux-x86_64.deb) |
| Linux, any distribution | [SW-Pack-0.9.0-Linux-x86_64.AppImage](https://github.com/Kryckan/sw-pack/releases/download/v0.9.0/SW-Pack-0.9.0-Linux-x86_64.AppImage) |

On Linux, install the `.deb` with `sudo apt install ./SW-Pack-0.9.0-Linux-x86_64.deb`,
or make the AppImage executable (`chmod +x`) and run it.

Older versions and what changed are on the
[Releases page](https://github.com/Kryckan/sw-pack/releases). SW Pack tells you
when a new version is out (see [Updates](#updates)).

## How to use it

SW Pack walks you through five steps. Click a step at the top to go back to it.

**1. Folder.** Choose the folder your assemblies are in, or one of the recent
folders.

**2. Check.** SW Pack reads every assembly in the folder and its subfolders and
looks up every file each one uses. Nothing is written yet. With hundreds of
assemblies this can take a while.

**3. Choose.** The page title tells you the result, for example "1 of 4
assemblies miss files". If files are missing, click **Add folder** and
add the folders they are in, for example a shared part library; SW Pack checks
again and remembers those folders. Filter the list by status, by whether and
when it was packed before, by when it changed, by size or by name, and tick
what to pack. By default only top assemblies are listed, and the complete ones
are ticked. If files are missing, the **Status** column also shows the size of
the largest one, for example "largest 6.5 m".

Click a row to open it. It shows every file: first the missing ones, largest
first, then every file in the zip. Each missing file has a picture, its outer
size, how many times it is used, whether it is a part or a sub-assembly (and
how many files that holds), its configuration, and, in grey, the folder it was
last saved in on the computer where it was made. Show only those larger than
50 mm or only sub-assemblies, or sort by name. Click a picture to see it large
(Esc closes it).

<p align="center">
  <img src="docs/screenshots/missing.png" width="820" alt="An opened row in step 3: the assembly's picture, a summary that 2 files are missing and the largest is 320 mm, then the missing files with pictures, size and count, and the files in the zip">
</p>

The pictures of missing files are drawn by SW Pack from the 3D graphics
SolidWorks keeps inside the assembly for every part it uses. They are plain
grey and show the shape as it was when the assembly was last saved.

The **Packed** column shows when an assembly was last packed, or **Changed
since** when one of its files changed after that. The history is kept in
`pack_history.txt` in the settings folder (see [Languages](#languages) for
where that is); delete the file to start over.

<p align="center">
  <img src="docs/screenshots/check-dark.png" width="820" alt="Step 3 in dark mode: the folders to look in, the filters, and the list of assemblies with tick boxes, status with the largest missing size, and when each was packed">
</p>

**4. Pack.** Before anything is written, choose the zip format, **Flat** (for
Onshape and similar) or **Pack and Go**, see what each zip is called and where
it will be saved. Rename a zip if you need to; each starts with the assembly's
file name. An assembly you ticked even though files are missing is packed
without them, and its row says what is missing. Then press **Pack**.
You see each file as it is added and how long is left. You can stop at any
time; finished zips are kept.

**5. Done.** Every run gets its own folder, named with the date and time, with
one zip per assembly, a PDF report (in the app's language) and
`export_report.txt`. The page lists each zip with its picture, size and status
and a link to show it in its folder, then the report and what to do next.

<p align="center">
  <img src="docs/screenshots/done.png" width="820" alt="The Done step: three zips are ready in Pack and Go format, the list of zips with pictures, the PDF report and the next steps">
</p>

<p align="center">
  <img src="docs/screenshots/report.png" width="820" alt="The PDF report: the overview page with the packages, and the page of one package with its picture, its missing files with pictures, size and count, and the files in its zip">
</p>

### Importing into Onshape

Onshape asks that each top assembly is saved in SolidWorks with lightweight
components resolved and **Rebuild on Save** marked for all configurations.
That can only be done in SolidWorks. Keep the zip's name: Onshape uses it to
find the top assembly.

### Pack and Go

Pack and Go zips keep the folder structure below the folder that all the files
share, so SolidWorks finds parts and drawings where they were. Drawings are
found by reading every drawing in the search folders and keeping the ones that
show the assembly or any of its parts.

<p align="center">
  <img src="docs/screenshots/pack-and-go-sv.png" width="820" alt="Step 4 in Swedish: Pack and Go chosen, the zips to pack with their names, and where to save">
</p>

## Command line

The same engine runs without a window, for scripts and batch jobs.

```sh
# One assembly
sw-pack --root "Projects" --root "Shared library" --asm "Projects/Pump/PS-100.SLDASM"

# Every assembly in a folder, without the ones that are inside another zip
sw-pack --root "Projects" --root "Shared library" --folder "Projects/Pump" --top-only
```

| Option | Meaning |
|---|---|
| `--root <folder>` | A search folder. Give it more than once to search several. |
| `--asm <file>` | Pack this assembly. |
| `--folder <folder>` | Pack every assembly in this folder and its subfolders. |
| `--top-only` | With `--folder`: skip assemblies that another one in the folder already uses. |
| `--pack-and-go` | Keep folders and add drawings, instead of the flat Onshape zip. |
| `--out <folder>` | Save runs here instead of `export` in the first search folder. |
| `--check` | Only report; write nothing. |

Exit code `0` means every reference was found, `2` that the report lists
problems, and `1` an error.

## How it works

SolidWorks 2015 and later store a list of every component in each assembly,
with the path where SolidWorks last saw the file. SW Pack reads that list,
skips virtual components (they live inside the assembly), and finds each file
in the search folders by name. When several files share a name, it picks the one
whose folder names match the saved path best, then the one closest to the
assembly. Older files without that list are scanned for file names instead, and
the report marks them so you can check the result.

The same list holds the outer size of every component, its configuration and
where each copy sits. SolidWorks also keeps the 3D graphics (triangles) of
every part inside the assembly, so that it can show the assembly before the
parts are loaded. SW Pack draws missing files from those graphics, and puts a
missing sub-assembly together from its parts.

The report sections:

- **Missing:** referenced, but no file with that name is in any search folder.
  Listed largest first, with the outer size and count stored in the assembly
  and the folder it was last saved in.
- **Ambiguous:** several *different* files fit equally well; the first was used.
  Identical copies (same size) are not reported.
- **Same name, different files:** a flat zip can hold only one file per name.
  (Pack and Go keeps both, in their folders.)
- **Older file format:** references were guessed; check them.

**Limits.** Parts that reference other parts (derived or mirrored parts) are not
followed; only assembly references are. SW Pack does not rename files or change
references.

## Languages

All window text lives in plain text files in [`assets/lang`](assets/lang), one
per language: `key = text`. To add a language, copy `en.txt` to `<code>.txt`
(for example `fr.txt`), translate the text after each `=`, and open a pull
request. A test checks that every language has every key and the same `{placeholders}`.

You can also try a translation without building: put the file in the `lang`
folder inside SW Pack's settings folder, and it shows up in the language menu.

| System | Settings folder |
|---|---|
| macOS | `~/Library/Application Support/SW Pack` |
| Windows | `%APPDATA%\SW Pack` |
| Linux | `~/.config/SW Pack` |

## Updates

SW Pack looks for a newer version once a day at most. It asks the public
GitHub API for this project's latest release, and sends nothing about your
computer or your files. When there is one, a bar under the steps shows the
version and what changed, with a **Download** button for the file that fits
your computer. SW Pack never installs anything by itself: replace the app with
the new download, and your settings stay.

Click the version number in the header to check now or to turn the automatic
check off. The check needs the repository to be public; for a private fork it
just reports that GitHub could not be reached.

## Build from source

You need [Rust](https://rustup.rs) (stable).

```sh
cargo build --release          # the app, in target/release/sw-pack
cargo build --release --no-default-features   # command line only, no window
cargo test
```

On Linux, install `libwayland-dev libxkbcommon-dev libgl1-mesa-dev` first.

To try it without your own files, make a set of invented demo files:

```sh
pip install pillow
python3 tests/demo/make_demo.py /tmp/demo
# then choose /tmp/demo/Projects, press Check, and add "/tmp/demo/Shared library" in step 3
```

Every push builds and tests on all platforms. To publish a release, set the
version in `Cargo.toml`, add its section to [CHANGELOG.md](CHANGELOG.md), then
either push a tag such as `v0.3.0`, or open **Actions → build → Run workflow**
and tick **Publish a release**. The changelog section becomes the release notes
and every download is attached.

## Contributing

Bug reports are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first: open an
issue before any pull request, and no automated or bulk issues and pull requests.
AI agents: see [AGENTS.md](AGENTS.md). Security problems: [SECURITY.md](SECURITY.md).

## Licence

SW Pack is free and open source under the [MIT licence](LICENSE). You may use,
change and share it, also commercially. Keep the copyright and licence notice,
which names the original project, in copies and forks.

**If you fork or build on SW Pack, please link back to
[github.com/Kryckan/sw-pack](https://github.com/Kryckan/sw-pack).**

Everything SW Pack is built from is free to use and share:

- Rust crates under permissive licences only (MIT, Apache-2.0, BSD, ISC, Zlib,
  Unicode and similar). Each build checks this with
  [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) (see
  [`deny.toml`](deny.toml)), and the full licence texts are in
  [`THIRD-PARTY-LICENSES.txt`](THIRD-PARTY-LICENSES.txt), which ships with
  every download.
- The [IBM Plex](https://github.com/IBM/plex) fonts, under the SIL Open Font
  License 1.1 ([`assets/fonts/OFL.txt`](assets/fonts/OFL.txt)).
- The app icon, the demo files and the screenshots were made for this project
  and are covered by the MIT licence.

SolidWorks is a trademark of Dassault Systèmes. Onshape is a trademark of PTC.
SW Pack is an independent project and is not affiliated with or endorsed by
either company.
