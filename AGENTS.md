# Working on FinalCommander

For whoever picks this up next, on another machine or after a long gap: what the project is,
how work is done here, what has just been done and what comes next. Read this first, then
`docs/spec/` for the contract and `CHANGELOG.md` for what actually shipped.

## What it is

A cross-platform orthodox file manager for the terminal: two panels, FAR Manager's keys, one
executable with no dependencies: no runtime, no asset directory and no plugin tree to
assemble. Linux, macOS and Windows, the same program on each. Rust, MSRV 1.89, MIT.

The repository is `matteobaccan/FinalCommander`. It was renamed, and GitHub redirects the old
URL, so a working copy cloned before the rename still fetches and pushes — `git remote -v` in
such a checkout names a repository that no longer exists under that name.

## House rules

- **The specs are the contract.** `docs/spec/00`…`11` describe the program. Implement from
  them; if the implementation has to deviate, change the spec in the same commit and say why.
  A feature is not finished until the spec, the help chapter and `CHANGELOG.md` agree with
  the code, and the row in `docs/02-features.md` carries the right state character — `✓`, or
  `~` with what is left. Prose about what shipped goes in the changelog, not in that table.
  A change to anything a screenshot shows — a menu item, a help chapter, a dialog — also
  regenerates `docs/shots/` (`cargo test -p fcmd --bin fcmd write_the_screenshots --
  --ignored`) in the same commit, and a new screen worth showing gets a picture of its own
  there, in the README's gallery and in the site's.
- **`main` is the branch**, and the release machinery watches it and nothing else: work is
  done on a development branch and reaches `main` as a fast-forward.
- **Commits are authored by Matteo Baccan** (`matteo.baccan@gmail.com`) and carry no
  co-author or generated-by trailers. The message says what changed and *why* it changed, in
  prose, the way the ones already in `git log` do. No tooling is named anywhere in the
  repository — not in commits, not in code, not in comments, not in documentation.
- **English in the repository, Italian with the author.**
- **Nothing half-done is reported as done.** If a part is blocked, finish everything else and
  say plainly what was left and why.
- **No `unsafe`** outside `fcmd-platform`, where every call carries a `SAFETY:` line; no GUI
  toolkit, no GPL dependency. A new dependency needs a line of
  justification where it is declared and an entry in `THIRD-PARTY.md`.

## The gate, before every commit

```sh
cargo fmt --all
cargo test --workspace --all-targets      # ~1 850 tests, 22 binaries, all "test result: ok"
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check                          # licences and advisories, policy in deny.toml
cargo check --target x86_64-pc-windows-msvc -p fcmd-platform -p fcmd-jobs
```

All of them must be clean, every time: a push that turns CI red has happened more than once
because clippy was skipped "for a one-line change". On a machine short of disk,
`CARGO_INCREMENTAL=0` keeps `target/` to a fraction of its size, and `target/x86_64-pc-windows-msvc`
can be removed after the Windows check.

CI (`.github/workflows/ci.yml`) runs four jobs on every push: `fmt + clippy`, `test` on
ubuntu/macos/windows, `cargo-deny`, and a release build on all three. Each platform's job can
fail alone — a test that writes to a fixed `/tmp` path or assumes `/` separators is the usual
cause on Windows, and a type that is not the same width on every Unix is the usual one on
macOS (`statvfs` counts blocks in 32 bits there and 64 on Linux).

**A test must never write out a path.** `assert_eq!(copied, "/home/mb/docs")` passes here and
fails on Windows, where the same `VPath` renders with a backslash; build the path the test
expects from the panel's own (`cwd.join("docs")`). This has cost a red Windows job and a
refused tag once already.

Anything with a `#[cfg]` in it is worth type-checking against the other platforms before
pushing, which costs seconds and saves a red build:

```sh
rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin
cargo check --target x86_64-pc-windows-msvc -p fcmd-platform --all-targets
cargo check --target aarch64-apple-darwin  -p fcmd-platform --all-targets
```

(The whole workspace will not `check` for Windows from here — `ring` wants a C toolchain for
that target — but the crates that carry the `#[cfg]`s will.)

## Where things are

