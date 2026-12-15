# Changelog

Versions are `0.9.<build>` until 1.0 (see README, "Version numbers"). Newest first. There is one section per build
that was pushed or merged, not one per commit; earlier sections stay. The text of a GitHub release collects all
sections since the previous release.

## [0.9.68] - 2026-12-15

### Fixed
- The release build of the macOS disk image failed on the build server (a tool for the background picture was missing); 0.9.67 was never published, 0.9.68 carries its changes.

## [0.9.67] - 2026-12-15

### Installers
- macOS: the release now ships `pve-notepad-<version>-macos-universal.dmg` with a branded install page (app, arrow, Applications folder, first-start note); built by `tools/make_dmg.py`. The app's Info.plist declares text, Markdown and log document types, so "Open With" lists PVE Notepad.
- Windows installer: closes a running copy during an update, optional desktop shortcut, publisher, support and update links, Windows 10 minimum, "Start" after setup runs as the normal user.

### Added
- Markdown preview: fenced code blocks are coloured by their language (unknown languages stay plain); a click on a task box toggles it in the source.
- Markdown: typing `*`, `_`, a backtick, `[`, `(` or `~` with a selection wraps it; pasting a web or mail address over a selection makes a link. Setting `markdown_wrap_selection` (on by default).
- Go to Heading in the command palette (Markdown documents): fuzzy-pick a heading, the caret jumps to it; headings in fenced code are ignored. The status bar of Markdown documents shows words, reading time (200 words per minute) and the words of a selection.

## [0.9.66] - 2026-12-15

### Added
- Tabs: pin them, drag them to reorder (or Ctrl+Shift+PageUp / PageDown), reopen closed ones (Ctrl+Shift+T), and pick from a list when they do not all fit.

## [0.9.65] - 2026-12-14

### Changed
- Status bar: 28 high, and all its buttons, zoom included, have the same height.

## [0.9.64] - 2026-12-14

### Changed
- The Encoding menu is gone: Reload as, Save with encoding and Convert line endings are in the File menu below Open Recent.
- macOS: a Mac keymap (Cmd+Option+F replace, Cmd+L go to line, Cmd+G find again, Option and Cmd for moving through text, Control instead of Option for commands); menus, hover texts and the shortcut list show it. The table is in the specification.
- Status messages are short: long ones and failures show as an Info or Error indicator with a details popup, after INS/OVR.
- Tabs, menu, toolbar, status bar, editor and preview share one left edge; buttons have a slight border.
- Insert Link, Image, Table and Note left the formatting bar (they stay in the Markdown menu).
- macOS: modifier keys are shown as signs in menus, hover texts and the shortcut list; menus line them up like the system menus. Windows and Linux write them out.
- macOS: the interface uses the system font.
- The status bar is slimmer.
- The line comment is shown as Ctrl+/ (Ctrl+Q still works on Windows and Linux).

### Fixed
- A start with `-N`, `--new-instance`, `--no-restore` or with "Restore tabs at start" off no longer overwrites or deletes the backups of the previous session or of a running window. Such a window keeps its own backups, asks before closing with unsaved changes, and what a crash leaves behind comes back at the next normal start.
- A session file that cannot be read is no longer written over.
- A backup that cannot be read is kept as `damaged-*.txt` (the message says where) instead of being deleted at the next save.
- macOS: Cmd+Q, the Quit menu and the Dock ask about unsaved changes like closing the window (they ended the program without asking, and could lose the newest text).
- A submenu without room to the right is no longer hidden behind its menu.
- A Markdown format button with the caret at the end of the text no longer causes an internal error.
- macOS: inside an app bundle, settings, log and backups go to the user data folder, not into the bundle (this broke the code signature and lost them when the app was replaced).
- macOS: submenu arrows and the menu, check box and close signs no longer show as empty boxes.
- Zoom, new tab, menu and search history buttons have a hover text; greyed Undo and Redo show theirs too.
- macOS and Linux: the action bar draws its icons when the Windows icon font is missing (they showed no icons before).

## [0.9.63] - 2026-12-13

