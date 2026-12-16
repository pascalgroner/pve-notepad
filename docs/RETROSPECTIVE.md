# Retrospective and hand-over, 12 to 16 December 2026 (0.9.62 to 0.9.68)

Purpose: what five working sessions did, what went well and badly, the actions that follow, and what a new session
needs to continue. Facts are from the session transcripts and the git history (34 commits, releases 0.9.65 and 0.9.68).

## 1. The sessions

| # | Span | Work | Result |
| --- | --- | --- | --- |
| 1 | 13 Dec, long (about 350 turns) | Test of the macOS build: icons, menu text too large, Markdown tables in the preview, Encoding menu merged into File, status bar with Info/Error indicator, Mac keymap, a high-effort code review | Many UI and keymap fixes, review findings fixed; became the "weekend work" (0.9.64) |
| 2 | 13 to 14 Dec, short | Side session: inside a macOS app bundle the program must not store data in the bundle | Data folder moved to the user folder for `*.app/Contents/MacOS` (TAB-6), two tests |
| 3 | 14 to 15 Dec | Continue the open work; macOS Cmd+Q skipped the save prompt | Quit asks like closing the window; started helper sessions |
| 4 | 14 to 16 Dec, the longest (about 420 turns, four context compactions) | Data-loss bug with `-N` / `--no-restore` and damaged backups; status bar sizes; cumulative release notes; release 0.9.65; tabs (R-3); Markdown review and six quick wins by three parallel agents; PR #2 and #3; release 0.9.68 | See section 2 |
| 5 | 15 Dec, short | Check installers and update, redesign the Windows installer, build the macOS app and a designed DMG, push and tag 0.9.67 | Installer script improved, DMG built locally; the 0.9.67 release run failed on CI (section 3) |

## 2. What was delivered

- Hot exit: a start with `-N`, `--new-instance` or `--no-restore` no longer overwrites backups; unreadable backups are kept as `damaged-*.txt`; an unreadable session file is not written over.
- macOS: Mac keymap and signs in menus, Cmd+Q asks about unsaved text, data outside the app bundle, DMG with install page, document types in Info.plist.
- UI: status bar 28 high with 24 buttons, short status messages with an Info/Error indicator, Encoding menu merged into File.
- Tabs (TAB-7): pin, drag to reorder, Ctrl+Shift+PageUp/PageDown, Reopen Closed Tab (Ctrl+Shift+T), overflow list.
- Markdown: Go to Heading and word counts (MD-9), wrap selection and paste URL as link (MD-10), clickable task boxes and tested code colours in the preview (MD-8). Further tasks MDI-1 to MDI-26 in [MARKDOWN-IMPROVEMENTS.md](MARKDOWN-IMPROVEMENTS.md).
- Process: one cumulative changelog section per build, releases 0.9.65 and 0.9.68 on GitHub with Windows setup, macOS DMG, Linux archives and `SHA256SUMS`.

## 3. What went well and what did not

Went well
- Tests first (headless harness in `ui/app/tests.rs`) caught real problems early; 362 tests, clippy clean at every commit.
- Logic in `core`, UI thin: new features were testable without a window.
- The owner kept control of outward steps (push, tag, merge) and each was explicit.
- Three agents in separate worktrees delivered six features in about ten minutes.

Went badly
- **Release 0.9.67 failed on CI.** The DMG script needs `rsvg-convert`; it exists on the developer Mac but not on the runner. The tag was pushed before anyone had seen that job run. Cost: an unpublished version, a second release, a deleted tag and release.
- **Agent merge was messy.** The agent branches started from `main`, not from the integration branch, so CHANGELOG, SPECIFICATION, TESTING and `tests.rs` all conflicted. My conflict resolution left a missing brace and duplicated MD-8 lines, found only by the compiler and a read-through.
- **Sessions got too long.** The main session was compacted four times; state lived in a summary. A usage limit also cut a turn in the middle of work.
- **Version drift.** The pre-commit hook that bumps the build was never enabled (`core.hooksPath` unset), so bumps were manual. 0.9.66 and 0.9.67 became changelog sections that were never released alone.
- **Unverified on real systems.** The Windows installer script was changed by reading only; no Windows machine ran it. Windows x86/arm64 and Linux x86/arm64 are untested. The new tab and Markdown features were never looked at in a running window by the assistant.
- Small clashes found late: Ctrl+Shift+T is "Task List" in Markdown documents, so reopen needs the menu there.
- The GitHub plugin connection fails (authorisation header); `gh` works.

