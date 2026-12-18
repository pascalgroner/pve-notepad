Added
- Find in Files (Ctrl+Shift+H, Edit menu, command palette): search a folder (with subfolders and a file filter such as `*.rs, !*.min.js`) or the open tabs with match case, whole word and regular expressions. Every match is listed with its line; a click opens it.
- Replace in Files: the list shows what each match would become, files can be unticked, and Replace All asks once more. Open files are changed in their tab (one undo step, not saved); other files are rewritten with their own encoding and line endings, and a file that changed since the search is left alone and named.
