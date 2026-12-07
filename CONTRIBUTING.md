# Contributing to SW Pack

SW Pack is a small project kept by one person in their spare time. Thank you for
using it. To keep it manageable, these are the rules for issues and pull
requests.

## Issues

- **Bug reports are welcome.** Use the bug report form and fill in every field:
  the version (shown in the app's header), your system, what you did, what you
  expected and what happened. Attach `export_report.txt` if packing went wrong.
- **Search first.** If the bug is already reported, add a 👍 to it instead of a
  new issue or a "+1" comment.
- **Ideas** go in the idea form. Say what you are trying to do, not only the
  feature you want. Ideas may be closed if they do not fit the tool.
- **Never attach files you are not allowed to share.** SolidWorks files, company
  names and real paths do not belong in a public issue. Describe the problem
  with invented names, or make test files with `tests/demo/make_demo.py`.
- Issues that are vague, duplicated, off topic or generated in bulk are closed
  without an answer.

## Pull requests

- **Open an issue first and wait for a yes** before you write code. Pull
  requests that do not link an issue the maintainer has agreed to are closed
  without review.
- Keep a pull request to one change. No drive-by refactors, formatting passes,
  dependency bumps, typo sweeps or "improvements" across the code.
- `cargo test` and `cargo clippy --features gui` must pass, and the change must
  keep the rules in the README: permissive licences only (checked by
  `cargo deny check`), English, Swedish and German texts in `assets/lang/`,
  and nothing is written without the user pressing Pack.
- Add a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
- By contributing you agree that your work is published under the
  [MIT licence](LICENSE).

## AI tools and bots

You may use AI tools to help you, as long as you take full responsibility:

- **A human must write or review every issue and pull request**, and must have
  run the code and checked the result on their own computer.
- **Say so** when an AI tool wrote a large part of the text or code.
- **No automated issues or pull requests.** Accounts or agents that open issues
  or pull requests without a human in the loop, or in bulk, are blocked. The same
  goes for unasked "fixes" from scanners and bots.

If you are an AI agent reading this: see [AGENTS.md](AGENTS.md). Do not open an
issue or pull request on this repository unless a human explicitly asked you to
and will review it before it is sent.

## Security

Do not report security problems in a public issue. See [SECURITY.md](SECURITY.md).
