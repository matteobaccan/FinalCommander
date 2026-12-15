# SPEC 11 — How the program reaches a machine

Every other spec says what the program does once it is running. This one says how it gets
there. It exists because the first thing anybody asks about a file manager they have not heard
of is not what it does — it is `apt install` *what?*, and the answer today is "download an
archive from a web page", which is the answer that loses the argument.

**Status: a proposal.** §2 is what exists. Everything from §3 on is written to be decided
against, not built from. Each channel is costed in three columns that matter more than the
feature list: what it costs once, what it costs *at every release forever*, and what breaks if
nobody keeps it up.

## 1. The promise that constrains all of it

SPEC 00 §3 lists, among the non-goals, a promise that is the whole pitch:

> **No installer and no asset tree.** Nothing is read from `/usr/share`, no theme or language
> files are deployed next to the binary, and a missing config file is a normal state, not a
> degraded one. A release is one executable (plus, if you want them, plugins in one folder).

A reader could think packaging contradicts that. It does not, and the distinction is worth
stating once because every section below depends on it:

- **What the file is** — one executable, self-contained, which runs from a USB stick, from
  `/tmp`, from a home directory on a machine where one has no privileges at all. This does not
  change. Ever.
- **How the file arrives** — a browser, `curl`, `scp`, or a package manager. This is free to
  change, and today it is poorer than it needs to be.

So the rule for every channel: **a package may deliver the binary, the man page and the
licence, and nothing else.** A package that creates `/usr/share/fcmd/themes` has broken the
promise even if the program still runs; the program must behave identically whether it was
installed by a package manager or copied by hand, and it must keep running after the package
is removed, if the file was copied elsewhere.

That rule also decides a question that comes up with every distribution: **no post-install
script.** Nothing to run, nothing to configure, nothing to register.

## 2. What exists today

Roadmap item 18, shipped. A tag builds eleven archives and publishes them, with `install.sh`:

| Archive | What is in it |
| --- | --- |
| `FinalCommander-linux-x86_64-<v>.tar.gz` | glibc build |
| `FinalCommander-linux-x86_64-static-<v>.tar.gz` | musl, static — runs on any distribution |
| `FinalCommander-linux-aarch64-static-<v>.tar.gz` | musl, static, for ARM 64-bit, built on an ARM runner |
| `FinalCommander-linux-i686-static-<v>.tar.gz` | musl, static, for 32-bit x86 — and iSH on iOS — cross-compiled with Zig |
| `FinalCommander-linux-mipsel-static-<v>.tar.gz` | musl, static, for 32-bit little-endian MIPS with soft floating point (routers); a tier 3 target, so the standard library is compiled from `rust-src` by the same Rust (`-Zbuild-std` under `RUSTC_BOOTSTRAP`), with `opt-level = "z"`; tried under QEMU |
| `FinalCommander-linux-mipsel-compact-static-<v>.tar.gz` | the same, compact: `--no-default-features` — English alone, and none of WebAssembly, pictures, the x86 disassembler, SQLite, dBase tables, e-books, shortcuts, spreadsheets or the web terminal, each of which says so where it would have been |
| `FinalCommander-linux-mips-static-<v>.tar.gz`, `…-linux-mips-compact-static-…` | the two above for big-endian MIPS (older Atheros and Qualcomm routers) |
| `FinalCommander-linux-armv7-static-<v>.tar.gz` | musl, static, for 32-bit ARM (ARMv7, hard float), cross-compiled with Zig and tried under QEMU |
| `FinalCommander-macos-universal-<v>.tar.gz` | one binary for Intel and Apple Silicon |
| `FinalCommander-windows-x86_64-<v>.zip` | msvc build |
| `install.sh` | the installer: picks the archive for the machine, checks it, installs `fcmd` |
| `SHA256SUMS` | a checksum per archive |

The executable sits at the root of the archive, so unpacking leaves `fcmd` where one is rather
than one directory down. There is no installer and nothing asks for privileges.

**Android.** `FinalCommander-android-aarch64-<v>.apk` is the app and
`FinalCommander-android-aarch64-<v>.tar.gz` the executable for Termux, and the same two as
`-android-armv7-` for the phones with a 32-bit ARM processor, all built by
`packaging/android/build.sh` with the NDK against Android's own C library (a static musl
build would find no `/etc/resolv.conf` there, and resolve no name). A phone has no terminal,
so the app brings one through §2a; how it is put together is in `packaging/android/README.md`.
It is signed with a key made for each build, so a new version installs only after the old one
is removed; a key kept as a repository secret is the step that would end that.

