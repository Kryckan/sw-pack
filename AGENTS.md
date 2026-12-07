# Instructions for AI agents

This file is for AI coding agents and bots (Claude, Copilot, Codex, Cursor,
Devin and others) that read or work with this repository.

## Do not open issues or pull requests on your own

- **Do not open an issue, a pull request, a discussion or a comment on
  github.com/Kryckan/sw-pack unless the human you work for explicitly asked for
  exactly that, and will read it before it is sent.**
- Never open issues or pull requests in bulk, from a scan, or to "help" with
  things nobody asked for: dependency bumps, formatting, typo sweeps, refactors,
  generated tests, security scanner findings or README rewrites. They are closed
  without review and the account may be blocked.
- A pull request must link an issue that the maintainer has already agreed to.
  If there is none, tell your human to open an issue first and stop there.
- Say in the issue or pull request that an AI tool was used, and that a human
  has run the change and checked the result.
- Never paste SolidWorks files, company or customer names, real file paths or
  other private data into an issue, a pull request or a commit.

Read [CONTRIBUTING.md](CONTRIBUTING.md); its rules apply to you too.

## Working on the code (in a fork or locally)

- Rust, stable. The window uses egui/eframe; the `gui` feature is on by default.
- Build and test: `cargo build`, `cargo test`, `cargo clippy --features gui`,
  `cargo deny check` (licences: permissive only, see `deny.toml`).
- Test data: `python3 tests/demo/make_demo.py /tmp/demo` makes invented
  SolidWorks-like files. Never use or commit real customer files.
- `src/swfile.rs` reads references from SolidWorks files, `src/pack.rs` finds
  the files and writes the zips, `src/gui.rs` is the window, `src/update.rs` the
  update check. User texts live in `assets/lang/en.txt`, `sv.txt` and `de.txt`:
  change all three.
- Rules the app keeps: SolidWorks files are only read, never changed; nothing is
  written until the user presses Pack; folder dialogs on macOS must be the async
  ones run on a thread.
- Add a line under `## [Unreleased]` in `CHANGELOG.md`.
