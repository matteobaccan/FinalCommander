# MultiArc: how FAR drives external archivers

FAR writes no archive itself. It shells out, and it has done so since the nineties through a
plugin called **MultiArc**, whose whole design is a *table of command lines*. This file is that
table and that design, read from FAR's own repository (`FarGroup/FarManager`, BSD-3-Clause,
HEAD `b63106e`, fetched 2026-10-31), so that the decision about what to copy is made from what
is there rather than from memory of it.

Why it matters here: `docs/02-features.md` row 4.1 lists seven formats we do not read (rar, cab,
iso, rpm, cpio, lha, arj) and row 4.2 one option we do not offer (split volumes). Each of those
is thousands of lines of Rust if we write the format, and four lines of configuration if we ask
a program that already has it. MultiArc is thirty years of experience in doing the second thing.

Sources, in order of authority:

| Source | What it gives |
| --- | --- |
| `plugins/multiarc/custom.ini` (554 lines, 243 of them the format's own documentation) | the placeholder language, the listing grammar, and 15 worked format definitions |
| `plugins/multiarc/global.cpp:10` | `CmdNames[]` — the canonical list of operations |
| `plugins/multiarc/Archivers/*.reg` | 12 shipped archiver tables, one file each |
| `plugins/multiarc/Docs/eng/Arc.Support.txt` | the user-facing description of the split |
| `plugins/multiarc/*.vcxproj` | the 10 compiled format modules |

## 1. Two layers, and only one of them is external

`Arc.Support.txt` §2 states the split plainly:

> Viewing archive contents is done by the plugin itself, through the respective plugin
> extension module (`<ArchiveType>.fmt`) or by calling (automatically and invisibly for the
> user) external utility programs.
>
> To create or modify archives, external archiver programs are used.

So:

- **Listing** has two implementations. Ten compiled modules — `ace arc arj cab custom ha lzh rar
  targz zip` — of which nine know a format and read its headers in process. The tenth, `custom`,
  knows no format at all and gets everything from `custom.ini`: it runs an external program and
  parses what it prints.
- **Every operation** — extract, add, delete, test and nine more — is a command line. There is no
  in-process writing anywhere in MultiArc.

That asymmetry is the right one and it is worth keeping: reading a listing is what a panel does
constantly and must be quick, so the formats worth having are read in process; writing happens
when a person asks for it and can afford a process.

## 2. The sixteen keys

From `global.cpp:10`, in order:

```
Extract  ExtractWithoutPath  Test  Delete
Comment  CommentFiles  SFX  Lock  Protect  Recover
Add  Move  AddRecurse  MoveRecurse  AllFilesMask  DefExt
```

Fourteen are commands; `AllFilesMask` and `DefExt` are settings stored in the same table. An
archiver that cannot do one of them **leaves that string empty**, which is how MultiArc knows
not to offer the operation — the table doubles as the capability list, with no separate
declaration to keep in step with it.

Note what is on that list beyond the obvious four: a comment on the archive and a comment per
file, making a self-extracting archive, locking an archive against change, adding recovery
records and recovering from them. Those are RAR features, and the table is how FAR offers them
without knowing anything about RAR.

## 3. The placeholder language

This is the part worth taking. A command string is not a shell line with the names pasted in;
it is a template with typed holes.

| Hole | What it becomes |
| --- | --- |
| `%%A` | the archive's name (`%%a`: its short name) |
| `%%W` | a temporary folder, with the trailing slash |
| `%%P` | the password |
| `%%R` | the current folder *inside* the archive |
| `%%L` | **the name of a list file** — a file holding the names to work on (`%%l`: short names) |
| `%%F` | the names on the command line, re-running the archiver until they are all used up |
| `%%f` | one name per run, for a program that cannot take more |
| `%%E<n>` | the highest exit code still counted as success; without it, only 0 is |
| `%%S` | where the extra switches typed in the dialog go; at the end if absent |

`%%F` carries its own length limit: `%%F512` means "fill the line up to 512 characters, then run
again with what is left", and the default is 127 — a DOS command line. This is the answer to
"what if the selection is four thousand files", and it is the answer we would otherwise have had
to invent.

`%%L` is the better answer to the same question, and the one to prefer: the names go in a file,
so there is no length limit and no name that the shell or the archiver could mistake for a
switch.

Nine modifiers follow a hole, with no space, and several may be combined (`%%LMN`, `%%F*QSN128`):

| | |
| --- | --- |
| `Q` | quote the names that contain spaces |
| `q` | quote all of them |
| `S` | `/` instead of `\` in paths |
| `M` | pass a folder as `folder\*.*` |
| `N` | pass a folder as `folder` (assumed when neither `M` nor `N` is given; both may be given, and then both forms are passed) |
| `*` | use `*` as the all-files mask, overriding `AllFilesMask` for this one command |
| `W` | the name only, without its path |
| `P` | the path only, without the name |
| `A` | encode in ANSI rather than OEM |

`P` and `A` may also be used on `%%A` and `%%a`.

## 4. `{ }`, the trick that keeps it to one line

A part of the string wrapped in braces is included **only if it contains at least one
placeholder that came out non-empty**. So

```
"Add"="rar a -y {-p%%P} {-ap%%R} {-w%%W} {%%S} %%A @%%LN"
```

is one line that covers a plain add, an add with a password, an add into a subfolder of the
archive, and any combination: `-p` disappears when there is no password rather than being passed
empty. Without this there would have to be a variant per combination, or a conditional language.
It is the single cleverest thing in the file.

## 5. Reading what the program printed

For the `custom` module, `custom.ini` describes both halves of recognition and parsing.

**Which format is it.** `Extension` (no dot), plus `ID` — the magic bytes as two-digit hex
separated by spaces — with `IDPos` for where to look (empty means "near the start") and
`IDOnly=1` to ignore the extension entirely and trust the bytes.

**Getting the listing.** `List` is the command, appended with the archive name unless the string
already names it with `%%A`. `Errorlevel` sets the highest accepted exit code; `IgnoreErrors`
ignores it altogether, "use with caution".

**Finding the rows.** `Start` and `End` are the text after which parsing begins and at which it
stops; a leading `^` anchors to the start of the line, otherwise the text is looked for anywhere
in it. `IgnoreString0..N` drops rows outright.

**Reading a row.** `Format0..FormatN` are tried in order, and there are *two* grammars:

- **Positional**, a mask where each letter claims a column: `n` name, `z` unpacked size, `p`
  packed size, `c` description, `d`/`t`/`y` day, month, year, `TTT` a three-letter month name,
  `h`/`m`/`s` time, `H` the am/pm letter, `a` attributes, `r` CRC in hex, `*` skip to the next
  space, `.` trim the name and give it a dot, `(…)` digits that may be missing, and three more
  sets of letters for access time (`b v e x l k`) and creation time (`j g f o i u`).
- **Regular expressions**, which FAR added later: a pattern in slashes, PCRE, with flags `i x m
  s` after the closing slash, and **named captures** carrying the fields — `name`, `size`,
  `packedSize`, `attr`, `description`, `CRC`, and `mYear`/`mMonth`/`mDay`/`mHour`/`mMin`/`mSec`
  with the same for access (`a…`) and creation (`c…`) time, plus `mAMPM` and `mMonthA`. The
  file's own examples parse `dir` output and a third-party tool's pipe-separated table.

The regex mode supersedes the positional one and is the one to copy. The positional mode was
right when archivers printed fixed-width tables under DOS; it fails silently now, because a name
that overflows its column simply takes the next field's characters and nothing says so.

## 6. What the tables ship with

**Twelve archivers** in `Archivers/`, one `.reg` each: `Arj`, `FarUC2`, `InfoZIP`, `LGHA`,
`LhArk`, `Lha32`, `Lha32a`, `Lha32b`, `PkZip25`, `PkZip25Dos`, `Rar20`, `WinZipCL`. RAR's, whole:

```
"Extract"           ="rar x {-p%%P} {-ap%%R} -y -c- {%%S} %%A @%%LNM"
"ExtractWithoutPath"="rar e -av- {-p%%P} -y -c- {%%S} %%A @%%LNM"
"Test"              ="rar t -y {-p%%P} -c- {%%S} %%A @%%LNM"
"Delete"            ="rar d -y {-w%%W} {%%S} %%A @%%LNM"
"Comment"           ="rar c -y {-w%%W} {%%S} %%A"
"CommentFiles"      ="rar cf -y {-w%%W} {%%S} %%A {@%%LNM}"
"SFX"               ="rar s -y {%%S} %%A"
"Lock"              ="rar k -y {%%S} %%A"
"Protect"           ="rar rr -y {%%S} %%A"
"Recover"           ="rar r -y {%%S} %%A"
"Add"               ="rar a -y {-p%%P} {-ap%%R} {-w%%W} {%%S} %%A @%%LN"
"Move"              ="rar m -y {-p%%P} {-ap%%R} {-w%%W} {%%S} %%A @%%LN"
"AddRecurse"        ="rar a -r0 -y {-p%%P} {-ap%%R} {-w%%W} {%%S} %%A @%%LN"
"MoveRecurse"       ="rar m -r0 -y {-p%%P} {-ap%%R} {-w%%W} {%%S} %%A @%%LN"
"AllFilesMask"      ="*.*"
```

**Fifteen formats** in `custom.ini`: `JAR`, `IMP`, `AIN`, `UC2`, `InstallShield`, `Limit`, `RK`,
`7z`, `rpm`, `cpio`, `deb`, and `InnoSetup2` through `InnoSetup5`.

Three of those are the point. **`rpm`, `cpio` and `deb` all go through the user's `7z`**, and each
is four working lines:

```
[rpm]
ID=ED AB EE DB
IDOnly=1
Extension=rpm
List=7z l -- %%AQ
Extract=7z x {-p%%P} -r0 -y -scsDOS -i@%%LQMN -- %%A
Test=7z t {-p%%P} -r0 -scsDOS -i@%%LQMN -- %%A
```

`cpio` and `deb` are the same with a different extension and no magic. `rpm`, `cpio` and `lha`
are three of the seven formats row 4.1 says we are missing, and this is what they cost FAR.
(`deb` we read in process since the `ar` reader landed, so there we are ahead.)

`custom.ini` also says, in its first line, that a `custom_user.ini` beside it **extends and
overrides** it. The shipped table is a default, not a fixed list.

## 7. What to take, and what MultiArc does not solve

Take: the two layers, the sixteen keys with the empty-string-means-cannot convention, the
placeholder language including `%%L`, `%%E<n>` and `%%S`, the `{ }` rule, the magic-plus-extension
recognition, and the regex grammar with named fields. Take the shape of a user table that
extends the shipped one.

Leave: the positional column masks (§5), and the `%%F`/`%%f` re-running — a list file covers it,
and anything that cannot read a list file we can feed through a temporary one anyway.

And four things MultiArc has no answer for, because it is a Windows plugin from the nineties and
we are not:

- **Progress.** Our engine counts bytes and draws a bar. A child process gives percentages on
  its standard output, locale-dependent and different per tool. The honest answer is an
  indeterminate bar with the tool's own output in the job's log, not a parser per archiver.
- **Cancellation.** `Esc` cancels one of our jobs between files. Against a child process it has
  to mean killing it, and killing a packer halfway leaves whatever it had written.
- **Atomicity.** SPEC 04 §4 has it that a change to an archive is written beside the original and
  renamed over it, so an interruption leaves the original whole. `rar a` and `7z a` modify in
  place. Keeping our rule means copying the archive to a temporary, letting the tool work on the
  copy, and renaming — one full copy of the archive per change.
- **No shell.** Everything we spawn today goes through a shell line (`App::run_filter`), which is
  right for a command a person typed and wrong here: a packer gets an argv array, with the names
  in a list file and never on the line. This is the first time we would run an external program
  to *write* the user's files, and it is the one place where a quoting bug stops being cosmetic.

A fifth, which is ours rather than MultiArc's: `Format::writable`, which came with the `ar`
reader, answers "can
this program write it". With an external packer the question splits in two — can *we* write it,
and is there a tool here that can — so the pack dialog's list becomes a property of the machine,
and a format offered but unavailable has to say which program is missing rather than failing.

## 8. What is built

`crates/fcmd-arc/src/ext.rs`, the half of this that could be built before anything was decided:

| | |
| --- | --- |
| `Op` | the fifteen keys — MultiArc's fourteen commands and its `List` — with MultiArc's own spelling, so a table can be copied across with the keys left alone. `Tool::can` reads an absent key as "this tool cannot", which is §2's convention |
| `fill` | the template language of §3 and §4: `%A %L %P %R %W %S %E<n>`, the `{ }` rule, `%%` for a literal `%`. The line is split into **argv** on spaces *while it is filled in*, so a value with a space in it stays one argument and nothing quotes anything — §7's "no shell", enforced by construction rather than by care |
| the modifiers | `S`, `W` and `P` do what MultiArc says. `Q q M N * A` are read and discarded, with the reason for each written down next to them: five of the six are about building a command *line*, which there is not one of, and the sixth is about a code page we do not use. A table out of a `custom.ini` works unedited |
| `Listing` / `Reader` | §5's recognition and the regex grammar with named captures. The patterns are compiled once, and a pattern with no `(?<name>…)` in it is refused before any program is run |
| `Tool::claims` | `Extension`, `ID` with `IDPos`, and `IDOnly` |
| `builtin_tools` | one table, for `7z` |

The table shipped is `7z` and not `rar`, for three reasons: MultiArc itself sends `rpm`, `cpio`
and `deb` through the user's `7z` (§6); one program answers most of row 4.1 at once — rar, cab,
iso, rpm, cpio, lha, arj, msi, wim and more; and every switch in it was run against 7-Zip 23.01
before it was written down, with the listing test reading the output that program really
printed. A `rar` table is the next one and wants a machine with RARLAB's `rar` on it to be
verified the same way, rather than written from memory of its manual.

## 9. The decision that unblocks it: an external tool only ever reads

Taken 4 November 2026, to be revisited when there is a reason to.

> **A tool driven from a table may read an archive and extract from it. It may never create
> one, add to one, delete from one, or change one in any way.**

It is a renunciation, and worth stating as one: there will be no creating a `.rar` from the
pack dialog, and no `F8` on an entry inside one. The pack dialog's list of formats stays the
list of formats *this program* writes, which is what [`Format::writable`] already says, and
nothing in it becomes a property of the machine.

What it buys is that three of §7's four problems stop being problems:

| | §7 said | under the rule |
| --- | --- | --- |
| **Atomicity** | a change would have to copy the whole archive to a temporary, let the tool work on the copy, and rename — one full copy per change | **gone.** Nothing is ever changed, so SPEC 04 §4 has nothing to protect |
| **Progress** | a percentage per tool, parsed per tool, locale-dependent | **smaller.** Extraction is a copy out: the engine counts the bytes that land on the disk, which it already does, and the tool's own output goes to the job's log |
| **Cancellation** | killing a packer halfway leaves whatever it had written *inside the archive* | **smaller.** Killing an extractor leaves half-written files *beside* it, which the job deletes — the same thing a cancelled copy already does |
| **No shell** | a quoting bug in a line that writes the user's files | **still the rule**, and cheaper to keep: §8's `fill` builds argv, and the only names that ever reach a tool are in a list file |

The fourth, saying that a program is being run, is a line in the status line naming the tool
and not a dialog: a reader who pressed `Enter` on a `.rar` has asked for it to be opened, and
the honest thing is to say *how* rather than to ask whether.

And it settles the first format the two routes competed over. An `.iso` is a read-only disc
image, so nothing about it argues for reading it in process: the three Rust crates for it are a
work in progress abandoned in 2023, a subdirectory of somebody's hobby operating system, and
one single-maintainer crate that would bring two further dependencies — against a `7z` that
reads it today. **`iso` goes through the table**, and so do `rar`, `lha` and `arj`. What stays
a candidate for being read in process is `cpio` (which needs no dependency at all — it is the
`ar` reader again), `rpm` on top of it, and `cab`.

The first two are read in process since 0.30.0 (`crates/fcmd-arc/src/cpio.rs`), so an rpm opens
on a machine without `7z`, and this crate being asked first means the table is no longer
reached for either. `cab` followed, without the crate it was thought to want
(`crates/fcmd-arc/src/cab.rs`): stored and MSZIP folders are read in process, MSZIP being
deflate, which `flate2` already gives. What is left of it for the table is a cabinet packed
with LZX or Quantum, or a file split across a set: the cache reads the tables itself, sees
which it is, and hands those — and only those — to `7z`.

`iso` followed in its turn, and for the reason `cab` did: it needed no crate. ISO 9660 is a
few fixed records, and the same reader serves the images that are ISO 9660 at an offset — a
CloneCD `.img`, a `.bin`, a Nero `.nrg` — which `7z` does not all read
(`crates/fcmd-arc/src/iso.rs`, SPEC 04 §4g). What is left of it for the table is UDF: a disc
that has only UDF is not read here and goes to `7z` by its name, and one that has both is
read here and handed over where `7z` is installed, since its UDF side may hold more.

## 10. Running it

Built, with §9 decided:

| | |
| --- | --- |
| `Run` / `Spawn` / `Ran` | the one place in the program that spawns a child. Behind a trait, so the grammar is tested against output a real program really printed without that program having to be installed where the tests run, and so `Esc` has one thing to kill. Both pipes are drained on threads of their own, because a program that fills one while we read the other stops and so do we |
| `Tool::list` | `List` runs, its exit code is judged against `%E<n>`, and its output goes through the table's grammar |
| `Tool::extract` | `Extract` runs in a folder of ours, which is where the files land: none of these tools takes an output folder the same way and all of them write into the folder they were started in, which is MultiArc's answer too. The names go in a list file, never on the line |
| `Archive::open_external` | the rows become entries of the shape a zip's are, so the panel, the tree, the search inside archives and `Ctrl+A` needed no new code at all |
| `Archive::format` → `Option<Format>` | there is no `Format` for a `.rar`, and saying so in the type is what keeps the in-process paths from being asked about one. `Archive::label` is what the frame draws |
| `Cache::read` | this crate first, a table only for what is left: a `.zip` is never handed to `7z`, which would also read it |
| `ArcVfs::looks_like_archive` | says yes for a `.rar` too, by name and with no bytes read — so `Enter` means the same thing whichever reader is behind it |
| `needs_program` + `arc-needs-program` | a table that claims the format on a machine without the program is the one refusal the panel answers in the reader's own language, naming the program. The sentence is written by `ExtError::NotInstalled` and read back by `fcmd_arc::needs_program`, from two constants they share so they cannot drift; a test asserts they still agree |

Verified against the real thing, not only against canned output: `7z` makes a `.wim` — a
container this crate has no reader for — and the shipped table lists it, walks into `src`, and
hands back the bytes `7z` wrote. The test skips where `7z` is not installed rather than
failing, because what it would be reporting then is somebody's package manager.

Still to build:

- ~~a selection extracted through the job engine, with the bar counting bytes as they land~~
  — built: `ArcFs` learns from the engine which entries a job is about to ask for and runs
  `Extract` once for all of them, beside the destination; each file is moved into place as
  the program finishes it and its bytes are counted as they land (SPEC 04 §4). `Shift+F2`
  and the archive commands take a `.rar` like any other archive;
- ~~`Test` on `Alt+F6`~~ — built, as `Tool::test` behind *Test archive* (`arc.test`;
  `Alt+F6` is the link dialog here and stays that): the table's `Test` line runs once over
  every entry, and a complaint is matched to the entry it names without parsing the
  wording, since no two programs word one alike (SPEC 04 §4). Checked against 7-Zip 23.01
  on a `.wim` with a damaged file in it, which it reports as `ERROR: CRC Failed : <name>`;
- ~~`[[archiver]]` blocks in the configuration~~ — built: SPEC 07 §2b-quinquies is the reference.
  They are read once at startup and installed into one table for the whole run, which every
  archive cache and the decision whether `Enter` goes into a file both read, so a format a user
  added is the same format everywhere. A block named like a shipped one replaces it; a block
  with a line for an operation that writes is refused by name, which is where §9 is enforced;
- a `rar` table, which wants a machine with RARLAB's `rar` on it to be verified the same way.
  What a `.rar` gets meanwhile is checked against the real thing as far as a machine without
  `rar` allows: a RAR 5 archive of stored files is written by hand in a test (nothing free
  writes one) and the shipped `7z` table lists it, reads an entry out of it, passes it
  through `7z t`, and names the file a damaged copy is damaged in. The test skips where `7z`
  is missing or was built without RAR, which some distributions do. One thing learnt on the
  way and worth keeping: the `unrar` on a Debian-family machine is usually **unrar-free**
  (0.1.3 here), not RARLAB's. It prints two lines per entry, in a layout of its own, and its
  `t` only lists — it answered 0 for the damaged archive. A table named `unrar` written
  against one of the two would misread the other, so none is shipped, and a table for
  RARLAB's must tell them apart by the banner before trusting either.