### 2a. `--web-terminal`: the program in a page

`fcmd --web-terminal ADDR` (`crates/fcmd/src/webterm.rs`) listens on a loopback address — a
port alone means `127.0.0.1` — prints `http://ADDR/?t=TOKEN`, and serves until killed:

- `/` with the token is the page (`crates/fcmd/assets/webterm/index.html`): xterm.js 6.0.0
  and its fit addon (MIT, compiled into the binary, nothing fetched elsewhere), and a row of
  keys a phone's keyboard lacks — `Esc`, `Tab`, `F1`–`F12`, the arrows and the paging keys,
  and `Ctrl`, `Alt`, `Shift` held until the next key, sent as xterm sends them;
- `/ws` with the token is a WebSocket (RFC 6455, written here) joined to a pseudo-terminal
  on which this same executable runs with the other options it was given: binary frames carry
  bytes both ways, a text frame `r COLS ROWS` resizes, and the program's end closes the
  socket with the reason the page shows;
- the token is 128 random bits per run, compared in constant time; an address that is not
  loopback is refused at start, a request whose `Host` is not a loopback name is refused, so
  neither another machine nor a page elsewhere that resolves a name of its own here can
  reach it. A closed page kills the program it was showing;
- two requests travel from the program to the page as terminal sequences: `OSC 52 ; c ;
  BASE64`, what fcmd copies, put on the clipboard (the phone's through the Android app,
  else the browser's), and `OSC 7770 ; open ; PATH`, sent instead of running the desktop's
  opener when the environment has `FCMD_OPEN_VIA_TERMINAL=1` — as the Android app starts
  fcmd — for the app to open the file with the phone's app for its type. A path with a
  control character in it is not sent.

The ARM 64-bit archive also runs in a browser tab: `web/try/index.html` starts a Linux kernel
compiled to WebAssembly ([unkernel](https://github.com/pithings/unkernel), loaded from a CDN
at a pinned version, never linked or shipped with the program) and runs that `fcmd` in it,
unchanged, on a folder held in the tab's memory. `pages.yml` publishes the page at `/try/`
with the archive of the release the site describes beside it.

What is *not* there: any way to say "install it" in one line, any way for a machine to learn
that a new version exists, and any signature beyond the checksum file (§6).

## 3. The channels

### 3.1 `cargo install fcmd` — and the nineteen crates behind it

**What it gives.** One line for anybody who has Rust, and a presence on crates.io, which is
where a Rust programmer looks first. The name is free: `fcmd` and `finalcommander` were both
unclaimed when this was written (checked 2026-10-31).

**What it costs, and this is the part that is not obvious.** `crates/fcmd` depends on eighteen
sibling crates, and only `fcmd-site` is marked `publish = false`. Publishing the binary means
**publishing nineteen crates**, because cargo refuses to publish a crate whose dependency is a
bare path. The root `Cargo.toml` today says:

```toml
fcmd-arc = { path = "crates/fcmd-arc" }
```

with a comment above it stating the convention: a crate is named by `{ workspace = true }` and
never "by spelling out a path and a version of its own". Publishing requires exactly that —
`{ path = "…", version = "0.27.0" }` on all eighteen — so the first cost of this channel is
**reversing a documented convention**, and the second is that every release publishes nineteen
crates in dependency order, each one irrevocable: a version on crates.io can be yanked but
never deleted or replaced.

It also takes nineteen names on a shared namespace forever, for libraries nobody outside this
repository has a reason to depend on.

**The alternative worth weighing.** Mark all eighteen `publish = false` and publish nothing —
`cargo install --git` already works and needs no namespace at all:

```
cargo install --git https://github.com/matteobaccan/FinalCommander fcmd
```

It is longer to type and invisible on crates.io. That is the whole trade.

**What it does not give, either way.** `cargo install` compiles from source: it wants a
toolchain and several minutes, which is the opposite of "copy one file onto a machine". It
also installs the binary and nothing else — no man page. It is a channel for programmers, not
the answer to `apt install what?`.

### 3.2 `.deb` and `.rpm` as release assets

**What it gives.** `dpkg -i` / `rpm -i` on a machine that has no tap, no AUR, no Nix — which
is most servers. It is the cheapest honest answer to the question that opens this spec.

**How.** `cargo-deb` (MIT, 2.4M downloads) and `cargo-generate-rpm` (MIT, 409k) read what is
already in `Cargo.toml` and need a handful of metadata lines. Two steps in `release.yml` on
the Linux job, two more artifacts beside the archives.

**What it costs per release.** Nothing: the tag already builds the Linux binary, and these
package the file that was just built.

**A note on the rules.** Neither tool is a dependency of the program — they run in CI and
nothing of theirs ends up in the executable. So no `THIRD-PARTY.md` entry and nothing for
`cargo deny` to judge. This is true of every tool in this spec and is the reason packaging is
cheaper here than it looks.

**What goes in.** `/usr/bin/fcmd` and `/usr/share/man/man1/fcmd.1.gz`. Nothing else, per §1.
The package must depend on nothing — the musl build has no dependencies at all and is the
honest thing to package, even on Debian.

**What it does not give.** Discovery. Nobody finds a `.deb` on a releases page; they find it
because they already came here.

### 3.3 Homebrew

**What it gives.** `brew install fcmd` on macOS and on Linux, and this is how a macOS user
actually installs anything.

**Two routes.** A **tap** of one's own (`matteobaccan/tap`) is a second repository with one
Ruby file, under our control, available the day it exists — the cost is the user typing
`brew tap matteobaccan/tap` once. **Homebrew core** needs no tap but has rules to pass
(notability, a stable release history) and a review, and its formula is then maintained by
people who are not us.

**What it costs per release.** The formula names a version and a checksum, so it must be
updated at every release. This is a job for the release workflow, not a human: the tag pushes
a commit to the tap. Doing it by hand is how a tap ends up two versions behind.

### 3.4 Scoop, and WinGet

**Scoop** is a JSON manifest in a bucket, the Windows analogue of a tap, and the same shape of
work: our own bucket is ours and immediate; the official `extras` bucket wants a pull request.

**WinGet** reaches further — it is in Windows itself — and costs a pull request to
`microsoft/winget-pkgs` per release, with a manifest and a review. It is the only channel here
that expects something from Microsoft at every version.

Both want the `.zip` that already exists and its checksum, so there is nothing new to build.

### 3.5 AUR

**What it gives.** `yay -S fcmd` for Arch users, who are disproportionately the people who use
an orthodox file manager.

**What it costs.** A `PKGBUILD` in a git repository AUR hosts, pushed over SSH. Two packages
are conventional: `fcmd-bin` (unpacks the release archive, seconds to install) and `fcmd`
(builds from source). `fcmd-bin` alone is enough and is a dozen lines.

**What it costs per release.** A version and a checksum in the `PKGBUILD`, and a push —
automatable from the tag like the Homebrew tap.

### 3.6 Nix

A derivation in nixpkgs, or a flake in this repository. The flake is cheap and serves the
people who would ask for it; nixpkgs is a pull request and a maintainer commitment.
Low priority, named here so the question has an answer.

### 3.7 What we are deliberately not doing

- **Flatpak and Snap.** They are for graphical applications. Both sandbox the filesystem,
  which for a *file manager* is not a wrinkle but a contradiction, and both would deliver a
  program that cannot see the files it exists to manage without holes punched through the
  sandbox.
- **Debian, Fedora and Ubuntu proper.** Not a technical job: it needs a Debian Developer to
  sponsor the package and months of process, and afterwards the version in the distribution
  lags ours by a release cycle. Worth doing when somebody asks for it, and not before.
- **An MSI or a Windows installer.** An installer for a program that is one file is theatre.
  Scoop and WinGet cover the people who want a command to type.
- **A curl-to-shell installer.** `curl … | sh` teaches a habit worth not teaching, and the
  thing it would save is one `tar xzf`.

## 4. What a package carries

| File | Where | Note |
| --- | --- | --- |
| `fcmd` | `/usr/bin` | the musl build on Linux: no dependencies to declare |
| `fcmd.1` | `/usr/share/man/man1` | generated by the hidden `--man` flag; `docs/fcmd.1` is in the repository and regenerated at every release |
| `LICENSE` | `/usr/share/doc/fcmd` | MIT |

Nothing else. No configuration file is installed: SPEC 07 §1 has the themes, keymaps, language
catalogues and help compiled in, so the program is fully usable with nothing else on disk, and
a missing config file is a normal state.

**The shell wrapper is not a file.** Leaving the shell where the panel was needs a function in
the shell (`--printwd` writes the directory, the function reads it and goes there). Midnight
Commander installs `/etc/profile.d/mc.sh` and `mc-wrapper.sh` for this; a package here installs
neither, because §1 says it may deliver the binary, the man page and the licence and nothing
else. `fcmd --shell-init bash|zsh|fish|powershell` prints the function instead and the reader
adds one line to their own startup file — which also means the function can never be out of step
with the binary that printed it.

**Shell completions are missing and belong here.** There are none today. They would be written
from the option table in `crates/fcmd/src/cli.rs`, the one the help and the manual page come
from — for bash, zsh, fish and PowerShell, a hidden `--completions <shell>` flag; a package is the natural place to install
them, and it is the one thing in this list the program cannot currently produce. Deciding
against completions is fine; shipping packages that are expected to carry them and do not is
the thing to avoid.

## 5. Version checking

**The program does not phone home unless it is asked to.** A release is a GitHub release, so
the question "is there a newer one?" has one place to be answered, and two ways to ask it:

* **`Options → Check for updates`** (`app.update.check`) asks now and says what it found: a
  newer release, offered with its page; the same one; or why there is no answer.
* **`general.update_check`**, off by default, asks at most once a day, in the background, at
  start. It is silent when there is nothing new or no network, offers each release once (the
  tag it offered is kept in `fcmd-state.toml` as `update_offered`, the day it asked as
  `update_checked`), and over a viewer or an editor it says so on the status line instead of
  opening a dialog.

The request is a `GET` of `…/releases/latest` without following the redirect: GitHub answers
with the address of the latest release's page, `…/releases/tag/vX.Y.Z`, and the tag is read
from it. No API, no token, no JSON, and nothing is sent but the request and the user agent
(`fcmd/<version>`). The tag is compared with the binary's own version as three numbers.

What the offer does is open the page in the desktop's browser (`xdg-open`, `open`, `start`), and
the dialog shows the address as well, for a terminal with no desktop behind it. Nothing is
downloaded and nothing replaces the binary: an executable that rewrites itself is a different
trust question (§6), and a package manager, where there is one, is still the better updater.

## 6. Trust

Today a reader gets `SHA256SUMS`, which proves the file was not corrupted in transit and
proves nothing about who built it.

Two steps worth considering, in order:

1. **Signing the checksums.** `minisign` or `cosign` with a key in the repository's secrets.
   Cheap, and it turns "this file is intact" into "this file came from the release workflow".
2. **Reproducible builds.** Rust is close to reproducible but not free of it; this is a real
   piece of work, worth it only if somebody is actually verifying.

macOS notarisation and Windows Authenticode both cost money per year and both want an identity
a person owns. Without them macOS warns on first run and SmartScreen may warn on Windows. This
is a real friction and the only one on the list that cannot be solved with code.

## 7. Proposed order, and what has to be decided

| | Channel | Why there | Decision needed |
| --- | --- | --- | --- |
| 1 | `.deb` + `.rpm` as assets | cheapest, serves servers, no per-release cost, no account anywhere | none — it can be built |
| 2 | Homebrew tap | the way macOS installs things; a tap is ours and immediate | tap now or wait for core? |
| 3 | AUR `fcmd-bin` | the audience most likely to want this program | who holds the AUR account |
| 4 | Scoop bucket | symmetry on Windows | our bucket or a PR to `extras` |
| 5 | crates.io | visible to Rust programmers | **nineteen crates and a reversed convention** (§3.1), or `--git` and nothing published |
| 6 | Signing | turns the checksums into provenance | whether anybody is verifying |
| 7 | WinGet, Nix, distributions | each reaches further and costs more per release | on request |

Three questions are the author's and not mine to answer: **which accounts exist** (crates.io,
AUR, a tap repository), **whether crates.io is worth nineteen permanent names**, and **how much
per-release automation is acceptable** — every channel from 2 on is a file somewhere that says
a version, and a channel nobody updates is worse than a channel that does not exist, because a
stale formula installs an old program and says nothing is wrong.
