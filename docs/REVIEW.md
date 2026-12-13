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

## Fixed in this review

| Id | Finding | Fix |
| --- | --- | --- |
| FIX-1 | SQL conversion crashed when a quoted name (`"name` or `[name`) was not closed and ended in a non-ASCII character: the closing quote was cut as one byte. Found by the randomized test (107 crashing inputs). | One helper strips the quotes safely; the test runs in every build. |

## Fix tasks

Priority: **P1** before the next release, **P2** in the next round, **P3** when the area is touched.

| Id | Prio | Area | Finding | Fix |
| --- | --- | --- | --- | --- |
| FIX-2 | P1 | Quick Open | Opening the panel checks every recent file and favourite folder on the UI thread. An offline network share can freeze the window for many seconds. | Check in the background; show the items at once and grey them when the check fails. |
| FIX-3 | P1 | Quick Open | With "Text in files", a search like `error:404` searches only `error`: the `:number` line suffix is cut off. | Read the line suffix only in name search. |
| FIX-4 | P1 | Security | On Linux and macOS the backups of unsaved documents, the session, the settings and the instance file (with its token) are created with the default rights; on shared computers other users may read them. | Folder `0700`, files `0600` (Unix only). |
| FIX-5 | P1 | Security | Saving writes a temporary file with a fixed name (`.name.<pid>.tmp`) and follows an existing link of that name. In a folder others can write, a prepared link can redirect the write. | Create the temporary file with `create_new` and a random part; retry on a clash. |
| FIX-6 | P1 | Release | The release workflow gives write rights to every job, including the build jobs that compile third-party code; actions are pinned by tag, not by commit; the release build uses the shared build cache. | Write rights only for the release job, `contents: read` elsewhere and in CI; pin actions to commit hashes; no cache in release builds. |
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
