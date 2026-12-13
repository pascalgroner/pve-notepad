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

## Fix tasks

All P1 tasks (FIX-2 to FIX-6) were fixed in 0.9.60. Priority: **P1** before the next release, **P2** in the next round, **P3** when the area is touched.

| Id | Prio | Area | Finding | Fix |
| --- | --- | --- | --- | --- |
| FIX-7 | P2 | Security | The single-instance port reads up to 256 MB before it checks the token, with one thread per connection. A local program can make the window use a lot of memory. | Read the first line with a small limit and check the token first; limit open connections. |
| FIX-8 | P2 | Security | `curl` is started by name. If a `curl.exe` is placed beside a portable copy or early in `PATH`, it could run instead. | Use the system path (`%SystemRoot%\System32\curl.exe`, `/usr/bin/curl`). |
| FIX-9 | P2 | Security | The instance token comes from the hash seed of the standard library. It is random per process but not meant as a secret. | Take 16 bytes from the operating system (`BCryptGenRandom`, `/dev/urandom`), no new dependency. |
| FIX-10 | P2 | Quick Open | A typed partial path (`reports/inv`) lists nothing until Tab; `~` is not the home folder. | List the matches in that folder; expand `~`. |
| FIX-11 | P2 | Quick Open | A file enters the recent list before it has loaded, so a file that fails to open is listed too. | Note it after a successful load. |
| FIX-12 | P2 | Follow mode | A log that grew by gigabytes between two polls is read in one piece. | Read at most a few megabytes per poll. |
| FIX-13 | P3 | Quick Open | `Instant - 150 ms` can panic right after the computer starts. | `checked_sub`. |
| FIX-14 | P3 | Preview | Images are decoded on the UI thread (up to 20 MB), which can stutter once. | Decode in the background. |
| FIX-15 | P3 | Quick Open | A search stopped while the system waits for an unreachable share keeps its thread until the call returns. | Accept; note in the docs. |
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