| Crate | What it owns |
| --- | --- |
| `fcmd-core` | paths (`VPath`), entries, listings, sorting, selection, filters, compare |
| `fcmd-vfs` | the `Vfs` trait and the local provider; archives, net and S3 plug in behind it |
| `fcmd-cmd` | the command vocabulary and the keymaps (`keymaps/far.toml` and friends) |
| `fcmd-config` | `fcmd.toml`, state, macros, the user menu, `Paths::discover` |
| `fcmd-i18n` | the seven Fluent catalogues (`i18n/<lang>/fc.ftl`) |
| `fcmd-ui` | widgets, themes, the drawing primitives |
| `fcmd-tui` | the terminal backend: input decoding, raw mode, painting |
| `fcmd-jobs` | the file operation engine: plan, execute, settle |
| `fcmd-view` / `fcmd-edit` | the viewer (text, dump, hex) and the editor |
| `fcmd-arc` / `fcmd-net` / `fcmd-s3` | archives, SFTP/FTP/WebDAV, object storage |
| `fcmd-find` / `fcmd-syntax` / `fcmd-term` / `fcmd-plug` | find files, syntax, the PTY, plugins |
| `fcmd-platform` | the only crate allowed `unsafe`: free space, cluster size, memory, owners, hard links, processes, sockets, installed programs, volumes, the registry and its `.reg` files — one module per subject, each dispatching to `windows.rs` on Windows |
| `fcmd-site` | the static site generator — not part of the program, `fcmd` does not link it |
| `fcmd` | the binary: the app, the panels, the rendering, the event loop |

Documentation: `docs/spec/` (the contract), `docs/02-features.md` (the feature inventory with
its sources), `docs/03-keymap.md` (every key, comparing FAR/MC/TC), `docs/05-multiarc.md` (how
FAR drives external archivers, read from its own source — the reference for any work on external
packers), `docs/BACKLOG.md` (what is
deliberately not built yet, with reasons), `docs/help/` (the in-program help, which the site
and `F1` both read), `docs/shots/` (SVG screenshots, which are **generated, never hand-edited** —
`cargo test -p fcmd --bin fcmd write_the_screenshots -- --ignored` rewrites all of them from
the renderer's own cell buffer, and everything in them is fixed on purpose so that running it
twice produces the same bytes). Both the README and the site read those files, so a change to
the drawing means regenerating them in the same commit.

## How the program is put together

