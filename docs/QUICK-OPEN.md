# Quick Open: favourite folders and file search (planned)

Status: **requested, not built**. Request R-16 in [SPECIFICATION.md](SPECIFICATION.md) section 12.

Requested: favourite folders marked with a star on a folder or on the folder that contains a file; search a file by
name with completion; a checkbox to include subfolders; compact and complete in its use.

## 1. Recommendation: beside the system dialog, not instead of it

The system's Open dialog cannot take stars or checkboxes. Rebuilding it means drives, network shares, cloud folders,
permissions and macOS access rules on three systems, and users lose what they know. So: `Ctrl+O` stays the system
dialog, and a small **Quick Open** panel on `Ctrl+P` does what the system dialog does badly. It looks and works like
the command palette.

```text
+--------------------------------------------------------------------+
| [ inv_2026                                                       ] |
| Folder: D:\work\sql  *  [change]        [x] Include subfolders     |
+--------------------------------------------------------------------+
| FAVOURITES   * sql     * logs     * docs                           |
+--------------------------------------------------------------------+
| > invoice_2026.sql          reports\2026              *   12.12.   |
|   invoice_2026_fix.sql      reports\2026\fixes        *   10.12.   |
|   inventory_2026.csv        .                         *   01.12.   |
|                                         3 of 1 204 files  searching|
+--------------------------------------------------------------------+
  Enter open   Ctrl+Enter keep panel open   Tab complete   Browse... Ctrl+O
```

## 2. Behaviour

- **Empty field:** recent files first, then the files of the current folder. This is the most common case.
- **Typing:** fuzzy match on the file name; the folder path counts less. `Tab` completes the name or the next folder.
  A typed path (`D:\work\`, `..\`) lists that folder.
- **Folder:** starts at the folder of the current file. A click on a favourite switches it; `Alt+1..9` too.
- **Star:** on the folder line and at the end of each result row (stars the containing folder). Click again removes it.
  Favourites are kept in the settings file, can be renamed and reordered, and a missing folder is shown greyed.
- **Include subfolders:** off by default, remembered. Searching runs in the background, can be stopped by typing or
  `Esc`, skips `.git`, `node_modules`, `target` and links that loop, and stops at 50 000 files with a note.
- **Keyboard first:** every action works without the mouse; focus goes back to the text on close (`Esc`).
- **States:** searching (with count), nothing found (offers "include subfolders" and "Browse..."), folder not
  readable, limit reached.
- **Narrow window:** the panel takes the full width; the date column goes first, then the path.

## 3. Tasks

- [ ] OPEN-1 Quick Open panel on `Ctrl+P`, File menu and command palette
- [ ] OPEN-2 Recent files (part of R-3)
- [ ] OPEN-3 Favourite folders with stars, kept in settings
- [ ] OPEN-4 Search by file name with completion
- [ ] OPEN-5 "Include subfolders", background search with limits and stop
- [ ] OPEN-6 Folder path typing and completion
- [ ] OPEN-7 `name:line` opens at that line
- [ ] OPEN-8 Favourites also in the File menu (open the system dialog there)

## 4. Challenged points

1. Own panel beside `Ctrl+O`, or replace the system dialog? Proposal: beside it (section 1).
2. Recent files were not asked for. Proposal: include them; they save more clicks than favourites.
3. Stars on single files too? Proposal: no. Folders only; recent files cover single files.
4. Search inside file contents? Proposal: not here; that is "find in files" (R-7).
5. Slow network folders: subfolder search can take minutes. Proposal: the limit and stop above, no index.
6. Save As with favourites too? Proposal: later, the system dialog stays.
