# Code and security review, 0.9.58 (2026-12-13)

Scope: the whole crate (about 20 700 lines), the release and CI workflows and the dependencies. Method: reading
the code that touches files, processes, the network, the single-instance port, links and the new Quick Open;
a search for panics (unchecked slicing, `unwrap`, underflow) in the editor and the UI; and a new randomized test
([`tests/odd_input.rs`](../notepadpve/tests/odd_input.rs)) that sends odd text (quotes, brackets, multi-byte
characters, emoji, control characters, line breaks) into every core text function and fails on a panic or a slow
call. Dependencies: no known vulnerability; 5 indirect crates are marked unmaintained.

Result: one crash (fixed), no remote attack surface, a few hardening gaps for shared computers and the release
pipeline, and some Quick Open details. The program has no network access except the update check (`curl`, https
only, 64 KB, 4 s) and the single-instance port on 127.0.0.1 with a random token.

## Fixed

| Id | Finding | Fix |
| --- | --- | --- |
| FIX-1 | SQL conversion crashed when a quoted name (`"name` or `[name`) was not closed and ended in a non-ASCII character: the closing quote was cut as one byte. Found by the randomized test (107 crashing inputs). | One helper strips the quotes safely; the test runs in every build. |
| FIX-2 | Quick Open checked recent files and favourites on the UI thread, so an offline share froze the window. | Checked in the background, one thread per drive or share; gone files are marked "not found". A typed folder path is looked up once per change, not every frame. |
| FIX-3 | With "Text in files", `error:404` searched only `error`. | The line suffix is read in name search only. |
| FIX-4 | On Linux and macOS the program's own files had the default rights. | Backups folder `0700`; backups, session, settings, instance file and log `0600`. A copy of a restricted document is also private while it is written. |
| FIX-5 | Saving used a fixed temporary file name and followed a link of that name. | `create_new` with a random name, retried on a clash. |
| FIX-6 | Every release job had write rights, actions were pinned by tag, the release build used the shared cache. | Write rights for the release job only, `contents: read` elsewhere and in CI, actions pinned to commits, no cache in release builds. |
| FIX-7 | The single-instance port read up to 256 MB before checking the token. | The token is checked first, within a few seconds; at most 64 connections wait for that. The message format is unchanged. |
| FIX-8 | `curl` (also `reg`, `cmd`) was started by name. | Started by the full system path. |
| FIX-9 | The token came from the standard library's hash seed. | 16 random bytes from the operating system. |
| FIX-10 | A partial path listed nothing; `~` was not the home folder. | Lists the matches in that folder; `~/` expands. In a text search typed text is never taken as a path. |
| FIX-11 | A file that failed to open stayed in the recent list. | Removed when the load fails. |
| FIX-12 | Follow mode read all new data at once. | 4 MB per poll. |
| FIX-13 | A clock subtraction could panic right after the computer started. | Checked. |
| FIX-14 | Preview images were decoded on the UI thread. | Decoded on their own thread, one at a time. |
| FIX-15 | A stopped search waits for an unreachable share to answer. | Accepted and noted in the specification (FIL-12). |

## Fix tasks

FIX-2 to FIX-6 were fixed in 0.9.60, FIX-7 to FIX-15 in 0.9.61; FIX-16 waits for the libraries. Priority: **P1** before the next release, **P2** in the next round, **P3** when the area is touched.

| Id | Prio | Area | Finding | Fix |
| --- | --- | --- | --- | --- |
| FIX-16 | P3 | Dependencies | `bincode`, `ttf-parser`, `zvariant`, `zvariant_derive`, `zbus_names` (through the GUI toolkit and the file dialog) are unmaintained; no fix exists. | Watch at each toolkit update. |

## Checks only the owner can do

| Id | Check |
| --- | --- |
| V-1 | Quick Open on a real screen: favourites, Alt+1..9, text search, a slow network folder with Stop. |
| V-2 | SQL conversion with your own scripts, run on SQL Server and PostgreSQL (APPLY, PIVOT, JSON). |
| V-3 | Markdown preview (Ctrl+Shift+M, Ctrl+Shift+U); the live view (R-10) starts after this. |
| V-4 | SQL menu, bar and dialect switch on a real screen. |

## Looked at, no change needed

- Links: web links need `http`, `https` or `mailto`; files open as text in a tab, never run; network shares are not
  opened from documents. The download link of the update check must be `https`.
- Preview images: size, pixel and memory limits before decoding.
- Single-instance port: loopback only, token checked, timeouts set.
- File associations: fixed registry commands, the program path quoted.
- Panics: the few `unwrap` calls outside tests are guarded; a panic in a frame is logged and the app goes on.
- Secrets: none in the repository; no telemetry.

Pinned actions do not update by themselves: raise the commit hashes in the workflows now and then.
