# Changelog

Versions are `0.9.<build>` until 1.0 (see README, "Version numbers"). Newest first. The release workflow uses the
section `## [<version>]` as the text of the GitHub release.

## [0.9.53] - 2026-12-12

### Changed
- Building from source needs Rust 1.89 or newer (the documented 1.82 was too low for the current libraries).
- About names the author (Pascal Groner), the company (PV Electronic) and the support by Claude Code.

## [0.9.51] - 2026-12-12

### Changed
- Tabs are flat with a thin line between them; the close cross shows on the active tab and under the pointer.

## [0.9.50] - 2026-12-12

### Fixed
- The close cross on a tab works (it asks about changes like File > Close Tab) and is centred in the tab.

## [0.9.49] - 2026-12-12

### Added
- Markdown preview, beside the source (Ctrl+Shift+M) or alone (Ctrl+Shift+U), also on the formatting bar and in the Markdown menu. Both sides scroll together; local PNG, JPEG and GIF images are shown; nothing is loaded from the network.

### Fixed
- The window was redrawn without pause, even when nothing happened, which used processor time (a whole core while the screen was locked).

## [0.9.48] - 2026-12-12

### Changed
- The Windows installer's folder is `pve-notepad` (no space). An existing installation keeps its folder when updated.

## [0.9.47] - 2026-12-12

### Changed
- Closing the app with changed documents now asks Save all / Don't save / Cancel. The former silent hot exit is the setting `ask_on_close = false` (it replaces `hot_exit`).
- Text that matches the saved file again no longer counts as changed.

## [0.9.46] - 2026-12-12

### Added
- Windows installer: folder and all-users/current-user choice, add to PATH, "Open with" entries, file types to open directly (`.md`, `.log`, `.txt` ticked), and a check for a newer version at start (4 seconds at most).

### Changed
- Check new Version gives up after 4 seconds (was 8).

## [0.9.45] - 2026-12-12

### Added
- Markdown: Insert Image (Ctrl+Shift+I) opens a file dialog and links the chosen file, relative to the document where possible. It no longer takes an address from the clipboard; use Insert Link for web addresses.

## [0.9.44] - 2026-12-12

### Fixed
- The source did not compile since the previous commit (a removed module was still declared).
- Shortcuts with an extra Shift or Alt ran the shorter one: Ctrl+Shift+W closed the tab instead of Wrap to Column, Shift+F2/F3 went forward, Ctrl+Shift+F2 toggled instead of clearing bookmarks, Ctrl+Shift+F5/F9 inserted the wrong text, Ctrl+Alt+F opened Find instead of folding.
- Enter now keeps the indent of the line, and continues quotes in Markdown.

### Added
- Application tests against the specification, program tests and a traceability table in `docs/TESTING.md`.

## [0.9.41] - 2026-12-12

First version prepared for the public repository.

### Added
- Markdown lint MD001 to MD008 with squiggles, problems list, F8 / Shift+F8 / Ctrl+. and quick fixes.
- App icon and logo kit (`branding/`), About dialog with update check, `version.json` based update address.
- Release preparation: MIT licence, third-party notices, product requirements and specification, build workflows for Windows (x64, x86, ARM64), macOS (universal) and Linux (x64, x86, ARM64), build-number tooling.

### Earlier development (summarised)
- Core editor: tabs, hot exit and session restore, atomic save, encoding detection and line-ending preservation, large files, file watching and follow mode, single instance and command line.
- Editing tools: line, block, convert, sort, align, wrap, modify, enclose, complete word, column mode, bookmarks, folding, comment toggling.
- Search: find/replace panel with plain, backslash and regex modes.
- View: syntax highlighting (30 languages, log files), themes, word wrap with hanging indent, zoom, responsive layout with hamburger menu.
- Markdown: formatting bar and commands, smart lists and tables.
- Command palette, shortcut overview, settings window.