## 4. Actions

| Id | Action | Why | Size |
| --- | --- | --- | --- |
| A-1 (done) | Run the Release workflow as a dry run on every change to `tools/make_dmg.py`, `packaging/**` or `release.yml` (manual trigger or pull request, build jobs only, no release step) | The 0.9.67 failure | S |
| A-2 (done) | Release checklist in RELEASING.md: CI green on `main`, dry run green, then tag; never tag before the dry run | Same | S |
| A-3 (done) | Enable the build hook (`git config core.hooksPath .githooks`) or make `tools/bump_build.py` run in the release PR template; document one choice | Manual bumps, unreleased versions | S |
| A-4 (done) | Changelog fragments: one small file per feature under `docs/changes/`, joined by `tools/release_notes.py` at release time | Removes the parallel-agent conflicts in CHANGELOG | M |
| A-5 (done) | Parallel agents: branch from the integration branch, touch only their own files plus a fragment, and no edits to shared docs; merge one at a time with `cargo test` after each | Merge mess | S (rule in CLAUDE.md) |
| A-6 | Keep one session per theme and write a short state note at the end of each (this file's section 5 is the template) | Compactions, usage limit | S |
| A-7 | Manual check on real systems: install and start every 0.9.68 file (Windows setup x64, DMG, Linux tarball), update check, drag and drop of tabs, pin mark, overflow list, task click, status bar counts | Never verified | M, owner |
| A-8 | Clear the open owner checks V-1 to V-4 in [REVIEW.md](REVIEW.md) | Open since the review | M, owner |
| A-9 | Measure the stripped release binary against NFR-3 (8 MB); the debug-info build is 8.46 MB | Size limit | S |
| A-10 | Decide the Markdown shortcut clash: keep reopen on Ctrl+Shift+T except in Markdown, or move Task List | Ctrl+Shift+T | S |
| A-11 | Code signing and notarisation plan (R-9); until then keep the first-start hint in the DMG and README | SmartScreen and Gatekeeper warnings | L |
| A-12 | Fix the GitHub plugin authorisation or remove it | Fails at every start | S |

## 5. State for the next session

- `main` = `origin/main` = release 0.9.68 (tag `v0.9.68`; tags `v0.9.54`, `v0.9.65` exist; `v0.9.67` was deleted). `version.json` says 0.9.68.
- Local leftover: branch `test-0.9.62` (merged, safe to delete). This retrospective is on branch `retrospective`, not pushed.
- Next roadmap steps (PRD section 6): 4 Find in files (R-7, R-16), then Markdown links and tables (R-4, R-5, R-6), packaging (R-9). Markdown tasks: MDI-1 outline, MDI-3 folding, MDI-4 table of contents, MDI-22 more lint rules, MDI-6 image paste.
- Rules that apply every round: read `CLAUDE.md`; headless test first; update SPECIFICATION and CHANGELOG; `cargo test` and `cargo clippy --all-targets` clean; one commit per round with an ultra-short message; no push, tag, release or repository step without the owner's explicit go-ahead; no other editors' names in code or docs.
- Know-how that is easy to forget: Windows needs the Visual Studio environment; macOS shortcut text goes through `ui::keys`; a key may differ in Markdown documents but never twice in the same place (checked by a test); session ownership uses `session.lock` and `window-*` folders (TAB-4, TAB-5); the tag must equal the version in `Cargo.toml`; the release workflow writes `version.json` itself and tolerates "no change".

Start prompt for a new session: "Read CLAUDE.md and docs/RETROSPECTIVE.md. Start with actions A-1 to A-3 (release safety), then A-4 and A-5, then continue the roadmap with step 4."