### Added
- Quick Open (Ctrl+P): find a file by name or by the text inside it, in one folder or with its subfolders; recent files first; `name:12` opens at a line.
- Favourite folders with stars (on the folder or on a file's row), Alt+1..9; recent folders; File > Open Recent.
- Searches run in the background with progress (files, folders, current folder) and can be stopped; slow network folders stay usable.
- SQL conversion: `CROSS` / `OUTER APPLY` and `JOIN LATERAL` both ways, `PIVOT` to filtered aggregates, `FILTER` to `CASE`, JSON functions and operators, `TEXT` / `NVARCHAR(MAX)` / `json` types.
- SQL files have their own menu and action bar: quoted and number lists, values for IN, list on one line, back to plain lines, insert rows and INSERT statements, and conversion between T-SQL and PostgreSQL (the rest is marked TODO).
- SQL dialect per tab (T-SQL, PostgreSQL, Oracle, MySQL, MariaDB, SQLite, ANSI), switched in the status bar; more SQL file endings.
- Manipulation > Clean Up Text for every file: trim lines, normalise spaces, apostrophes, quotes, dashes and underscores, remove invisible and typographic characters.

### Changed
- The Markdown menu shows for Markdown files only; the SQL menu for SQL files only.

### Fixed
- Converting a script with an unclosed quoted name that ends in a non-ASCII character no longer crashes. A new test sends random odd text into every text function.
- Quick Open no longer waits for an offline network share when it opens; a text search for something like `error:404` or `</div>` searches all of it.
- A partly typed path lists the matches in that folder, and `~` is the home folder.
- A file that fails to open does not stay in the recent files.
- Follow mode reads a very large backlog in pieces; images in the Markdown preview load in the background.
- The core library builds and tests without the window part again (`--no-default-features --lib`).

### Security
- Linux and macOS: backups of unsaved documents, session, settings, instance file and log are readable by the owner only.
- Saving writes through a new temporary file with an unguessable name, so a prepared link cannot redirect it.
- Releases are built with read-only repository access except for the publishing step, with actions pinned to a commit and without a build cache.
- The single-instance port checks its token (now from the operating system's random numbers) before reading a message and limits waiting connections.
- `curl` and the other system programs are started by their full path.

### Coming next
1. **Tabs:** reopen a closed tab, drag to reorder, pinned tabs.
2. **Find in files:** search all open tabs, replace in files, regular expressions in Quick Open.
3. **Markdown live view:** formatting shown in the editor itself.
4. **Markdown links and tables:** Ctrl+click on links, table size picker, hints on squiggles.
5. **SQL conversion II:** `DATEDIFF`, variables, procedures, `UNPIVOT`, `OPENJSON`; then Oracle, MySQL, MariaDB and SQLite.
6. **Packaging:** macOS app bundle, Linux AppImage, signed Windows installer.

The full plan is in [docs/PRD.md](https://github.com/pascalgroner/pve-notepad/blob/main/docs/PRD.md), section 6.

## [0.9.54] - 2026-12-12

First public release of PVE Notepad, a small, fast text editor for Windows, macOS and Linux with first-class Markdown.
It is free and open source (MIT).

### Highlights
- **Keeps your files as they are:** line endings and encodings are preserved, and saving is atomic.
- **Does not lose work:** closing asks about changes, and unsaved tabs come back after a crash or shutdown.
- **Handles large files:** only what is visible is drawn.
- **Markdown:** formatting bar, shortcuts, smart lists and tables, footnotes and reference links, checks with quick fixes, and a preview beside the source (Ctrl+Shift+M) or alone (Ctrl+Shift+U).
- **Editing tools:** column mode, sort, align, wrap, line commands, regular-expression search and replace, bookmarks, folding.
- **Highlighting** for about 30 languages, and colouring for log files.
- **Command palette** (Ctrl+Shift+P) and shortcut overview (F1).

### Downloads
- **Windows:** `...-setup.exe` to install, or the `.zip` to run without installing. Choose `x64` for most PCs.
- **macOS:** `...-macos-universal.zip` (Intel and Apple silicon).
- **Linux:** `...-linux-x64.tar.gz`.
- `SHA256SUMS` lists the checksum of every file.

### Good to know
- The programs are not code-signed: Windows SmartScreen and macOS will warn at the first start. See [how to install](https://github.com/pascalgroner/pve-notepad/blob/main/docs/DOWNLOADS.md).
- Windows x64 is the most tested platform. macOS and Linux are built and tested automatically but little tried by hand.
- The 32-bit and ARM builds are untested.
- The network is used only to check for a new version: from About, and by the Windows installer when it starts.

Author: Pascal Groner, PV Electronic. Supported by Claude Code.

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