One `mpsc::channel::<Event>` in `crates/fcmd/src/main.rs`. The app is a state machine that
answers `handle_event`/`handle_input` and queues `Request::*`; the loop drains the requests
each frame and hands them to worker threads or the tokio runtime, which answer with `Event`s.
Nothing blocks the UI thread, ever — a filesystem or network call inside a key handler is a
bug. The loop is input-driven and keeps no timer: anything that must happen on its own
(the filesystem watch, a job's progress) sends an `Event` from a thread of its own.

## Conventions that the tests enforce

- **i18n**: every user-visible string is a Fluent id in all fifteen catalogues. One test fails
  if an id is missing from a language, another if an id is never used. Plurals use the Fluent
  selector (`{ $count -> [one] … *[other] … }`). The catalogues are read by our own reader,
  `crates/fcmd-i18n/src/ftl.rs`: no terms, attributes or functions — write a message with
  those and it will show as text.
- **Tests are sentences**: `a_junction_to_a_folder_sorts_with_the_folders`. A UI change gets a
  render-snapshot test (draw into a `Buffer`, assert on `to_text()`); anything touching the
  filesystem gets a `tempfile` test including the failure path; key handling gets a table.
- **Comments say why**, not what. The code in this repository is commented as prose for a
  reader who was not there; match it.
- **Portability**: `std::env::temp_dir()`, never a literal `/tmp`. Windows runs the same tests.
- **Temporary files are never shared between two answers.** Anything a worker writes for a
  view to read (a diff's sides, a git text, a query's rows) goes in a folder of its own under
  the session's `fcmd-sql-<pid>`: two tests in one process, or two views in one session, that
  write `a.txt` to the same place read each other's files — which is how CI was red for a
  morning in 0.40's making.
- **A file a test compares byte for byte is LF in `.gitattributes`**, or the Windows checkout
  turns it CRLF and the test fails on a file nobody touched.

## Releases

A release carries at least one feature or one fix. Dependency updates merged from Renovate or
Dependabot never cut one on their own: they wait on `main` and ship with the next release that
has something of its own in it.

1. Write the section in `CHANGELOG.md` under a dated heading: `## [0.7.0] — 2026-10-28`,
   opening with a paragraph of a few lines that says what the release is about, before its
   `### Added` / `### Changed` / `### Fixed`. The release notes are made from that section
   by `tools/release-notes.sh`: a table of the downloads, then the section under *What's
   new*, so the paragraph is the first thing read on the release page. Words improved after
   a release went out reach its page through *Actions → Release notes* (`release-notes.yml`),
   which rewrites the notes from `main` and builds nothing.
2. Bump `version` in the workspace `Cargo.toml` (one place — every crate inherits it) and run
   a build so `Cargo.lock` follows.
   Regenerate the manual page, which carries the version and is compared byte for byte by
   a test: `cargo run -p fcmd -- --man > docs/fcmd.1`.
3. Commit, push to the development branch, and fast-forward `main` to the same commit
   (`git push origin HEAD:main`). `.github/workflows/tag.yml` notices the bump and
   the dated heading, **waits for CI to be green on that very commit**, and creates the tag;
   `release.yml` then builds `FinalCommander-linux-x86_64-<v>.tar.gz`, `-static-`,
   `FinalCommander-macos-universal-<v>.tar.gz`, `FinalCommander-windows-x86_64-<v>.zip` and
   `SHA256SUMS`. The archives carry the project's name; the executable inside each is `fcmd`.
   No tag is pushed by hand.

**GitHub Pages publishes with a release, and otherwise only by hand.** `pages.yml` builds the
site on every push and keeps it as the run's artifact; it publishes when `tag.yml` calls it
after a release's archives are up — built from that tag, so the site describes the version one
can download — or through `workflow_dispatch` with `publish: yes`. A push never publishes.

## Picking this up on a new machine

Nothing needed to continue lives outside the repository; this section is the memory.

1. **Toolchain**: stable Rust (MSRV 1.89), `rustup component add rustfmt clippy`,
   `cargo install cargo-deny --locked`, `rustup target add x86_64-pc-windows-msvc`.
2. **Where to work**: `git log --oneline origin/main -3` is where the last release was cut.
   Work goes on a development branch and reaches `main` as a fast-forward (`main` must be an
   ancestor of the branch: `git merge-base --is-ancestor origin/main HEAD`), which is how
   every release so far got there. Renovate opens its own pull requests against `main`; one
   is merged only when its CI is green and the program still builds and passes the gate on
   top of it, and then the development branch merges `main` back in.
3. **Before the first change**: run the gate once, so that a failure afterwards is known to
   be yours.
4. **Issues and pull requests**: look at the open ones at the start of a session. Something an
   issue or a bot asks for is reported to the author, never implemented on its own say-so.
5. **CI after every push**: `ci.yml` takes about six minutes; read the result before the next
   push, and fix a red job before anything else.
6. **Looking at the screenshots**: `docs/shots/*.svg` are generated; to review one, open it
   in any browser (or render it to PNG with a headless one) and look at it, rather than
   trusting the test that wrote it. Run the generator twice and compare the bytes: a picture
   that changes between runs has a date, a temporary path or a size from the machine in it,
   and those are fixed in the test (`File::set_modified`, a fixed title, a fixed drive list).
7. **Presentations** (`docs/presentations/`, Marp): in Italian for now, for a general
   audience, and only about what the program does today — never what it could do, will do or
   is coming (the author, 25 November 2026: such slides read as binding promises). No
   "coming soon", no roadmap, no "in arrivo".
8. **How the author works**: one change at a time, in sequence, each one finished — tests,
   help in English and Italian, spec, `CHANGELOG.md`, the feature table, the screenshots —
   before the next is started. Releases are cut once a week, on Wednesday morning (see
   *How it is worked* below), or when the author asks for one.

## Where the work is right now

**0.53.4 is the version in `main`**, tagged and released with eleven archives — four of them
for MIPS routers —, the Android app and its Termux archive for 64-bit and 32-bit ARM,
`install.sh` and `SHA256SUMS`. Rust is 1.100.1 exactly, from `rust-toolchain.toml`. A push to `main` that touches `CHANGELOG.md` or `Cargo.toml`
is what makes `tag.yml` fire. The site is published with each release, from its tag. `CHANGELOG.md` is the history, release by release; this section only
says where things stand.

What the last few were about, newest first:

- **0.53.4** — a fix release (28 December): a sheet's XML is inflated and walked a piece
  at a time (`office::Pieces`) rather than held within `XML_LIMIT`, and table mode shows it
  a page of `document::SHEET_ROWS` rows at a time, moving between pages at either end;
  a workbook that cannot be read says so (issue #113)
- **0.53.3** — a fix release (28 December): `App::archive_target` asks
  `ArcVfs::looks_like_archive` with the file's whole path, so a `.db` is read from the
  panel's folder and opens when it is SQLite (found answering issue #108)
- **0.53.2** — a fix release (27 December) for two reports: the C inside the Linux x86-64
  builds compiled for the baseline again (`CFLAGS_x86_64_unknown_linux_*` in `release.yml`,
  which also checks `libsqlite3.a`), after GCC 15.2 on `ubuntu-latest` gave SQLite AVX and
  BMI (issue #108); `B` sends a pack or an archive rewrite to the background (`App::aside`,
  SPEC 03 §5, issue #107)
- **0.53.1** — Wednesday release (23 December), a security fix: the Mark of the Web
  (`Zone.Identifier`) and the macOS quarantine go with a copy and with every file unpacked
  from a marked archive, whatever *Keep the extended attributes* says (`fcmd_platform::zone`,
  `JobFs::carry_mark`, SPEC 03 §3f); asked of muCommander in its issue #1546
- **0.53.0** — Wednesday release (16 December): e-books (`document/ebook.rs`: EPUB with its
  nav or ncx contents, FictionBook with its own code page), Windows shortcuts (`shortcut.rs`,
  MS-SHLLINK; `Enter` follows one to a folder), spreadsheets in table mode a sheet at a time
  (`document/sheet.rs`, `Ctrl+PgDn`/`Ctrl+PgUp`), all three behind features the compact build
  leaves out; the editor's `Shift+F8` reads the file again in another page
  (`Editor::reload_in`); `Home`/`End` the panel's and `Ctrl+Home`/`Ctrl+End` the line's; the
  Windows console's font set through `SetCurrentConsoleFontEx`. Rust 1.100.1.
- **0.52.0** — brought forward (11 December): `F1` rebuilt the way FAR's help is (the
  whole screen, a topic per page, a tree of contents, `Backspace` back, `Ctrl+PgDn` on); the
  site's help became *Features*, a page per topic with a tree and nineteen more pictures;
  the Windows event log as a panel (`evpanel.rs`, through `wevtutil`); `.iso`, `.nrg` and
  CloneCD `.img` read in process (`fcmd-arc/src/iso.rs`); the selection kept across a visit
  to an archive; `F8` in the Markdown layout decodes again. The delta with the other
  commanders was read again: `docs/02-features.md` §12, last part.
- **0.51.1** — brought forward the day after: `cmd` given its line raw (`/S /C "line"`
  through `raw_arg`), since Windows' backslashes before inner quotes broke `start "" …`
  and any quoted name.
- **0.51.0** — brought forward (10 December): ideas from Total Commander's plugin list —
  a QR code of the text (`Ctrl+Alt+Q`, `qrcodegen`), EBCDIC 037/500/1047, `.m3u`/`.pls`
  as a list, `.msi` as a folder with the installed names, an animated GIF's frames behind
  `Ctrl+PgDn` (now `nav.into`); a document alone on the Windows command line opened with
  `start`; jiff 1.1.1 and rand 0.10.5 from Renovate.
- **0.50.1** — brought forward the same day: a search at the end of the file asks before
  going on from the start (viewer, editor, hex editor); questions drawn over the viewer;
  a new sort order keeps the cursor on its file.
- **0.50.0** — the Wednesday release: the editor's own place in a file (`editor.remember`,
  an `edit` field on the seen-files row); the arrows always the panel's with the panels on;
  a command line finished when its process exits, not when its pipes close (a program it
  started, Word for a `.doc`, held them); `serde_json` 1.0.157 for two advisories, and
  Renovate's 83 to 89.
- **0.49.0** — cut on a Friday at the author's word (4 December): session import from the
  registry itself and FAR's command history; the found match in its own colour in every
  viewer mode; F10 confirmation on by default, Backspace no longer climbing, the other
  panel's drive opening in its folder, Ctrl+Enter's space, Alt+F9 on Windows Terminal's
  window and its `Video` label; plain static (non-PIE) Linux builds, set per musl target
  because RUSTFLAGS would replace Windows' +crt-static; RUSTSEC-2026-0620 and two yanked
  crates; Renovate 77–82 put in as commits after a joint check, with the author's leave.
- **0.48.1** (0.48.0 was tagged, but its MIPS builds failed on a 64-bit atomic in the Link,
  so it was never published) — brought forward from the Wednesday (the author, 27 November: too much was
  waiting): FinalCommander Link (SPEC 04 §9: ID or IP, the six-digit code, the PIN with
  SPAKE2, `--link-serve`, the corner and the connections window); dBase tables edited in
  place; office documents as text in the viewer; another git branch in the other panel; the
  Windows registry panel (SPEC 06 §17, built only for Windows and not in the compact build);
  sessions imported from FAR, WinSCP and NetBox (SPEC 04 §6.7); one panel on a narrow screen;
  `Esc` with a digit as a function key; the byte count of remote copies, the `F3` fetch box
  and `Ctrl+R` reconnecting; `F5` on a Windows executable over 64 MiB swept raw. The next
  Wednesday release (2 December) is skipped.
- **0.47.0** — MIPS: `linux-mipsel-static` and `linux-mips-static`, each with a `-compact-`
  twin (`fcmd --no-default-features`: English alone, no WebAssembly, pictures, x86
  disassembler, SQLite or web terminal; HTTP still in), built by the same 1.100.0 with
  `-Zbuild-std` under `RUSTC_BOOTSTRAP`, `opt-level = "z"`, and `-C relocation-model=static`
  (a static PIE turned every panic into a segmentation fault); `portable-atomic` for the
  64-bit counters 32-bit MIPS lacks; `/proc/net` read in the machine's byte order; the
  release notes' table of every build; the Link's spec (SPEC 04 §9) and the DBF rules in the
  backlog.
- **0.46.1** — the same day: `linux-i686-static` (Zig, like armv7) for iSH on iPad and
  iPhone, and `install.sh` at the root, published with each release.
- **0.46.0** — Android: `packaging/android/` (an activity with a web view on
  `fcmd --web-terminal`, `Files.java` to open a file with the phone's apps, no Gradle) built
  by `android.yml` for arm64-v8a and armeabi-v7a and tried on Android's x86_64 emulator; the
  web terminal itself (`webterm.rs`, xterm.js compiled in, `OSC 52` and `OSC 7770` to the
  page); `linux-armv7-static`, cross-compiled with Zig and tried under QEMU; `url` 2.5.9 for
  RUSTSEC-2026-0592. Releases from here on: one a week, on Wednesday morning.
- **0.45.0** — the eight small items decided on 19 November (`F7` make-and-enter, the
  source's name in the copy dialog, the window title, `ignorespace` for the history, folder
  sizes on one file system, AWS profiles, presigned S3 links, the quick view inside a
  container), `Alt+F9`, dates through `jiff`, a `linux-aarch64-static` archive built on an
  ARM runner, and `web/try/`, the page that runs that build in a browser tab on unkernel (a
  Linux kernel in WebAssembly), published by `pages.yml` with the release's archive beside it.
- **0.44.1** — the next day: the C runtime linked into `fcmd.exe` (`.cargo/config.toml`,
  `+crt-static`), which 0.44.0 asked for as `VCRUNTIME140.dll` and a fresh Windows Server
  does not have; and release notes that open with the downloads and a summary
  (`tools/release-notes.sh`).
- **0.44.0** — the author's three for the day: a WebAssembly module printed as its text
  format (`wasmprinter`) and listed in the structure pane; the words of a song and more of
  what an MP3 says (Suno included), with the cover shown on `Enter`; and sound played from the
  viewer through `ffplay` or `mpv`, run as programs.
- **0.43.1** — the same day: Rust 1.100 as the minimum to build from source, and the README,
  the menus spec, the keymap and the FAR inventory brought in line with 0.43.0.
- **0.43.0** — started early on the author's word: what starts at login as a panel, switched
  off the system's own way; a service's start type; what `Enter` opens made visible (computed
  `<arc>`, the `▸` mark, the status line); Outlook `.msg` read with our own OLE reader, and the
  MIME tree of a message; encode and decode on files, in the editor and in the viewer.
- **0.42.2** — the two requests left open by issues 43 and 45: PowerShell kept behind the
  command line, with a way out when its marks do not arrive, and `Ctrl+Clear`/`Ctrl+Alt+Clear`
  read from the Windows console.
- **0.42.1** — fixes from the first issues on 0.42.0: the colouring that hung on an `@`
  (issue 44), a missing shell named as such and a shell's name alone opening one (issue 43).
- **0.42.0** — the same day again, on the author's word: the wastebasket as a panel with
  restore, an external editor and viewer of one's own with FAR's switch for `F4`/`F3`, the
  internal editor's line numbers, block through a command, case, syntax by hand, search as you
  type, reflow and inserts; disk usage as a treemap, binary compare and a unified diff saved as
  a patch; full-screen programs given the terminal (`[term] interactive`, `tty:`); `F11`
  unbound for `Shift+F11` and `Ctrl+Shift+F11`; the paste on Windows and the editor's leave
  question fixed; printing with `Alt+F5` (`[print] command`); eight more interface languages
  — uk, be, pl, cs, sk, hu, lt, pt, fifteen in all, worded after FAR's `farlang.templ.m4`,
  not yet read by native speakers, help in English for them; and the feature table read
  against eighteen other file managers.
- **0.41.0** — released early on the author's word, the same day as 0.40.0, to gather what the
  roadmap had spread over 0.41–0.47: the editor's search, replace and undo, its conversions and
  the diff before overwriting; accented sorting; the `delphi-inspiration` theme; search and
  replace in the hex editor; pictures in real pixels (kitty, iTerm2, sixel) and video frames
  through `ffmpeg`; saved searches as panels, approximate names, metadata conditions, the
  system's index and frequent folders; redaction, local-only, rename and rewrite from words,
  explain a failed command and words to a search; the job journal and saved syncs; extraction
  counted right, Test with every bad entry, `.cab` read in process; plugin columns and
  `FarMenu.ini`; our own tar; xattrs carried on copy (with the macOS null-pointer fix).
- **0.40.0** — two crates of our own instead of dependencies: the Fluent reader
  (`fcmd-i18n/src/ftl.rs`) and the command-line parser (`fcmd/src/cli.rs`), each checked
  case by case against what it replaced (26 crates out of `Cargo.lock`). The AI panel: `Esc`
  stops an answer, `F8` the context, `F7` the conversations, a token estimate. `F11` on a
  picture an image model made says how (ComfyUI and the rest), and *Strip picture metadata*
  takes it out without re-encoding. Git: one hunk staged from the diff (`S`), blame in the
  viewer (`Ctrl+Alt+G`). PowerShell on the command line. The key bar following the modifiers
  on Windows and in the viewer; `Shift+F11` for the structure and `Ctrl+Shift+F11` for the
  plugins. `Alt+F1` asking every drive at once, and anything slower than 1.5 s said on the
  status line. `F11` listing every plugin command, greyed out with the reason where it cannot
  run (`[command.when]`). Extensions aligned by FAR's own rule (`filelist.cpp`), and Delphi
  Dark 2027 measured against the IDE. A Themes section with nine pictures.
- **0.39.5** — two themes, `delphi-dark-2027` and `github-dark`, and `black` rebuilt with
  black behind everything; bold, italic and underline per key in a theme's `[styles]`;
  Delphi's reserved words and directives as Embarcadero lists them, a member after a dot no
  keyword, `$FF`/`#13` numbers; lines down Pascal's blocks in the viewer; a block comment
  keeping its colour when its first line scrolls off.
- **0.39.4** — Delphi only: binary forms (`TPF0`) as text, forms coloured, the *Delphi* part
  of `F11` (producer, packages, units, forms that open as text), `.dproj` & co. coloured, and
  the `<delphi>` group of IDE leftovers.
- **0.39.3** — `Shift+↓`/`Shift+↑` select in the panels (Mauro's #38); a process's peak memory
  never below its current one (the Windows CI of 0.39.2).
- **0.39.2** — Pascal and Delphi coloured: two block comments, keywords in any case,
  `{$…}` directives.
- **0.39.1** — OpenAI's newer models: `max_completion_tokens`, the `developer` role and an
  answer not streamed, each learnt from the service's own refusal (Mauro's report).
- **0.39.0** — git and AI each in a panel from `Alt+F1`/`Alt+F2`: what changed in words,
  staged apart from not staged, `F8` discard, the side-by-side diff with the lines painted
  red and green; the AI services as a panel, a login that asks for the models, and the
  conversation in the panel itself, streamed, rendered as Markdown, questions right and
  answers left, the model and the context window on the frame. Also: `ai+`, `ai!`, the commit
  draft, the git column, undo for file operations, Office properties in `F11`, ending a
  process from the list with the kernel's own counters on Windows, the wastebasket reached
  through every job layer, `Ctrl+A`/`Alt+↓` in dialogs, scrolling menus, and fewer crates.

- **0.38.0** — git all in panels (what changed with stage/unstage/diff/commit, branches and
  switching, the log of the repository or a file, pull and push that never prompt); table
  mode with a row cursor, marked rows copied as TSV, the heading guessed and `Ctrl+H`, `^` as a
  delimiter; the structure pane reading a PE's version, manifest, mitigations, PDB and
  signature, ELF notes, a Mach-O's build and code signature, and EXIF/PNG/ID3/FLAC/Ogg tags;
  `docs/06-ai-study.md` for the author to choose the next AI work from; `Shift+F3`/`Alt+B`
  reaching the viewer again.
- **0.37.0** — the documentation read again against the program, and nothing else: README,
  help, specs, `docs/`, CONTRIBUTING; a key table for people coming from FAR, Total Commander
  and mc; `fcmd --paths` naming the secrets file; the survey of November 2026 in the landscape
  and its gaps in the backlog.
- **0.36.0** — fcmd's own encrypted secrets file for AI keys and server passwords, its
  password forgotten after five idle minutes; a panel of the external programs fcmd runs, with
  an install through the package manager and the product's site when that fails; *Options →
  Plugins configuration* to turn plugins on and off, and a plugin's associations, decompilers
  and mask groups really applied; `F7` landing on the folder it made.
- **0.35.0** — IMAP mailboxes as read-only panels (`imap://`, `imaps://`); SSH servers without
  SFTP served through their shell; the AI services as a list kept like the sessions, with a key
  asked for once per session when no variable holds it; every drive keeping its current folder
  as in DOS; a README that says why to switch.
- **0.34.0** — what an error does chosen before a copy (ask, skip, stop); `Shift+F` in the
  viewer really following a growing file; one file's times onto another in `Ctrl+A`; editor
  replacements kept by name and run again (`Alt+Shift+F7`); masks that look at the path
  (`src/*.rs`, `*|*/node_modules/*`); a view and a sort per folder (`panel.remember_view`);
  a speed limit per server (`max_kbps`).
- **0.33.0** — new things to open as folders: SQLite databases (tables as CSV, `sql:` for a
  read-only query), JSON files, `.mbox` and `.eml` mail; duplicate files; asking an AI
  (`ai:`); a Git menu (`Ctrl+Alt+G`); the system log; `.editorconfig`, word completion,
  a character list and deleting matching lines in the editor; `[drives.panels]` to trim
  `Alt+F1`; overwrite when the size differs; `--no-save`; and four of FAR's bugs with tests
  of their own (#1139, #735, #715, #532).
- **0.32.0** — dialogs, menus and lists drawn as FAR draws them (double frame inset in a grey
  box, a rule above the buttons, the default button in braces); a release check, as a menu
  command and an opt-in daily one; `Ctrl+C` copying and `Enter` with the panels off no longer
  acting on the hidden panel (issue #29); the help and the manual page naming the real files;
  `Ctrl+Alt+R`, `Ctrl+F10` from the viewer, `F3`/`F4` at a search match, user menu separators
  and `Shift+F10`, the tab list, splitting by count, and named filters.
- **0.31.0** — the largest release so far: renaming many files from a pattern, a queue for
  the jobs with lanes per device, disk usage, the branch view (`Ctrl+Alt+B`), split and
  combine in Total Commander's format, a copy that resumes from its `.fcmd-part` and one that
  verifies itself by SHA-256, selecting by size, age, attributes and regular expressions,
  searching the help (`F7` in `F1`) and the commands' output (`Ctrl+Shift+F`), unique /
  reverse / number on an editor block, the hex view and the disassembly in colour; the site
  with pictures in its help pages and a dark theme that follows the system; buttons that no
  longer touch.
- **0.30.0** — `cpio` and `rpm` read in process, so an rpm opens without `7z`; a bare `.gz`,
  `.bz2`, `.xz` or `.zst` written from one file and rewritten on save; two old bugs, a
  `.tar.zst` at the normal level ending the program and a placeholder the hex editor never
  filled; and the site now published with each release, from its tag.
- **0.29.0** — formats nobody here implements. `Enter` on a `.rar`, `.cab`, `.iso`, `.wim`
  and the rest goes in through a program already on the machine (7z, from a table in
  MultiArc's own language, `crates/fcmd-arc/src/ext.rs`), and `[[archiver]]` blocks in
  `fcmd.toml` add a format without a release. Decided in `docs/05-multiarc.md` §9: a program
  driven from a table **only reads**. Also `-P`/`--printwd` and `--shell-init`, which leave
  the shell where the panel was, and `wasmprinter` removed (−7.3% of the binary).
- **0.28.0** — `--view`, `--edit` and `--diff` straight from the command line; a bare `.gz`,
  `.bz2`, `.xz` or `.zst` opens as an archive of one entry (read only); fat LTO.
- **0.27.0** — the zip-shaped packages (`.apk`, `.whl`, `.nupkg`, …) and `ar`/`.deb`.
- **0.26.0** — Midnight Commander's own: the filtered view, external panelize, `F5` merge
  in the diff, learn keys, a names code page per panel, and one shell kept behind the
  command line.

Where it stands against the others: `docs/00-landscape.md` is the survey, `docs/02-features.md`
the row-by-row table, `docs/04-far-inventory.md` FAR feature by feature. Every one of FAR's
ten view modes, nine sort keys and its column grammar is there; Midnight Commander's
`extfs` is answered by `[[archiver]]`, and its `cd` on exit by `--shell-init`.

## What the author's reviews have asked for, and where it went

Every one of these came out of a side-by-side comparison with FAR on Windows, and the plugins
the author actually uses are the reference for each: `FarGroup/FarManager` for the core,
`michaellukashov/Far-NetBox` for the connections, `FarPlugins/AdvCmpEx` for the comparison,
`FarPlugins/UnInstall` for the installed programs. Read the plugin's own sources and language
files rather than guessing what its dialog says.

- ~~The change-drive dialog, the `wide` view's layout, the `F4` keybar label~~ — 0.8.0.
- ~~The dialog FAR actually draws for the drives, and the panels that are not drives~~ —
  0.9.0, from FAR's own `diskmenu.cpp`: over its own panel, `Ctrl+1..9`, `Ctrl+R`, FAR's
  separators, and `F9` for the switches.
- ~~The NetBox session dialog's pages, the process card, the sockets, the installed
  programs, the prompt's git branch~~ — 0.9.0.
- ~~The comparison, with the options `AdvCmpEx` has, and into the subdirectories~~ — 0.10.0.
- ~~The menu letters~~ — answered: FAR's own. Every row FAR has wears the letter FAR marks,
  in the five languages both programs speak (ru, en, de, es, it), read out of FAR's
  `far/farlang.templ.m4`; French, Chinese and the rows FAR has not got keep our rule (first
  free word initial, then any free letter), and a row of ours gives way where it would collide
  with a FAR row. SPEC 10 §2 has the whole of it, and a test keeps the letters unique.
- ~~The folders, and what *Select folders* should do with them~~ — answered: FAR's own rule,
  and FAR's own default. The keys that name a mask leave directories alone unless
  `panel.select_folders` is on, because one types `*.rs` to select the sources and not the
  directories whose names happen to end that way; *select all* and *invert all* take them
  either way, because they name no mask. A mask in a **filter** or a **highlight group**
  still applies to directories, and that stays: both already have a *kind* condition (files
  only, directories only) to say it with, which the selection keys have not. SPEC 02 §4b has
  the whole of it.

## What is worth doing next: the roadmap after 0.40

Set out on 11 November 2026, after 0.40.0, from `docs/BACKLOG.md`, `docs/06-ai-study.md` and
what the users have asked for. Issues come first whenever one is open, and a red CI before
anything.

**How it is worked, decided by the author on 11 November 2026, until 1.0:**

- **Continuously, and released by what is ready, not by theme.** The list below is an order
  of priority. A feature reaches `main` only finished (tests, help in both languages, spec,
  `CHANGELOG.md`).
- **One release a week, on Wednesday morning** (the author, 21 November 2026). That morning
  the open issues, Renovate's and Dependabot's pull requests and CI on `main` are gone
  through first; then the release is cut, without asking, if at least one feature or fix is
  in and CI is green — a minor number for a feature, a patch for fixes alone — and the author
  is told afterwards. Renovate's merges alone still never make one; a week with nothing of
  its own in it has no release. What is integrated with green CI by then goes in; what
  arrives later waits for the next Wednesday.
- **1.0 is the goal, and then a stop.** Once 1.0 is out, no new feature is started: only pull
  requests and issues, to make it stable, before any release after it.
- **Sub-agents in parallel, only until 1.0.** At most two at a time — a compiled working copy
  is about 9 GB and the machine has four cores — each in a worktree of its own on work that
  lives in its own crates. The coordinating session alone integrates, runs the full gate,
  writes `CHANGELOG.md`, pushes and releases; a sub-agent commits on its own branch, as the
  author, and reports. After 1.0 the work goes back to a single agent, in sequence.

- **0.41 — the editor, properly.** Search and replace with whole words, capture references in
  the replacement and a list of every match (6.4); a burst of typing undone as one step, with
  a depth that can be set (6.3); explicit commands to convert the end of line, the BOM and the
  code page (6.6); a diff of what changed on disk before choosing to overwrite or reload
  (6.12). The editor is where the Delphi users spend their day, and these are the four things
  FAR's has and ours has not. Beside them, **accented names sorted where a reader expects
  them** (decided: yes): `Éxtra` beside `extra`, not after `zorro`, with case sensitivity a
  setting; the Latin accents folded without a dependency first, a full collator only if that
  proves not enough.
- **0.42 — real pixels.** The kitty, iTerm2 and sixel protocols for pictures where the
  terminal has them, half blocks kept as the fallback (5.22); then what waits on it: a
  thumbnail view, and stepping through pictures full screen marking the keepers. HEIC's EXIF
  beside it. **Video only through `ffmpeg`** when it is installed, by the rule for external
  programs (decided): frames first, then playback without sound.
- **0.43 — finding things.** A search saved under a name and opened as a panel; search on
  metadata (EXIF, ID3, document properties — the readers `F11` already has); an index as a
  source for `Alt+F7` when the machine has one (Everything, `mdfind`, `plocate`), run as a
  program; fuzzy names; and a folder list ordered by use (frecency, 2.3).
- **0.44 — AI, third round**, in the order the study set: redaction before sending (A4) and a
  local-only switch (A5) first, because what comes after sends more; then words to a rename
  (C3) and a rewrite of a marked block shown as a diff (C5); explain what failed on the
  command line (B2); words to a search (C2). `D` stays out.
- **0.45 — jobs that survive.** The on-disk journal that lets a copy resume after a crash
  (3.7, 11.6); a synchronisation saved as a named job, with a written report; disk usage of a
  whole tree with a treemap (SPEC 06 §12); the unified diff and the first differing offset of
  two binaries.
- **0.46 — extending it.** Columns a plugin computes (content plugins); `FarMenu.ini` read as
  it stands for the user menu. Macros stay recordings: no conditions and no Lua (decided).
- **0.47 — archives, the rest.** `cab` read in process; a selection extracted from a format
  read through a program, with the job engine's progress; `Test` on `Alt+F6`; a table for
  RARLAB's `rar`, verified on a machine that has it.
- **Then 1.0**, when the above is in and a month of releases has passed with no fix for
  something that worked before: a 1.0 is a promise that keys, settings and the plugin format
  stop moving without notice. Before it, a release that does nothing but read the program
  against its specs once more, the way 0.37.0 did.

Settled on 11 November 2026: video only through `ffmpeg`, accented sorting yes, no Lua and no
macro conditions, no cipher for hex blocks; tags and ratings parked in the backlog, with the
study of where they would live. Nothing is open.

Dependencies keep their rule: Renovate's pull requests are merged when green and the gate
passes on top, and never cut a release alone. `object` 0.41 and `reqwest` 0.13 are ports, not
bumps, and go in the release that has room for them.

One rule that came out of that review and holds everywhere: **`Alt+<letter>` belongs to the
quick search**, so nothing else may take it (`Ctrl+Shift+N/I/T` moved for this reason), and
the first `Enter` of a quick search both accepts it and acts on the row.
