# SPEC 00 — Overview, goals, non-goals

## 1. What we are building

**FinalCommander** (`fcmd`) is a cross-platform orthodox file manager written in Rust:
two panels, a command line, a function-key bar, keyboard-first, with an internal viewer and
editor, a virtual filesystem layer (archives, SFTP, S3, …), a job engine for file operations,
and an extension layer (Lua + WebAssembly).

The interface is **strictly TUI**: a character grid in a terminal, local or over SSH, inside
tmux or a bare console. There is no GUI build, no GPU canvas, no desktop-toolkit backend — not
as an option, not later. Anything that cannot be expressed in cells, colours and keystrokes is
out of scope, and the few places where terminals do offer more (inline image protocols,
kitty keyboard reporting, OSC 52 clipboard) are used as *terminal* features behind capability
detection, never as a second UI.

Model: FAR Manager for the interaction grammar and plugin ambition, Total Commander and
Krusader for the tool set, Midnight Commander for Unix integration, yazi for the async engine
and preview pipeline. Licensing basis: `docs/01-licensing.md`.

## 2. Goals

- **G1 — Same muscle memory everywhere.** One binary, identical keys and behaviour on Linux,
  macOS and Windows. Keymap profiles (`far`, `mc`, `tc`, `nc`, `vi`) for people arriving from
  another commander.
- **G2 — Never block the UI.** Directory listing, sizing, hashing, previews, copying: all off
  the UI thread. 100k-entry directories scroll at full speed; a stalled network mount never
  freezes the panels.
- **G3 — Operations you can trust.** Explicit conflict handling, verified copies, preserved
  metadata, a visible job queue, resumable/cancellable work, and no silent data loss.
- **G4 — Scriptable and extensible.** Every action is a named command; keys, menus, macros,
  Lua and plugins all drive the same vocabulary. A sandboxed WASM ABI so plugins outlive
  internal refactors.
- **G5 — Honest and local.** No telemetry, no accounts, no background network traffic the
  user did not turn on (the release check of SPEC 11 §5 is a command, or a setting that is off).
  Config is human-readable TOML in a documented location; portable mode supported.
- **G6 — One file.** The product is a **single executable**. Every resource it needs is
  compiled in: themes, keymap profiles, all seven language catalogues, the help. It runs with
  an empty disk around it — no installer, no asset directory, no data files to deploy, nothing
  to break when a path moves.
  The only directory FinalCommander ever looks for is **`plugins/`**, and it is optional.
  User settings, when there are any, are **one file** (`fcmd.toml`) plus **one state file**
  (`fcmd-state.toml`) beside it — themes and keymaps are blocks inside that file, not a tree.
  Budget: < 20 MB binary, cold start < 50 ms, no runtime dependencies for the core features.

## 3. Non-goals

- Not an Explorer/Finder replacement with a single-pane shell-extension UX.
- No cloud sync service, no accounts, no "AI assistant" in the panel.
- No bundled proprietary blobs; no feature that requires a non-free component to work
  (RAR *write*, for example, is simply out of scope).
- **No installer and no asset tree.** Nothing is read from `/usr/share`, no theme or language
  files are deployed next to the binary, and a missing config file is a normal state, not a
  degraded one. A release is one executable (plus, if you want them, plugins in one folder).
- **No GUI.** No GTK/Qt/GPU backend, no "windowed mode", no web front end. The TUI is the
  product; a graphical file manager is a different program.
- Not a terminal multiplexer, though it embeds PTYs.

## 4. Users we design for

1. **The FAR/TC veteran on a new OS.** Wants the keys to work and the archive to open as a
   folder. Success = never reaches for the mouse, never reads the manual.
2. **The sysadmin over SSH.** Wants a working commander inside a 80x24 tmux pane on a jump
   host, with SFTP panels and a real shell underneath.
3. **The developer.** Wants fast navigation in huge repos, grep with jump-to-match, git-aware
   colouring, an editor that is good enough for a quick fix, and a scriptable interface.
4. **The migrant from mc.** Wants `mc` keys, subshell behaviour and `Ctrl+O`.

## 5. Interaction contract (non-negotiable)

1. The function-key bar always shows what `F1..F12` do *right now*, including modifier rows —
   **all twelve of them, in twelve equal boxes**, with the ones this screen or this modifier
   has no use for drawn empty. The bar is read sideways: `F5` is the fifth box along wherever
   one is in the program, and a bar that left out its unused keys would put `F7` where `F5`
   had been, which is how a reader learns to distrust it.
2. Every destructive action asks once, with the exact count and target shown, and has a
   `--yes`-equivalent setting for people who hate it.
3. Any operation longer than 300 ms gets a progress UI; any operation longer than 2 s is
   movable to the background without losing state.
4. `Esc` always backs out. `Ctrl+C` never kills the app while a job runs; it cancels the job.
5. The panel under the cursor never lies: after an operation the affected panels are refreshed
   and the cursor stays on a sensible item.
6. No modal dialog without a keyboard path; no feature reachable only by mouse.
7. Errors are shown with the OS error, the path, and an action (retry / skip / skip all /
   cancel). Never a bare "operation failed".

## 6. Quality gates (enforced in CI)

