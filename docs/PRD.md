# PVE Notepad: product requirements (version 1.0)

Status: release candidate line 0.9.x. The detailed behaviour is in [SPECIFICATION.md](SPECIFICATION.md).

## 1. Summary

PVE Notepad is a small, fast text editor for Windows, macOS and Linux that ships as one executable. It opens
instantly, handles very large files, never changes a file's line endings or encoding unasked, never loses unsaved
work, and treats Markdown as a first-class language. It is free and open source (MIT).

## 2. Problem and goal

People who edit text all day (developers, administrators, writers) need something between the system notepad and a
full IDE: instant start, no project setup, power tools for lines and blocks, reliable behaviour with legacy
encodings and mixed line endings, and good Markdown support. Existing options are either too bare, too heavy, or
tied to one operating system.

Goals for 1.0:
1. One binary per platform, no installer needed, settings and backups next to the program (portable) or in the user profile.
2. Open a 100 MB file in under a second and scroll it smoothly.
3. Lossless round trip: bytes in equals bytes out unless the user asks for a conversion.
4. No lost work: unsaved documents survive exit, crash and shutdown.
5. Markdown writing is fast: formatting bar, shortcuts, smart lists and tables, lint with quick fixes.
6. Looks native on Windows 11 (light and dark), usable by keyboard alone.

Non-goals for 1.0: plug-ins, project/workspace management, language servers, debugging, printing, real-time collaboration, a rich-text (WYSIWYG) mode.

## 3. Users and use cases

| User | Typical use |
| --- | --- |
| Developer | Quick edits of config, logs and source; clean-up with sort, align, column editing; `--wait` as `$EDITOR`. |
| Administrator | Reading large logs (follow mode, log colouring), editing files in odd encodings, regex replace. |
| Writer / documenter | README and docs in Markdown with live lint, tables, lists, links. |
| Anyone | Notes that are never lost, many tabs open for days, restored after a reboot. |

## 4. Product principles

1. **Lossless first.** Preserve line endings, BOM and encoding; save atomically; say what was detected and why.
2. **Never lose work.** Closing asks about changed documents; crash recovery is on by default, silent hot exit is a setting.
3. **Fast by construction.** Virtualised view, rope buffer, work off the UI thread; idle CPU near zero.
4. **Discoverable power.** Every command is in a menu, in the command palette and in the shortcut overview; menus are grouped by topic.
5. **Quiet UI.** One window, tabs, non-modal panels and banners instead of dialog chains.
6. **Small and honest.** One dependency-light binary; the About box and the notices tell exactly what is inside.

## 5. Scope of version 1.0 (all implemented in 0.9.x)

| Area | Capabilities |
| --- | --- |
| Files | New, open (dialog, drag and drop, command line, stdin), save, save as, atomic save, large files with progress, encoding detection (BOM, tags, UTF-8, UTF-16, statistical) and manual reload/save with an encoding, line-ending preservation and conversion, file watching with banner or auto reload, follow mode for growing logs. |
| Tabs and session | Tabs with MRU switching and Alt+1..9, middle-click close, close others/right, copy path, hot exit with backups, session restore, crash recovery, single-instance hand-over, `--new-instance`, `--wait`. |
| Editing | Undo/redo, clipboard extras (copy add, plain paste, paste history, clear), line commands, bookmarks, case conversion, comment toggling, enclose, insert tag, word completion, modify/align/wrap/sort lines, column (box) mode, block clean-up, text encode/decode helpers. |
| Search | Find/replace panel with plain, backslash-escape and regular-expression modes, case, whole word, no-wrap, history, live match count and highlight, replace all in one undo step, find selection, go to line. |
| View | Syntax highlighting with a 30-entry language list incl. log files, folding, indent guides, bracket matching, whitespace and line-break marks, current line, mark occurrences, long-line marker, line numbers, word wrap with hanging indent, zoom, light/dark/user themes, window title formats. |
| SQL and text tools | Menu and action bar by file type, SQL value lists, insert rows and T-SQL/PostgreSQL conversion with a dialect per tab, text clean-up for all files. |
| Markdown | Formatting bar with state indicator, inline/heading/block/list/table/link commands with shortcuts, smart Enter/Tab in lists and tables, table formatting, reference links and footnotes, lint MD001 to MD008 with squiggles, problems list and quick fixes. |
| Application | Command palette, keyboard shortcut overview, settings window, narrow-window layout (hamburger menu), About with update check, app icon and branding, command-line options. |

## 6. Requests for the next versions (not part of 1.0)

Prioritised proposals; the numbering matches section 12 of the specification.

| Priority | Request |
| --- | --- |
| P1 | Regex helper in the find panel (pattern library, test field, explain), advanced regex engine (look-around). |
| P1 | Recent files list and pinned files; reopen closed tab; tab drag-to-reorder and pinning; overflow tab list. |
| P1 | Follow link (Ctrl+click), convert inline/reference link, insert-table size picker, hover text on lint squiggles. |
| P1 | Find in all open tabs and find in files (folder search). |
| P2 | Quick Open: rename and reorder favourites, favourites in Save As, regular expressions and replace in the text search ([QUICK-OPEN.md](QUICK-OPEN.md)). |
| P2 | Script conversion for further dialects and further SQL, text, JSON, XML and CSV tools ([SQL-AND-TEXT-TOOLS.md](SQL-AND-TEXT-TOOLS.md)). |
| P1 | macOS app bundle with document types, notarisation guidance, Linux desktop file and AppImage; Windows installer (MSI/MSIX) and file association UI. |
| P2 | Rebindable shortcuts with conflict view; settings for default line ending, save policy and backup copy (`file~`). |
| P2 | Markdown hybrid styled view (headings scaled, markers dimmed) and split preview. |
| P2 | Multi-cursor editing, select next occurrence; split view of one file; persisted undo history. |
| P2 | Export to HTML/PDF and printing; spell check; EditorConfig support. |
| P3 | Tree-based folding and symbol outline; snippets; plug-in API; translations; screen-reader support (depends on the GUI toolkit). |

## 7. Platforms and distribution

Windows (x64, x86, ARM64), macOS (universal: Intel and Apple silicon), Linux (x64, x86, ARM64). Windows x64 is the reference platform; x86 and ARM builds are untested and may need rework. Built by a public CI
workflow; each release on GitHub has one archive per platform plus checksums. See [RELEASING.md](RELEASING.md).

## 8. Quality bar

- All automated tests pass and `clippy` is clean on every commit; headless tests cover every command and the file pipeline.
- Manual checklist ([TESTING.md](TESTING.md)) is run before each release on Windows, macOS and Linux.
- Targets: cold start to first frame under 100 ms, 100 MB open under 1 s, idle CPU about 0 %, release binary under 8 MB.
- Licence compliance: MIT for the project, notices for every dependency, no proprietary fonts or code shipped.

## 9. Risks and open questions

| Risk | Mitigation |
| --- | --- |
| GUI toolkit gaps (screen readers, IME corner cases) | Documented limitations, manual IME checklist, toolkit upgrades tracked. |
| macOS/Linux behaviour verified less than Windows | CI builds and tests on all three systems; manual checklist per platform; early testers. |
| Name or logo clashes with existing products | Trademark and reverse-image search before the first public release. |
| Syntax definitions licences | Per-language terms checked and listed in the notices before release. |
