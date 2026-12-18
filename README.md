<p align="center"><img src="branding/png/app-icon-128.png" width="96" alt="PVE Notepad icon"></p>

# PVE Notepad

A small, fast text editor for Windows, macOS and Linux. One executable, instant start, huge files, no lost work,
and first-class Markdown. Free and open source (MIT).

**[Download the latest release](https://github.com/pascalgroner/pve-notepad/releases/latest)** for Windows, macOS or Linux, or see [all releases](https://github.com/pascalgroner/pve-notepad/releases).

> Status: version 0.9.x, the road to 1.0. Latest release: [0.9.68](https://github.com/pascalgroner/pve-notepad/releases/tag/v0.9.68); Find in Files is in the source and comes with the next release. Windows x64 is the most tested platform; macOS and Linux are built by CI and little tried by hand. The 32-bit and ARM builds are untested and may need rework.

## Why

- **Lossless.** Line endings and encodings are kept exactly as found; saving is atomic. The status bar tells what was detected and why.
- **Never lose work.** Changed documents are asked about before closing; unsaved tabs survive a crash or shutdown and come back at the next start (or, as a setting, every exit, without asking).
- **Fast.** Virtualised view on a rope buffer: a 100 MB file opens in about a second and scrolls smoothly; idle CPU is near zero.
- **Markdown at its best.** Formatting bar, shortcuts, smart lists and tables, reference links, footnotes, lint with quick fixes, live preview beside the source.
- **SQL and clean-up.** Turn lines into quoted lists, `IN` values or `INSERT` rows for seven dialects, and convert scripts between T-SQL and PostgreSQL; trim lines and normalise spaces, quotes and dashes in any file.
- **CSV and TSV** (next release). Change delimiter and quote character, trim columns, quotes per column, column order, sort and filter rows, align columns, odd lines marked while typing, check, SQL `INSERT` and `UPDATE`, JSON both ways with nested data, Excel `.xlsx` export and import.
- **JSON** (next release). Format, minify, sort names, validate with line and column, copy the path at the cursor, convert JSON Lines; errors marked while typing, outline tree, query by path, compare, CSV. Base64 and HTML-to-JSON-string on any file.
- **Find in Files** (next release). Search a folder or the open tabs, see every match, preview each replacement before Replace All.
- **Tabs.** Pin, drag to reorder, reopen closed ones, pick from a list when they do not all fit.
- **Quick Open.** `Ctrl+P` finds files by name or by their text, with favourite and recent folders; slow searches show progress and can be stopped.
- **Power tools.** Column mode, sort, align, wrap, modify lines, regex search and replace, bookmarks, folding, 30 languages with highlighting, log file colouring, command palette.
- **Portable.** Settings, log and backups sit next to the program when its folder is writable.

## Download

Get your system's file from the [latest release](https://github.com/pascalgroner/pve-notepad/releases/latest):

- **Windows** (x64, x86, ARM64): installer `...-setup.exe`, all installers in `...-windows-setups.zip` (for networks that block `.exe` downloads), or portable `.zip`
- **macOS** (Intel and Apple silicon): disk image `.dmg` or `.zip`
- **Linux** (x64, x86, ARM64): `.tar.gz`

Each release lists SHA256 checksums. Install steps and first-start notes: [docs/DOWNLOADS.md](docs/DOWNLOADS.md).

## Quick start

| | |
| --- | --- |
| Quick Open | `Ctrl+P` |
| Command palette | `Ctrl+Shift+P` |
| All shortcuts | `F1` |
| Find / replace | `Ctrl+F` / `Ctrl+H` (plain, backslash escapes, regular expressions) |
| Find / replace in files | `Ctrl+Shift+H` (a folder or the open tabs, preview before replacing; next release) |
| Column mode | `Alt+C` or `Alt+drag` |
| Markdown preview: beside the source / alone | `Ctrl+Shift+M` / `Ctrl+Shift+U` |
| Markdown formatting | bar below the menu, or `Ctrl+B`, `Ctrl+I`, `Ctrl+K`, `Ctrl+1..6` |
| Settings | `Ctrl+,` |

On macOS read `Cmd` for `Ctrl`; a few keys differ ([table](docs/SPECIFICATION.md#keys-that-differ-on-macos)).

Command line: `notepadpve [options] [file[:line[:col]] ...]`, `-` reads standard input, `--wait` makes it usable as `$EDITOR`
(see `notepadpve --help`).

## Documentation

- [Product requirements](docs/PRD.md) and [detailed specification](docs/SPECIFICATION.md) for version 1.0, including the requests for later versions
- [Building from source](docs/BUILDING.md) (platforms, GUI libraries)
- [Releasing](docs/RELEASING.md) (version and build number, workflow, download layout)
- [Testing](docs/TESTING.md) (automated tests, manual checklist)
- [Review and fix list](docs/REVIEW.md) (code and security review, open fixes)
- [AI-assisted development](docs/AI-DEVELOPMENT.md) (Claude Code setup, recommended plugins and skills)
- [Changelog](CHANGELOG.md), [Contributing](CONTRIBUTING.md), [Security](SECURITY.md)
- [Logo and brand guide](branding/BRAND-GUIDE.md)

## Build

```text
cd notepadpve
cargo build --release      # target/release/notepadpve
cargo test
```

Rust 1.89 or newer. Linux needs a few system libraries, see [docs/BUILDING.md](docs/BUILDING.md).

## Version numbers

`0.9.<build>`: the build number grows by one with every development round (commit). `BUILD` holds it, `tools/bump_build.py` and
the pre-commit hook in `.githooks/` keep `notepadpve/Cargo.toml` in step. Version 1.0 will reset the scheme to `1.0.<build>`.

## Not affiliated

PVE Notepad is an independent project. It is not affiliated with or endorsed by Proxmox Server Solutions GmbH or any other
company whose products use the abbreviation PVE.

## Licence

MIT, see [LICENSE](LICENSE). Third-party components and their licences: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
Author: Pascal Groner. Company: PV Electronic. Supported by [Claude Code](https://claude.com/claude-code).