| Gate | Target |
| --- | --- |
| Cold start to first paint | ≤ 50 ms (Linux, release, warm cache) |
| Listing 100 000 files | first paint ≤ 120 ms, full sort ≤ 400 ms |
| Input-to-paint latency while scrolling | ≤ 16 ms p99 |
| Memory for 100 000-entry panel | ≤ 60 MB RSS |
| `cargo clippy -- -D warnings`, `cargo fmt --check` | clean |
| `cargo deny` (licences + advisories) | clean |
| `unsafe` outside `fcmd-platform` | forbidden by lint |
| Snapshot tests of the rendered screen | all platforms |
| Fuzz targets (path parsing, archive readers, keymap parser) | no new crashes |

## 6b. The help, and the manual page

`F1` opens a book with chapters, in FAR's window: the whole screen but a column each side.
The written chapters are cut at their `#` headings into **topics**, a page each; the contents
are a tree of the chapters with their topics under them, `Ctrl+PgDn`/`Ctrl+PgUp` read on to
the next topic or back, `Backspace` (or `Alt+F1`) returns along the pages one came through,
`Shift+F1` is the contents and `Esc` leaves from anywhere. The page `F1` opens is the keys of
the screen one is on — commands that say the same thing merged into one row, a run of
digits written `Alt+0…9` — followed by the topics of the chapter about that screen, which
`Enter` shows in the contents. Half of the chapters are prose, written under `docs/help/` and
compiled into the binary so the program carries its own manual and a release is still one
file; the other half — the keys, every command with the keys that reach it, every setting with
its value — is **generated at the moment it is opened**, from the keymap as loaded and the
configuration as it stands. A written list of keys is wrong the day after it is written, and a
help page that lies is worse than no help page.

The prose is wrapped by the renderer rather than by hand: the same page has to read on an
eighty-column terminal and on a wide one. **The renderer is the viewer's own Markdown view** —
the one `F4` turns on over a `.md` file — so a page looks the same whether one reads it with
`F1` or opens the file with `F3`: headings with a rule under them, bullets, tables drawn with
box characters, the inline marks taken off and the text under them coloured instead. The
generated chapters are written as Markdown too, their key tables as indented blocks, so one
renderer draws the whole book. The help dialog paints those runs with inks of its own
(`help.heading.fg`, `help.code.fg`, `help.marker.fg`, `help.link.fg`, `help.frame.fg`): the
syntax theme is written for a panel's dark background and a dialog is not one.

`F7` inside the help searches **every chapter at once** — the written ones in the reader's
language and the generated ones — for a word, in any case, and lists each line that holds it
under its chapter's name; `Enter` opens that chapter at that line, and `Esc` goes back to the
page the search started from. The chapters are searched as they are drawn, at the width of
the dialog, so a line found is a line one can see.

**The chapters are translated one at a time**, and the program is honest about which ones are.
Each chapter's name is a message id in the fifteen catalogues, so an index is always in the
reader's language; the prose of a chapter lives in `docs/help/<file>.md` in English and in
`docs/help/<lang>/<file>.md` where somebody has translated it. A chapter with no translation
for the language in force is shown in English, with one line above it — in that language —
saying so. An index translated over pages that are not, which is what this was before, tells
the reader the program is translated and then hands them something else; the note costs two
rows and tells the truth. Italian is translated; the other five are not yet. The site does the
same thing with the same files: a help index per language, and the note on the chapters that
are still English.

The manual page, `docs/fcmd.1`, is generated from the command line's own options by
`fcmd --man`, with the sections the options cannot tell — files, keys, exit status — written
once underneath. The options are one table in `crates/fcmd/src/cli.rs`, and the parser, `-h`,
`--help`, the error messages and the page are all written from it; since 0.40 there is no
argument-parsing library, and the words and layout are the ones `clap` printed before,
checked against it on some 40,000 command lines when it was replaced. The file in the repository is that output and a test fails when the two
differ, so a flag cannot exist without a line in the page, and a release that forgets to
regenerate it does not build.

## 7. Milestones

| M | Theme | Done when |
| --- | --- | --- |
| **M1** | Daily driver | two panels, navigation, selection, copy/move/delete/mkdir with conflicts and progress, command line + user screen, viewer (text), config/keymap, the built-in themes plus external theme loading, far+mc profiles, Linux/macOS/Windows builds |
| **M2** | mc/FAR parity | tabs, quick view/info/tree panels, filters, find files, archives (zip/tar/7z) read+write, job queue, editor, multi-rename, compare dirs, checksums, PTY subshell, trash, help system |
| **M3** | Commander parity | full VFS (SFTP/FTP/WebDAV/S3), connection manager, previews, syntax highlighting, macros, Lua API, WASM plugin ABI, diff viewer, synchroniser, elevated ops |
| **M4** | Beyond | multi-panel/windowed layout *inside the TUI*, plugin registry, native plugin ABI, special VFS (process/registry/git), headless CLI, split engine/UI over ssh |

Specs: `01-architecture`, `02-panels`, `03-file-operations`, `04-vfs`, `05-viewer-editor`,
`06-tools`, `07-config-theming`, `08-plugins`, `09-roadmap`, `10-menus-and-dialogs`,
`11-distribution`.
What is specified but not built yet is listed, item by item, in `../BACKLOG.md`.
