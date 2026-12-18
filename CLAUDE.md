# PVE Notepad: instructions for Claude Code

Rust text editor (egui/eframe), Windows/macOS/Linux, first-class Markdown. Docs: `docs/PRD.md`, `docs/SPECIFICATION.md`.

## Commands
- Build: `cd notepadpve && cargo build --release`; test: `cargo test`; lint: `cargo clippy --all-targets` (must be clean).
- On Windows run cargo inside the Visual Studio developer environment (`VsDevCmd.bat -arch=x64`), not from a plain Git Bash.
- Version `0.9.<build>`: `BUILD` + `tools/bump_build.py`; the pre-commit hook (`git config core.hooksPath .githooks`) bumps it per commit.

## Structure
- `notepadpve/src/core`: editor model, encoding, search, text operations, Markdown helpers and lint, settings, themes, session store. No UI code, testable headless.
- `notepadpve/src/ui`: custom text view (`editor_view.rs`), app shell (`app.rs`, `app/*.rs`), find panel, viewer.
- `branding/`: logo kit and tools. `docs/`: specification and guides. `tools/`: release and maintenance scripts. `packaging/`: macOS and Linux files.
- `_archive/` is private and git-ignored: never publish or quote it.

## Rules
- One commit per work round, ultra-short message, no push, no repository creation or release without the owner's explicit go-ahead.
- Behaviour changes update `docs/SPECIFICATION.md` and add a changelog fragment `docs/changes/<name>.md` (see its README; `tools/release_notes.py --collect` joins them into `CHANGELOG.md` at release time); new behaviour gets a headless test.
- Parallel agents: branch from the integration branch (not `main`), touch only their own files plus their fragment, no edits to shared docs (SPECIFICATION, TESTING, CHANGELOG, `tests.rs` sections are added by the integrator); merge one branch at a time and run `cargo test` after each.
- Menus stay thematic and separate (File, Edit, Lines, ...); every command is also in the command palette and the shortcut overview.
- Do not mention other editors' names or code origins in code, comments or docs; keep dependencies and binary size small and record dependency licences (`tools/gen_third_party.py`).
- Source files may use CRLF on Windows; edit with tools that preserve line endings.
- Never store secrets or personal data in files or notes.
- Trademark/registration checks: start with TMview (https://www.tmdn.org/tmview) in the browser; one search covers Switzerland, EU, US and many other offices. Open a single office register only to confirm a hit or fill a gap, never run automated queries on the WIPO Global Brand Database, and keep the results in private notes (the name-check document is added later).

More: `docs/AI-DEVELOPMENT.md`.
