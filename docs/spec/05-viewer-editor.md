# SPEC 05 — Viewer and editor

**Implemented today** (M1): the viewer's text, dump and hex modes; no-wrap / character / word
wrapping; encoding detection (BOM, UTF-8 validity, the UTF-16 NUL pattern) with manual
switching between UTF-8, UTF-16LE/BE, CP1252 and CP437; plain, regex and hex-pattern search
with highlighted hits and next/previous; go to offset, `0x` offset or percentage; position undo;
bookmarks 0–9; follow mode; windowed reads with no line index, so file size does not matter.
Also implemented: **disassembly** of ELF/PE/Mach-O/raw x86, x86-64 and AArch64 with sections and
symbols, **JVM class files and .NET assemblies** read in process (constant pool, members and
JVM bytecode; metadata tables and CIL), and **decompilation** through an installed external
tool (§1.6).
Also implemented: the **editor** (`F4`, `Shift+F4` for a new file) — see the note under §2.
Also implemented: **syntax highlighting** in both (§2.5), for the languages and markups
`fcmd-syntax` knows, off with `ui.syntax = false`.
Since then the filtered view (§1.10), the next and previous file of the panel from inside the
viewer, AArch64 decoding in process and the side-by-side diff (§3) have shipped.
**Still to come**: the "all matches" list (§1.4), the preview pipeline (§1.7), and Python
bytecode and the other architectures decoded in process.

## 1. Viewer (`F3`)

### 1.1 Modes

| Mode | Purpose | Notes |
| --- | --- | --- |
| `text` | decoded text, wrap off/char/word | arbitrary line length, tabs expanded per config |
| `dump` | raw bytes as characters, fixed width | for binaries where text decoding lies |
| `hex` | offset + hex + ASCII/decoded pane | bytes-per-row adjustable (the arrows, since sideways means nothing else in a dump) in **blocks of eight** — 8, 16, 24, 32, 40, 48, 56, 64, the group the dump already draws a gap between — the widest the window can hold, and jumps aligned to the width |
| `markdown` | Markdown laid out to be read: the marks off, headings ruled, lists bulleted, tables drawn | **Implemented** (`Shift+F2`, and in `Shift+F4`'s ring). The one mode that reads the whole file, because a table's columns cannot be laid out from the part of it on screen: limited to 4 MiB, over which the file stays its source and says so. Every rendered line carries the `(offset, sub)` pair of the source line it came from, so scrolling, the bookmarks and the search need no line index. A search here searches what is on screen, not the marks behind it. An office document's text is shown through this mode (§1.16), and U+2028 in a paragraph ends the line there. |
| `table` | a tabular file as columns: a header row, aligned columns, horizontal scroll | see §1.11 — one mode for CSV, TSV, JSONL and DBF, because what differs between them is the reader and not the screen |
| `image` | a picture or a frame of a film, in real pixels or half blocks | see §1.14 — PNG, JPEG, GIF and BMP, decided by the file's first bytes; `F3` on a picture opens here and `F4` goes on to the bytes. §1.14a is the pixels, §1.15 the films |
| `preview` | rendered content (markdown, PDF page, media info, archive listing) | pluggable, see §1.7 |
| `structure` | a side pane that decodes what the file *is*: header fields, section and segment tables, imports and exports | `Shift+F11`, see §1.8; it rides alongside `hex` and `disasm` rather than replacing them |

Mode indicator in the status bar (`t`/`d`/`h`/`m`/`b`/`p`) plus encoding, position (offset, %,
line) and file size. `F2` toggles wrap in text mode.

**`F4` turns the wheel**: text → dump → hex → the laid-out document → the table → text again,
skipping the turns this file has no use for (a plain text file reads as no document and no
table). A file is often none of the things its name says it is, and trying the next way of
reading it should be one key rather than a choice from a list; the key bar says where the next
turn lands rather than naming one destination for ever. `Shift+F4` is hex and straight back,
for when hex is the one that was wanted. Disassembly stays on `F5`: it applies to a program and
to nothing else, and a wheel that stopped on it for every text file would be a wheel with a
hole in it.

### 1.2 Large files

- No full load, ever. The backing store is a windowed reader: `mmap` when the provider allows
  it and the file is stable, otherwise a chunk cache (default 8 MiB window, 4 windows).
- Line index is built lazily and incrementally in the background; the scrollbar shows an
  estimate until the index completes. `End` jumps by seeking, not by scanning.
- Non-seekable sources (stdin, a stream inside a solid archive) are spooled to a temp file with
  progress, or viewed in "forward only" mode with a note.
- **Follow mode** (`Shift+F`, like `tail -f`): watch for appends and auto-scroll; works on
  local and SFTP.

### 1.3 Encodings

`encoding_rs` + BOM sniffing + heuristic detection (UTF-8 validity, UTF-16 nul pattern, legacy
single-byte frequency); manual override from the code page list of §1.12. Invalid sequences
render as a visible replacement glyph with the raw byte shown in the status line. Line endings
CRLF/LF/CR/NEL all recognised and reported. Per-extension defaults are still owed.

### 1.12 The code page list (`Shift+F8`)

**What the program decodes with.** Five code pages are handled here because they have to be:
UTF-8 and the two UTF-16 byte orders are what a BOM names, and CP437 is the DOS box-drawing
page `encoding_rs` does not ship. Everything else is one of `encoding_rs`'s own encodings —
the Windows pages, CP866 and the two Macintosh ones, the ISO-8859 family, KOI8-R and KOI8-U,
and the East Asian multi-byte pages — which is what makes the list as long as FAR's without a
table per page in this repository.

**EBCDIC** is the exception that does need tables: `encoding_rs` implements the encodings of
the web and EBCDIC was never one. Three pages are offered, last in the list — CP037 (United
States and Canada), CP500 (International) and CP1047 (Latin-1 for open systems) — each a
256-entry table in `fcmd-view/src/ebcdic.rs`, every one a permutation of Latin-1, so a page
can write exactly Latin-1 and what is outside it becomes the page's own `?` (`0x6F`) in a
search and is refused in a save. Their ids are `ibm037`, `ibm500` and `ibm1047`; `cp037`,
`cp-037` and the bare number (`37` too) read as the same page. They are not among the five
`F8` walks by default, nor among the pages *Find files* and the recode dialog offer. A plain
search without case looks for each character as the page's byte in either case; *whole
words* is not applied there. The viewer's lines still break at the byte `0x0A` and nowhere
else, which is not EBCDIC's line feed (`0x25`) nor its next-line (`0x15`): such a file is a
single long line until `F2` wraps it. The editor, which splits the decoded text, breaks at
`0x25`.

**The list.** `Shift+F8` in the viewer, which is FAR's own key there (on a panel `Shift+F8`
deletes). It is a list one types into, the page the file is being read as is marked, and:

| Key | What it does |
| --- | --- |
| `Enter` | read the file as that page, and say so in the status line |
| `Ins` | mark the page as one `F8` walks, or unmark it. A marked page is shown with a `*` and comes first in the list |
| `F4` | give the page a name of your own, opening on what it is called now; an empty answer gives it back the program's name |

**`F8` walks the marked ones.** The list is thirty-odd pages long and nobody cycles through
thirty; marking three is what makes one key enough. With nothing marked, `F8` walks the five
the program handles itself, which is what it did before any of this existed.

**Written down.** A `[[codepage]]` block holds the two answers — whether `F8` walks a page and
what to call it — and *Save setup* writes them (SPEC 07). An id is the WHATWG name
(`windows-1251`, `KOI8-R`), because an id has to survive the list being reordered; reading one
is generous about how it was typed, so `cp1251`, `CP-1251` and the bare `1251` are the same
page.

**A file one comes back to.** `[viewer] remember` (on by default, and a row in *Viewer
settings*) makes a file open where it was left: the offset of the first row, the code page it
was being read in, the mode, the wrap, and the ten numbered bookmarks. It is written in the
state file, newest first and capped at five hundred and twelve files, and each answer is put
back on its own — a file remembered in a mode this build no longer has still opens at the
offset it was left at. The state is taken when the viewer closes, whichever of the dozen keys
closed it, and at exit for the file still on the screen.

Somebody who reads log files wants the end of every one rather than where they stopped last
week, which is why it is a setting and not a rule.

### 1.4 Search

- Plain, case-sensitive/insensitive, whole word, **regex** (`regex` crate, with a note that it
  is line-scoped by default and a "multiline" toggle), **hex pattern** (`4D 5A ?? 00`), and
  "fuzzy" (diacritics- and ligature-insensitive — FAR's idea, implemented via Unicode NFKD
  folding).
- All hits highlighted; a hit list (`All matches`) opens a jump menu; `n`/`N`, `Shift+F7`,
  `Alt+F7` navigate. Search runs in the background on a copy of the window reader so the UI
  keeps scrolling, with a progress indicator on big files.
- Search history shared with the editor and the find tool.
- **The end of the text is a question, not a wrap.** A search — the dialog's or a repeated
  one — that reaches the end of the file (its start, going backwards) asks, as FAR does,
  *End of the document reached — Continue from the beginning of the document?* with the
  query below; `Continue` searches again from the other end, `Esc` leaves the screen where
  it was, and a query found nowhere is then said on the status line. The viewer, the text
  editor and the hex editor ask the same question (`ConfirmAction::SearchWrap`, with
  `Viewer::find_from_edge`, `Editor::find_to_edge`/`find_from_edge`, `HexEdit::find_from_edge`).
  The incremental search (`Ctrl+S`) and `Ctrl+F3` still go round without asking:
  they are walks, not questions.
- **One file here, many files there.** A pattern that is worth running on one file is usually
  worth running on a tree, so the hex pattern and the regular expression are the same objects
  the find tool takes (SPEC 06 §1), and the hit list is the same list. The viewer does not grow
  its own multi-file search; the finder grows a hex mode and hands a hit back to the viewer at
  its offset.

### 1.5 Navigation extras

Go to offset / line / percent (`Alt+F8`, `:`), bookmarks 0..9 (set `Ctrl+Shift+N`, go
`Alt+N`), position undo (`Ctrl+Z`), next/previous file in the panel (`+`/`-`) keeping mode and
encoding, "jump to this file in the panel" (`Ctrl+F10`: the viewer closes and the cursor is on
the file — in the panel's folder when a row there is that file by its whole path, otherwise
in the file's own folder, read first), copy selection (`Ctrl+C`) including
hex-mode byte ranges.

### 1.5b Chrome (`Ctrl+B`, `Ctrl+Shift+B`, `Ctrl+S`)

Three rows of chrome the reader may take away one at a time, FAR's keys for each: the key bar
(`Ctrl+B`), the top line with the name and the position (`Ctrl+Shift+B`), and a scrollbar down
the right edge (`Ctrl+S`), which is the one that is off until asked for. Each row taken away is
a row of content gained, which is the whole reason for the keys — one long line, or a wide hex
dump, wants the window.

`Ctrl+B` was one of three spellings of page-up here, a vi habit, and `PgUp` and `Ctrl+Up` still
page up: FAR's key goes to FAR's feature and nothing is lost. What a key does is for the file
in front of the reader and is never written back; `[viewer]` (SPEC 10 §3.6b) is what a file
opens with.

The scrollbar says *where* in the file the reader is, not how much of it is on screen: how many
bytes a screenful holds is not a fixed fraction of a file — a wrapped line, a hex dump and a
rendered Markdown page each answer differently — so the thumb is one row at the percentage the
top line already shows.

### 1.6 Compiled files: disassembly and decompilation

Two different things, and the viewer is honest about which one it is doing.

**Disassembly — in process, no external tool.**

| What | How |
| --- | --- |
| Recognise the file | magic bytes: ELF, PE, NE, LE/LX, TE, Mach-O (incl. universal), WebAssembly, Java class, `.pyc`, `ar` archive, or raw |
| Read its structure | `object` (MIT/Apache-2.0): architecture, bitness, entry point, sections, function symbols |
| Decode instructions | `iced-x86` (MIT) for x86 and x86-64, Intel syntax, exact instruction lengths; `yaxpeax-arm` (0BSD) for AArch64, where every instruction is four bytes |
| Row format | `address  bytes  mnemonic operands`, with a `<symbol>:` heading where a function starts |
| Bad bytes | x86: one `(bad)` line per byte and the sweep resyncs one byte on, so data between functions does not hide the code after it. AArch64: one `(bad)` line per 32-bit word, because a fixed-width instruction set has no sync to lose and a byte-at-a-time resync would turn one unallocated encoding into four lines of noise |
| Scrolling | down decodes the next instruction; up uses the trail of offsets we came down through, because backward decoding of a variable-length instruction set can only guess — on AArch64 it is four bytes back, which is arithmetic |
| Huge files | ELF and PE keep their section tables at the *end*, so a prefix cannot be parsed. Above a 64 MiB limit (a debug build of a Rust program is routinely 100 MB) the viewer sweeps **raw bytes** with the host architecture and the status line says `raw x86-64 sweep (over the 64 MiB parse limit)` |
| Branch targets | asked of the decoder's own operands, never of the formatted text. On AArch64 the displacement in the encoding is turned into the address it names, because `b $+0x14` is what the bytes say and `b 401014h` is what the reader wants — and it is what `Enter` then follows |
| Other architectures | 32-bit ARM, RISC-V, MIPS, PowerPC and the rest are not decoded in process: the error names the external-tool route rather than pretending |

**Reading an architecture and writing it are two questions.** `Arch::disassemblable` answers
the first and `Arch::assemblable` the second, and the second is the shorter list: the assembler
of §2.8 is x86 only. On an ARM binary `F9` in the hex pane says so and writes nothing, which is
the only safe answer — a dialog that fell back to x86 there would put four bytes of nonsense
into somebody's binary and show them a plausible listing of it.

**Bytecode — in process, because it is a table not an analysis.** Where a format carries its
own symbols, there is nothing to guess, so we read it ourselves:

| Format | What `F5` produces |
| --- | --- |
| `.class` | a `javap -c`-style listing: class file version, flags, fields, and every method's bytecode with the constant pool resolved into the comments (`invokevirtual #17 // java/io/PrintStream.println:(Ljava/lang/String;)V`), absolute branch targets, `tableswitch`/`lookupswitch` with their cases, `wide` applied to the instruction it widens, and exception handlers |
| managed PE (.NET) | an `ildasm`-flavoured listing: the CLI header and metadata root, the `#~` table stream walked as far as MemberRef, methods grouped by type, tiny and fat method bodies, and IL with tokens resolved to names — `ldstr` literals come out of the `#US` heap as text |
| `.wasm` | the module's text format (WAT), printed in process by `wasmprinter` and shown as a view derived from the file, the way a `.class` is a `javap`-style listing; the structure pane lists what `wasmparser` reads — kind (module or component), version, the sections with their sizes and offsets, the types, the imports and exports, and the functions with their names from the `name` section and the size of their code, `Enter` going to it. Decided with the author on 16 November 2026, over the earlier refusal: measured then at 1,318,704 bytes, it costs 1,294,976 today (23,008,504 → 24,303,480, +5.6%), paid for a format that keeps growing and that these crates — the Bytecode Alliance's own — follow as it does. A `[[decompile]]` rule (`wasm2wat`) is still there for wabt's spelling |

The class-file parser is written here rather than taken as a dependency: the format is small
and completely specified (JVMS §4), and the interesting part — resolving the constant pool into
readable operands — is work no parser crate does for us. The .NET reader stops where honesty
does: signatures, generics and custom attributes are not parsed, and a token it cannot name
prints as `MemberRef(7)` rather than a guess.

Note on `CAFEBABE`: it is both a Java class file and a Mach-O universal binary. They are told
apart by what follows — a class file's major version is at least 45, a fat Mach-O's
architecture count is small.

**Decompilation — the specialists, called not reimplemented.** Turning machine code back into
C is a research project (Ghidra, RetDec, ILSpy); FinalCommander runs the installed one and
views its output:
- Everything else goes through a `[[decompile]]` rule (SPEC 07): `javap -c -p` for `.class`,
  `ilspycmd` for .NET assemblies, `python -m dis` for `.pyc`, `objdump -d -C` for an
  architecture we do not decode, `retdec-decompiler` for an `.exe`. A rule is offered only when
  its program is actually installed; when none is, the message says what to install.
- The command runs **directly, never through a shell**, so a path cannot turn into a command,
  on a worker thread with its output capped at 32 MiB.
- The result is shown as generated text: the status line reads `javap of Main.class`, and
  search, wrapping and go-to work on it like on any file.

Keys: `F5` disassemble, `F6` decompile. Both are refusable: the viewer never silently stays on
the old content.

**Colours (0.31.0).** The hex view and the disassembly are coloured from the theme's syntax
keys, which every theme already defines, under `ui.syntax` like the source colouring. In hex:
the offset in `syntax.type`; each byte by what it is — `00` in `syntax.comment`, the printable
ones in `syntax.text`, control bytes in `syntax.number`, the high half in `syntax.preproc`,
`FF` in `syntax.keyword` — and the character column's letters in `syntax.string` with its dots
dim. In the disassembly: the address in `syntax.type`, the bytes dim, the mnemonic by what it
does to the flow — jumps, calls, returns and traps in `syntax.preproc`, `nop` and its kin dim,
`push`/`pop` in `syntax.function`, the rest in `syntax.keyword` — then registers in
`syntax.string`, numbers in `syntax.number`, the size words (`qword ptr`, `short`) dim, and a
`<symbol>` in `syntax.function`, which a label row carries in bold. The runs are read off the
row's fixed columns (`binary_runs`), so a row the viewer lays out differently is simply left
plain rather than coloured wrong.

Nothing here circumvents a protection: it reads bytes the user can already read. What those
bytes may be used for is the user's licence question, not the file manager's.

### 1.8 Structure pane (`Shift+F11`)

The disassembler already parses a binary enough to find its architecture and entry point. The
structure pane shows the rest of what the parse already knows, which is most of what someone
opening a binary in a file manager actually wants: **what is this file, and where inside it is
anything.**

It is a pane, not a mode: it sits beside the hex or disassembly pane, `Tab` moves the focus
between them, and `Enter` on a row takes the other pane to that offset. That is the whole point
— the tables are navigation, not a report.

| Group | Rows |
| --- | --- |
| Identity | format, architecture, bitness, endianness, kind (executable, shared object, core, object file), entry point, and for a universal binary the list of slices |
| Header | the format's own header, field by field: name, raw bytes, and the decoded meaning (`e_machine 003E x86-64`) |
| Sections / segments | name, file offset, virtual address, size, flags, with the one the cursor is in marked |
| Imports / exports | library and symbol, with the file offset of the entry |
| Strings of note | the interpreter (`/lib64/ld-linux-x86-64.so.2`), the `rpath`, the SONAME, the build id; since 0.38.0 also the ABI note (`Linux 3.2.0 or later`), a Go build id, the systemd package note, the `.gnu_debuglink` file and CRC, and the compilers `.comment` names |
| PE: about the image (0.38.0) | the linker, OS and subsystem versions, the checksum, `DllCharacteristics` as mitigations (ASLR, DEP, CFG…); **Version** — `VS_FIXEDFILEINFO` and every `StringFileInfo` string (company, description, product, copyright, original name) and the translations; **Manifest** — the requested execution level and DPI awareness; **Debug** — the CodeView PDB path, GUID and age, a reproducible-build entry; **Signature** — each `WIN_CERTIFICATE`, the names its certificates carry and the signing time, or that the image is not signed |
| Mach-O: about the build (0.38.0) | the UUID, the platform with the oldest OS and the SDK (`LC_BUILD_VERSION` or the older `LC_VERSION_MIN_*`), the tools, the source version, whether the text is encrypted, each dylib's current and compatible version, the `LC_RPATH` entries; **Signature** — the CodeDirectory's identifier, team, flags (ad-hoc, hardened runtime) and hash, the entitlements' size, and the CMS certificates' names, or that it is not signed |
| Office documents (0.39.0) | OOXML (`docProps/core.xml` and `app.xml`: title, subject, author, keywords, comments, category, last saved by, revision, created, modified, printed; pages, words, characters, lines, paragraphs, slides, notes, editing time, company, manager, template, the application and its version) and OpenDocument (`meta.xml`: the same from `dc:`/`meta:` elements and `meta:document-statistic`), the kind from the parts present or `mimetype`. The zip is read only as far as that: the end-of-central-directory record from the last 64 kB, the directory, and the one or two entries inflated with the `flate2` the viewer already has, at most 1 MB each; a zip with neither part is not a document |
| Old Office documents (0.43) | `.doc`, `.xls`, `.ppt` and whatever else is an OLE compound file (`ole.rs`, on the reader `fcmd-arc::cfb` that the `.msg` container was written on — SPEC 04 §4d): the first section of `\x05SummaryInformation` (title, subject, author, keywords, comments, last saved by, revision, created, modified, printed, pages, words, characters, editing time, template, the application) and of `\x05DocumentSummaryInformation` (category, lines, paragraphs, slides, notes, hidden slides, company, manager), MS-OLEPS, strings in the set's code page or UTF-16, under the same row names as the zip formats so a search by property finds both; the kind from the stream present (`WordDocument`, `Workbook`, `PowerPoint Document`); then the streams and storages of the file with their sizes. Only the tables and those two streams are read, at most 1 MB each, whatever the size of the file |
| Mail (0.43) | `.eml` — recognised by its first lines being headers, at least two of them mail's own, after every format with a signature has had its turn — and Outlook `.msg` (`mime.rs`, `ole.rs`): from, to, cc, subject and date, then the tree of parts that `structure.txt` shows in the message opened as a folder (SPEC 04 §4d), built by the same code: type, transfer encoding, decoded size, name. A part of an `.eml` is a target: `Enter` goes to where its headers start. At most 64 MiB of an `.eml` is read for it; of a `.msg`, the tables and the small property streams and none of the bodies |
| Pictures and sound (0.38.0) | JPEG: size, encoding, density, comment and EXIF — camera, lens, date taken, exposure, aperture, ISO, focal length, orientation, and the GPS position as its own row; PNG: size, colour, density, time, `tEXt`/`zTXt`/`iTXt` text (inflated, up to 16 MiB), embedded EXIF, animation; WebP (0.40): size, encoding, animation, EXIF, XMP; **AI generation** (0.40, `aigen.rs`): ComfyUI (the API graph followed back from `KSampler` / `SamplerCustomAdvanced`), A1111/Forge `parameters` or EXIF user comment, Fooocus and SwarmUI JSON, InvokeAI `invokeai_metadata`, NovelAI, and C2PA manifests (`caBX`, WebP `C2PA`, JPEG APP11) — `Enter` on a `RowKind::Text` row opens the text as a derived view, JSON pretty-printed; `file.strip_metadata` (`strip.rs`) rewrites PNG chunks, WebP chunks (keeping VP8X flags true) and JPEG segments without decoding, in three modes (all, AI only, all but camera EXIF and copyright, with EXIF rebuilt from whitelisted IFD0/Exif tags), the original copied to `fcmd-undo/` for `Undo::Restore`; GIF: size; MP3: ID3v2.2–2.4 read whole (up to 16 MiB), with the tag's and each frame's unsynchronisation undone, the v2.4 data length indicator skipped and a compressed or encrypted frame named as not read — the text frames, `TXXX` by its description (dropped when it only repeats the comment), the URL frames (`WOAS` source, `WOAR`, `WXXX`…), the comment, the **lyrics** (`USLT`: a `RowKind::Text` row with the lines joined by ` / ` so a metadata search finds a word in them, and `Enter` opening the frame's whole text; the language field is not shown, since writers put `eng` whatever the words are in), synchronised lyrics' presence, the cover with its picture type, MIME and description (a `RowKind::Entry` row at the frame's offset; `Enter` on it — `tags::picture_at` takes the `APIC` frame, unsynchronised and with the data length indicator skipped, or a FLAC `PICTURE` block — decodes the picture and shows it as `Mode::Image`, `base_mode` untouched so `F2` goes back), `GEOB` objects and a C2PA manifest as *Content credentials*; a Suno file (`WOAS` on `suno.com`, or a comment `made with suno; created=…; id=…`) says *made with Suno* and its comment is split into the creation time and the song's id; then the first MPEG frame after the tag — version, layer, sample rate, channels, and from a Xing/Info header the frame count, so the exact length, the average bitrate and the LAME encoder's name — or ID3v1; FLAC: the stream, its length and the Vorbis comments; Ogg Vorbis and Opus: the stream and the comments |

A signature is **read, not verified**: the rows name the certificates and say "not verified",
because checking a chain needs the trust store of the machine that will run the file, and a
pane that said "valid" from here would be saying something it does not know. Every reader of
these parts takes a bounded slice — 16 MB of resources, 1 MB of a version block, a signature
or a certificate table, 512 kB of the start of a picture or a sound — and stops at the first
length that does not fit.

Rules it follows:

- **It reads bytes, it never loads a file.** `object`'s `ReadCache` over the open handle, so an
  ELF whose section table lives at the end of a 3 GB file costs two seeks, not 3 GB of memory.
  The 64 MiB parse limit of §1.6 applies to the *disassembler's* need for a symbol table, not to
  reading a header, so a huge file still gets its identity and its section list.
- **A field it cannot decode is shown raw**, never guessed, and the pane says which parser
  produced it.
- **A broken file is a normal case**, not an error dialog: a truncated header fills the rows it
  can and marks the rest `(truncated)`. Anyone opening a corrupt binary is opening it *because*
  it is corrupt.
- **Nothing is executed and nothing is trusted.** Offsets out of range, sizes past the end of
  the file, a section count of 0xFFFF — all of it is hostile input from a program whose job is
  to look at other people's files, and every field is range-checked against the real length
  before it is used.

Formats, in the order they are worth having: ELF, PE (including .NET's CLI header) and Mach-O
first, because those are the files people open; then archives (`ar`, and the member list of a
`zip`); and the older families after them, which are there now:

- **NE**, the 16-bit New Executable of Windows 1.0 to 3.11 and OS/2 1.x. Its header and its
  segment table, whose entries are the one place in these families where a file offset falls
  out of the header arithmetic — a sector number shifted by `ne_align` — so those rows are
  what `Enter` follows.
- **LE** and **LX**, the Linear Executables: OS/2 2.0 and later, and the DOS extenders and
  Windows 9x VxDs. The two share this header as far as the object table, and differ in how a
  page becomes a file offset — `LX` shifts a page's own offset, `LE` numbers its pages from
  one data base — so the objects are listed with their sizes and permissions and the *tables*
  are what `Enter` follows. A page decoded against the wrong one of the two layouts would
  send a reader to a plausible wrong place, which is worse than sending them to the table.
- **TE**, the Terse Executable that UEFI firmware is built out of: a PE with the stub, the
  signature and most of the optional header cut off, so it has a magic of its own (`VZ`) and
  no `MZ` in front of it. `StrippedSize` is the whole of the arithmetic — the section headers
  still carry the offsets the PE had, so a file offset is that offset less what was removed
  plus this header's own forty bytes. There is no separate TE64: the header always carries a
  64-bit image base, and `Machine` is what says x86-64 from IA-32.

Then the files that are **not programs** but are still a tree of records with a length on each,
which is the same walk and the same question — what is this, and where inside it is anything:

- **ISO base media** (MP4, MOV, M4A, M4V, 3GP, HEIF/AVIF): a tree of boxes. The brands, the
  movie header's timescale and duration, every track with its handler, its codec, its stored
  size or its sample rate, the language, the iTunes-style tags of an `.m4a`, and the top-level
  boxes with one level inside `moov` as the rows `Enter` follows. A film is three gigabytes of
  `mdat` and this reads sixteen bytes per box plus the `moov`.
- **Matroska** (MKV, WebM, MKA): EBML, whose ids and lengths are variable-width integers. The
  `DocType`, the segment's `TimecodeScale` and `Duration`, the title and the writing
  application, every `TrackEntry`, and the segment's children as navigation — with the clusters
  listed once and then counted, because a two-hour film has tens of thousands of them. An
  element of unknown length, which is how a stream still being written says so, stops the walk
  at that level instead of the file.
- **RIFF** (AVI, WAVE, WebP): the ancestor of both. AVI's main header and one group per stream
  with the codec taken from the *format* chunk, because `strh`'s handler is zero in half the
  files ever written; WAVE's format and how long its data plays; WebP's canvas, which is the
  one picture size our own decoder cannot give.
- **PDF**: the index is at the end, may be a chain of them — one per incremental save — and
  since 1.5 is itself a deflated object whose catalogue lives inside *object streams*. So this
  follows `startxref`, reads either the classic table or the stream, inflates what it must
  (undoing the PNG predictor), and reports the version, the page count, the first page's paper,
  the `/Info` fields, what `/Encrypt` allows, and how many revisions the file carries. The pages
  are rows `Enter` follows; an object packed into a stream sends `Enter` to the stream that
  holds it, because that is where its bytes are. **When the index does not lead anywhere the
  file is read for `N G obj` and that is believed instead**, which is what a repair tool does
  and what a truncated download or a hand-edited file needs. An encrypted file's strings are
  ciphertext and are shown as `(encrypted)` rather than as rubbish.

What a container reader deliberately does *not* do is decode a frame, and what the PDF reader
does not do is pull out the text: the first wants a video codec — a C library and a licence
this project has refused — and the second wants the content stream's operators and the font's
`ToUnicode` map, which is a typesetting engine that still gets a scanned page wrong. Both have
an honest answer: a film's frames come from `ffmpeg` run as a program (§1.15), and a PDF's
text from a `[[decompile]]` rule with `pdftotext` (SPEC 06 §5b), chosen by mask and run on
`Shift+F6`.

What none of the three executable families gets is the equivalent of the PE reader's import and export walks:
those want a second format each — a stream of counted strings, a stream of entry bundles —
and nothing here can be tested against a real file of them.

### 1.9 Following a branch

In the disassembly pane, `Enter` on an instruction whose operand is an address — a `call`, a
`jmp`, a conditional branch, a `lea` of a string — moves to it; `Backspace` comes back. The
stack of places jumped from is shown at the foot of the pane, so a walk into a function has a
way home. `Alt+F8` already takes an offset and learns to take a virtual address too (`0x1B50`
means the file offset; `va:0x401B50` the loaded address), because a disassembly listing names
addresses, not offsets.

Where the structure pane has read a symbol table, the operand carries the name
(`call 0000001F80 <fcmd_main>`); where it has not, the address stands alone. The viewer never
invents a name.

### 1.10 Raw devices

A block device is a file: on Linux and macOS the viewer and the hex pane open `/dev/sdb` or a
partition with no special case at all. Two things do need care, and they are the whole feature.

**The size.** `stat` reports zero for a device, so a viewer that believes it shows an empty
screen over a terabyte of disk. It is measured instead, by seeking to the end — which the
kernel answers for a block device without reading anything, and which needs no `ioctl` and no
C dependency (`fcmd_core::device::length`). What cannot be measured that way — a character
device, a pipe — is reported as an unknown length rather than as an empty file. A directory
listing never measures: opening every entry of `/dev` to list it could block on a tape or a
modem, so the panel shows the metadata's zero and the size appears when the device is opened.

**Writing.** A device opens **read-only**, and the status line names it and the size it
measured. The refusal is not a policy but the shape of the save: an atomic save writes a new
file beside the old one and renames it over the top, and there is no such move onto a disk.
Writing the bytes *out* to a file is allowed and is how a device is dumped — `F12` on a
marked block, or `F2` to a name of its own.

**Windows** (shipped 0.19.0) is where a device stops looking like a file, in three ways, and
each one is handled in exactly one place:

| What is different | Where it is answered |
| --- | --- |
| The name. There is no `/dev`: a disk is `\\.\PhysicalDrive0` and a volume is `\\.\C:`, names the filesystem does not list, so they are typed rather than arrived at from a panel | `fcmd_platform::is_device_path` |
| `metadata` on such a name *fails* — it asks the filesystem about something that is not in it — and a seek to the end answers nothing. The length is asked of the device: `IOCTL_DISK_GET_LENGTH_INFO`, with the drive geometry as a second try for a device that only implements that | `fcmd_platform::geometry` |
| The handle refuses a read that does not start on a sector boundary or is not a whole number of sectors long — `ERROR_INVALID_PARAMETER`, for a call that works on any file. So the sector size comes back with the length, and every read is widened to the sectors around what was asked for | `fcmd_core::device::read_at` |

The viewer and the hex pane both read through that one function, so they cannot disagree about
it, and the arithmetic is tested against an ordinary file: reading *through* the sector path
has to give exactly the bytes reading without it gives, at every offset and every length. A
device that will not say how long it is reads as a length nobody knows rather than as empty.

Opening a raw device on Windows needs Administrator rights, and the refusal says so instead of
leaving the system's own "Access is denied" to be puzzled over. The `unsafe` is in
`fcmd-platform` with everything else that needs it, which is the rule the workspace is built
on.

### 1.13 Decoding (`Alt+B`)

A certificate, a private key, an attachment pulled out of a mail, a `data:` URI pasted into a
file: all of them are bytes somebody wrote down in sixty-four printable characters, and all of
them are unreadable until something decodes them. The viewer is where one looks at a file one
did not write, so this is where the undoing belongs.

`Alt+B` decodes the file and shows what came out, keeping the path in the title. The bytes
decide how they are drawn: text when they read as text, the hex pane when they do not, which
is the common case — what people write down in base64 is usually something that was never
text. The status line says how many bytes came out, because that figure is how one knows the
decode was the right one.

Since 0.43 it reads every format *Files → Decode* reads (SPEC 03 §9a) — base64, base32,
UUencode, XXencode, yEnc, quoted-printable, hex, percent-encoding — found from the file
itself; a file that holds several decoded files shows the first and says how many there are.
`Shift+F2` saves what came out under the name the file carries, asked for first, and never
over a file that is there.

For base64, three shapes are read, because all three turn up: the bare payload, with or without padding
and with or without line breaks; **PEM armour**, where `-----BEGIN …-----` and `-----END …-----`
are skipped and the payload between them is decoded; and a **`data:` URI**, where everything up
to and including `;base64,` is a label rather than data. Both alphabets are accepted — the
standard one ending `+/` and the URL-safe one ending `-_` — because refusing the second would
mean refusing every token a web application ever issued, and one file is never both.

**A file that is only mostly base64 is not decoded.** The refusal names the byte that stopped
it and where it is, which is the one thing worth knowing: decoding as far as the first bad
character would produce bytes nobody wrote. The whole file is decoded at once, because base64
is only meaningful whole — a window into the middle of it decodes to bytes offset by whatever
the window cut through — so there is a limit (32 MiB of payload, 24 of bytes), above which
the file is not one somebody is reading by eye.

It is the one view that *replaces* the file rather than drawing it another way, so the key
does not toggle: the viewer now holds the decoded bytes, and `Esc` and opening the file again
are the way back, as they are from a disassembly. One undoing per file: a decoded view is not
decoded again.

### 1.14 Pictures (`F3` on a picture)

A `.png`, a `.jpg`, a `.gif` or a `.bmp` opens as the picture. That is what somebody pressing
`F3` on a screenshot came for, and `F4`'s wheel goes on to the dump and the hex for the times
they came for the bytes instead — the file is still a file, and nothing about it is hidden.

**Half blocks, and why those first.** A terminal cell is about twice as tall as it is wide, so
a cell holding `▀` with the top half in the foreground colour and the bottom in the background
is two pixels that are each very nearly square. A window of `cols × rows` cells is therefore a
canvas of `cols × 2·rows` pixels. It works in **every** terminal there is, which is the reason
to do it this way before anything else: the graphics protocols — kitty's, iTerm2's, sixel —
put real pixels on the screen and are worth having, but each works in some terminals and not
others, and a picture one cannot see at all is worse than one made of blocks. They are
§1.14a, and half blocks stay underneath them as what is drawn whenever they cannot be.

- **The file decides, not the name.** PNG, JPEG, GIF and BMP are recognised by their first
  bytes. A `.txt` that is really a PNG opens as the picture and a `.png` that is really a
  JPEG opens as the JPEG, because a magic number cannot lie and a name can.
- **Scaled down, never up.** A photograph is fitted into the window keeping its shape; a
  sixteen-pixel icon is drawn at sixteen by eight cells rather than blown up to fill the
  screen, which would be a grid of coloured squares that says nothing. Centred, as every
  picture viewer draws one.
- **The scaling averages.** Each drawn pixel is the mean of the source rectangle it covers,
  so the text in a screenshot stays legible where picking one source pixel per target would
  drop half the strokes.
- **What is transparent shows the viewer's own background through it**, mixed in the
  proportion the pixel is transparent, so a PNG with a cut-out does not come out on a square
  of whatever colour happened to be stored under the alpha.
- A picture is decoded **whole** — there is no first screenful of a PNG — so the limits are
  on the file (256 MiB) and on the picture (50 megapixels), and a file above either says so
  instead of being read. A file that is damaged says what the decoder said.
- Nothing scrolls: the picture is already the size of the window. The keys are not broken,
  there is simply nowhere to go.

The decoding is `image` with `default-features = false` — the four formats a commander
actually opens, no research formats, no `rayon`, no C. The drawing is ours.

### 1.14a Real pixels: kitty, iTerm2, sixel

Where the terminal can take a picture as pixels, the picture mode sends it one. Three
protocols cover what is in use: **kitty's graphics protocol** (kitty, Ghostty, Konsole),
**iTerm2's inline images** (iTerm2, WezTerm, VS Code's terminal) and **sixel** (foot, mlterm,
contour, `xterm -ti 340`, Windows Terminal from 1.22).

**The setting.** `viewer.pixels = "auto" | "kitty" | "iterm" | "sixel" | "off"`, `auto` by
default; a row of the viewer settings dialog (SPEC 10 §3.6) and of the settings browser.

**`auto` never asks the terminal.** Asking means writing a query and reading the answer off
the keyboard's own channel: a terminal that does not answer leaves the program waiting, and
one that answers late types its answer into whatever has the focus by then. So `auto` reads
what the terminal exported before the program started and says yes only to what is known to
draw what it is sent (`fcmd_tui::pixels_from_env`):

| Environment | Protocol |
| --- | --- |
| `TMUX`, `STY` or `ZELLIJ` set, or `TERM` starting `screen` or `tmux` | none — a multiplexer draws the screen itself |
| `KITTY_WINDOW_ID` set, or `TERM=xterm-kitty` | kitty |
| `TERM=xterm-ghostty`, or `TERM_PROGRAM=ghostty` | kitty |
| `TERM_PROGRAM=iTerm.app` or `WezTerm` | iTerm2 |
| `TERM` starting `foot` or `contour`, or `mlterm` | sixel, and only when the size of a cell is known |
| anything else | none |

Deliberately not decided: Windows Terminal (it draws sixel from 1.22 and exports no version),
xterm (sixel only as a VT340), VS Code (iTerm2's images only with a setting of its own on),
Konsole (kitty's protocol, but how much of it is not told by `KONSOLE_VERSION`).
Each is a value of the setting away, and a wrong `auto` there would be a blank where a
picture was.

**The size of a cell.** kitty and iTerm2 are told how many cells an image covers and scale it
themselves; sixel is drawn pixel for pixel, so the size of a cell in pixels decides whether a
picture fits the cells left for it. In order: `viewer.cell_width` × `viewer.cell_height` when
both are set; ten by twenty for sixel in Windows Terminal, which draws sixel on a VT340's
cells whatever its font; what the system reports for the terminal's window (`TIOCGWINSZ`,
answered by the kernel — not a terminal query; nothing on Windows); eight by sixteen. It is
read again when the window changes size.

**Scaling and encoding** (`fcmd_view::pixels`). The picture is fitted to the window by the
same two rules as the half blocks — down keeping its shape, never up — at the cells' size in
pixels, and drawn onto a canvas of exactly the whole cells it covers, centred. For kitty and
iTerm2 the canvas is a PNG with transparent padding, compressed quickly rather than well. For
sixel it is composited over the window's own colour and encoded by our own encoder: a palette
of 256 chosen by median cut over a five-bit-a-channel histogram, Floyd–Steinberg error
diffusion onto it, run-length encoding, raster attributes stating the size. A picture with
256 colours or fewer keeps exactly those and is not dithered. The encoder is deterministic:
the same picture is the same bytes. All of this runs on a worker (`Request::Pixels`,
`Event::Pixels`), keyed by the picture, the window, the cell and the protocol, and is done
once per key.

**On the wire** (`fcmd-tui`). kitty: `ESC _ G a=T,f=100,i=<n>,c=<cols>,r=<rows>,C=1,q=2,m=<more> ;
<base64> ESC \` in pieces of at most 4096 characters — `q=2` so the terminal sends nothing
back, `C=1` so the cursor does not move — and `a=d,d=I,i=<n>` to delete. iTerm2: `ESC ] 1337 ;
File=inline=1;size=<bytes>;width=<cols>;height=<rows>;preserveAspectRatio=0 : <base64> BEL`.
Sixel: `ESC P 0;1;0 q "1;1;<w>;<h> … ESC \`.

**Living with the cell buffer.** A picture is not a cell and the diff-based painter knows
nothing of it. Each frame carries a list of *placements* — the cells, the protocol, the
picture's number, the bytes — handed to `Term::draw_with` beside the buffer:

- The cells under a placement are **blank cells of the window's colour** in the buffer. They
  are painted like any others, the picture is written after them, and since they do not
  change between frames the diff never writes over it. A picture is sent once, not once a
  frame.
- A placement that is **gone or changed** is taken off: kitty is told to delete the image;
  for sixel and iTerm2 the cells it covered are forgotten from the previous frame, so the
  diff writes every one of them again, which is what erases it. Where another picture takes
  exactly the same cells — the next frame of a film — the cells are not written in between.
- A placement whose cells **were written this frame** is sent again for sixel and iTerm2,
  where writing a cell erases what was drawn in it. kitty keeps its images on a layer of
  their own and needs nothing.
- After `invalidate()` — a resize, another program on the screen — every picture is taken
  off and sent again, and leaving the terminal deletes kitty's.
- **Anything drawn across a picture puts it back in half blocks.** While a frame is drawn,
  the cells of a placement hold a private mark; a dialog, a menu or its shadow replaces or
  recolours some of them, and if at the end one cell of a placement is not as it was marked
  the whole frame is drawn again with no placements. An image lies on top of the text and
  would cover what was put there; half blocks lie under it.
- Sixel and iTerm2 leave the cursor below the image, and a cursor pushed off the last row
  scrolls the screen: for them a picture never takes the last row.

**Half blocks are always there.** They are what is drawn with no protocol, while a picture's
pixels are being encoded, under a dialog, and in every test and every screenshot — drawn in
the cells the pixels will take, so a picture sharpens where it stands rather than changing
size. The film's previous frame stays up while the next is encoded, so stepping and playing
do not blink through them.

Tested against a real terminal: sixel in xterm (VT340 mode). kitty's and iTerm2's are tested
by the bytes they are sent.

### 1.15 Films: frames through `ffmpeg`

`F3` and the quick view on a video show a frame of it. fcmd decodes no video — the codecs
carry patents, the complete libraries are LGPL or GPL, and no decoder in Rust is ready — so
the frame is asked of the **`ffmpeg` on the machine, run as a program and never linked**, by
the rule every external program follows (SPEC 02 §14): found on the `PATH`, listed in the
external programs panel, and named by the viewer when it is missing.

- **What is a film.** A container the structure pane reads (§1.8) — ISO base media, Matroska,
  AVI — with a picture track. The first bytes only say "perhaps" (`media::may_be_film`); the
  tracks say, and they are read on the worker (`media::film`), which is also where the
  running time and the codec on the status line come from. An `.m4a` is a container of sound
  and is not a film; other containers (MPEG-TS, FLV, ASF) are not recognised yet.
- **One frame**: `ffmpeg -hide_banner -loglevel error -nostdin -ss <t> -i <file> -frames:v 1
  -an -sn -vf scale='min(W,iw)':'min(H,ih)':force_original_aspect_ratio=decrease -f image2pipe
  -vcodec png -`. The seek comes before the input, so the last minute is as quick as the
  first; the frame is scaled by `ffmpeg` to the window it will be drawn in, in pixels, and
  never up; fifteen seconds is the limit, after which the program is stopped. What comes
  down the pipe is a PNG, and from there a frame is a picture (§1.14, §1.14a).
- **Where it opens**: a tenth of the way in, in the viewer and the quick view alike.
- **Stepping**: `PgDn`/`→` and `PgUp`/`←` move by a tenth of the running time, `Home` and
  `End` go to the first frame and to the last one worth asking for (a hundredth of the film,
  at most a second, before its end — the very end has no frame). Steps add up before their
  frames arrive: three quick presses are three tenths. A film that does not say how long it
  is steps by ten seconds.
- **The status line** leads with `time / duration  codec width×height`.
- **Playing** (`Space`, and `Space` again to pause): `ffmpeg -re … -vf fps=8,scale=… -f
  image2pipe -vcodec png -`, a stream of PNGs cut where each ends, eight a second, without
  sound. `-re` makes `ffmpeg` keep the film's own time, the worker sends one event a frame,
  and the loop keeps no clock. It stops at the end of the film, on a step, on `F4`, and when
  the viewer closes. A preview, not a player.
- **An answer for a question that was replaced is dropped.** Every ask has a number; the
  viewer keeps the newest, the workers share it, and a worker fetching an older frame stops
  its `ffmpeg` and says nothing.
- **Without `ffmpeg`** the viewer says so on the status line, with what the film is, and the
  file stays what it opened as — `Shift+F11` still reads the container. The quick view says
  nothing: it would say it for every film the cursor passed. A frame `ffmpeg` could not give
  is an error with `ffmpeg`'s own first line in it.
- Only a file on this disk: a film on a server is fetched whole by `F3` first, as every file
  is, and the quick view does not fetch.

#### 1.15a Sound: played through `ffplay` or `mpv`

The same rule for sound (`audio.rs`): fcmd decodes none, and a sound file is handed to the
first of **`ffplay`** (it comes with `ffmpeg`) and **`mpv`** found on the `PATH`, run with no
window and no terminal — `ffplay -nodisp -autoexit -nostats -loglevel quiet [-ss <t>] <file>`,
`mpv --no-video --no-terminal --really-quiet [--start=<t>] -- <file>` — with its input and
output on the null device. Both are listed in the external programs panel.

- **What is a sound**: by the first bytes (`media::may_be_sound`) — an ID3 tag or an MPEG audio
  frame's sync word, `fLaC`, `OggS`, RIFF `WAVE`, `FORM` `AIFF`/`AIFC`, an `ftyp` of `M4A ` or
  `M4B `. A film's sound is the film's and is not counted.
- **Keys**: `p` plays from the beginning, pauses, and plays on; `Shift+P` stops
  (`viewer.play`, `viewer.stop`). Neither player can be told to pause without a window or a
  terminal to send the key to, so a pause stops the player and remembers the moment, and
  playing on starts it again with that seek. A sound paused within a second of its end starts
  from the beginning.
- **The status line** leads with `▶ time / length`, `⏸` while paused. The time is the app's
  own clock from the moment the player was started, not read back from the player; the
  length is the *length* (MP3 from the Xing/Info header, FLAC) or *duration* (WAVE, MPEG-4)
  row of the structure pane, and is left out when the file does not say. While it plays the
  loop wakes once a second for it, and only then.
- **It stops** when the viewer of that file is no longer on screen — closed, `+`/`-` to
  another file, or the program quit — checked on every turn of the loop, and the player is
  killed when the state that holds it is dropped. One sound at a time: `p` on another file
  stops the first.
- **The end**: a player that exits by itself with success says *the sound has ended* and `p`
  plays it again; one that fails is named as unable to play the file. No player installed:
  the status line names both and the panel where they are installed.
- Only a file on this disk, as for a film: the copy `F3` fetched of a file on a server.
- **Later**: an MP3 decoder in process (a crate from the author's *inga* project) replaces the
  external player for MP3.

### 1.16 Office documents: the text, laid out

`F3` on a word processor's document shows its words. Before this an office document was a zip
to the viewer, and all that could be read of it was its properties in the structure pane
(§1.8); the text is what somebody opening one came for.

**What is read.** By name: `.docx`, `.docm`, `.dotx`, `.dotm` (Word); `.odt`, `.ott`
(OpenDocument text); `.pptx`, `.pptm`, `.ppsx`, `.potx` (PowerPoint); `.odp`, `.otp`
(OpenDocument presentation). Which of the families a file is comes from the parts its zip
holds — `word/document.xml`, `ppt/presentation.xml`, `content.xml` — and not from the name.

**E-books** go the same way (feature `ebooks` of `fcmd-view`, which the compact build leaves
out). An `.epub` is a zip whose `META-INF/container.xml` names the package file; the package
gives the title (`dc:title`), the authors (`dc:creator`), the pages by id and their order (the
spine). The contents come from the EPUB 3 `nav` page (`properties="nav"`), or else from the
EPUB 2 `.ncx` the spine names, and are written first as a nested list under *Contents*; each
page of the spine that is XHTML then follows, read flat — a block that opens ends the
paragraph before it, `h1`…`h6` are headings, `ul`/`ol` lists, `table` a table, `b`/`strong`,
`i`/`em`/`cite`, `s`/`del` marks, `img` its `alt`; `head`, `script` and `style` are not text,
and the `nav` page is not read twice. A FictionBook is one XML file, or the one `.fb2` in a
zip (`.fb2.zip`, `.fbz`): `title-info` gives the title, the authors and the annotation and the
rest of the head is passed over; each `section`'s `title` is a heading one deeper than the
section that holds it, its paragraphs joined by a dash; `p`, `v`, `subtitle` and
`text-author` are paragraphs, `emphasis`, `strong` and `strikethrough` marks; a `body` named
`notes` comes after a rule; `binary` — the pictures, base64 — is never looked at. The
declaration's `encoding` is honoured for any XML read here, which is how a `windows-1251` book
reads. At most 5000 pages and 5000 contents entries; the allowances below are the book's.

**How it is shown.** The document is turned into Markdown and drawn by the Markdown view
(§1.1): no second layout engine, and the same headings, bullets, hanging indents and drawn
tables a README has. The Markdown is a form in between that nobody reads, so every character
of the document's own text that Markdown would read as a mark is escaped — an asterisk in a
paragraph is an asterisk on the screen.

| In the document | On the screen |
| --- | --- |
| A heading — Word: the paragraph style whose *name* is `heading 1`…`9` or `Title` in `word/styles.xml` (the id is `Titolo1` in an Italian Word and `Heading1` in an English one; the name is the same in both), or `w:outlineLvl`; with no styles part, an id `HeadingN`. ODF: `text:h` with its `text:outline-level` | A heading of that level, ruled under for the first two |
| A paragraph | Wrapped to the window |
| Bold, italic, struck out — Word's `w:b`, `w:i`, `w:strike` on the run; ODF's automatic text styles; PowerPoint's `b`, `i`, `strike` | Bold, the emphasis colour, the struck-out colour. Not inside a heading or a table cell, which are drawn one way throughout; a format that comes from a named style is not followed |
| A list — Word: `w:numPr`, bulleted or numbered as `word/numbering.xml` says for that list and level; ODF: `text:list`, numbered where its list style (in the content or in `styles.xml`) has a number format for the level | Bullets by depth or numbers counted per list and level, starting at one; a second paragraph of an ODF item on a line of its own under the first |
| A table | Drawn as a table, the first row as its heading. A cell's paragraphs are joined on one line; a table inside a cell gives the cell its words; merged cells are not spanned |
| A line break (`w:br`, `text:line-break`, `a:br`), a tab | A new line inside the paragraph; four spaces |
| A picture | `[image: name]` — the drawing's description or name |
| A footnote or an endnote | `[n]` where it is referred to, numbered in the order of reference, and `[n] text` under a rule at the end |
| A slide | `Slide n` as a second-level heading, in the order the presentation shows them (`p:sldIdLst`, not the numbers in the file names); its title a third-level heading, the paragraphs of its body an outline of bullets, a text box paragraphs, a table a table. The date, the footer and the slide number are left out, and so are the speaker's notes |

Left out because it is not the document: text deleted under tracked changes, comments, the
headers and footers of a page, the fallback copy of a drawing (`mc:Fallback`), field codes.
Fonts, sizes, colours, alignment, columns and the position of anything on a page are not
shown and are not meant to be.

**The line separator.** A line break inside a paragraph is written into the Markdown as
U+2028, and the Markdown view starts a new line there under the indent a wrapped line would
have. That holds for a Markdown file that contains one too, which is what the character
means.

**The keys and the setting are Markdown's.** `ui.markdown` (*Interface → Markdown laid out to
be read*) decides whether a document opens as its text; `Shift+F2` switches between the text
and the source; `F2` goes from the text to the source; `F4`'s ring has the text after the
hex. The **source of a document is the file**: a zip, shown as the dump it opened as before —
never the Markdown in between. While the text is shown the status line calls it `document
text`, and the structure pane keeps saying what the file says about itself.

**Search** (`F7`, `Shift+F7`, `Alt+F7`) in a document's text goes rendered line by rendered
line and finds what is on the screen: the Markdown behind it has a backslash before every
full stop, and a search for `3.5` there would find nothing a reader can see. A match that a
wrap splits over two lines is not found.

**Limits.** None of them is the file's word:

- the file: 256 MiB (`DOCUMENT_LIMIT`) — a report is mostly its pictures, which are not read;
- the XML inflated out of it, all parts together: 16 MiB (`document::XML_LIMIT`). The count
  is on what comes *out* of the inflater, whatever size the entry declares, so an entry of a
  few kilobytes that inflates to gigabytes is stopped at the limit and refused;
- the text: 4 MiB, the Markdown limit;
- 2 000 slides.

Past any of them the document is not laid out: the status line says `the document is too
large to lay out as text` and the file stays the bytes it is. A file that is not a zip, has no
text part, or whose part is encrypted or not stored or deflated says `the text of this
document cannot be read`. XML that breaks off gives the text it had up to the break.

**The readers.** No new crate. The zip is read by the reader the structure pane has
(`office.rs`: the end-of-central-directory record, the directory, one entry inflated with
`flate2`), and the XML by a tokenizer of our own in `document.rs` — elements, attributes,
text, `CDATA`, the five entities and the numbered ones. It is a flat walk with counters, never
recursion, so XML nested a million deep costs a million steps and no stack; a `DOCTYPE` is
passed over and an entity a document declares is never expanded. UTF-16 is read by its byte
order mark. Being crate-free, the view is in the compact build too.

**Where the bytes come from** is not this view's business: it reads the viewer's source, so a
document inside an archive or on a server is laid out like one on the disk.

**Not built** (in the backlog): the address
of a hyperlink; formats inherited from named styles; `.doc`, `.rtf` and flat ODF (`.fodt`);
the quick view, which lays out no Markdown either.

### 1.17 Playlists: the list, laid out

A playlist — `.m3u`, `.m3u8`, `.pls`, by its name — is text whose order suits a player and
not a reader. `F3` shows it as a numbered list, by the mechanism of §1.16: the list is
written as Markdown (`playlist.rs`), the file is put aside, and the viewer reads the list in
its laid-out mode. So every key is a document's — `F2` and `Shift+F2` back to the text,
`Shift+F4` to the hex of the file, the list in `F4`'s cycle, `F7` searching what is on
screen — and *Interface → Markdown laid out to be read* is the setting that decides what
`F3` opens it as. It is read-only: nothing is played and nothing is written.

**An entry** is its number, then the title in bold and the length in brackets, then on a
line of its own the path or address exactly as written; an entry with no title is its path
on the first line. Every character Markdown would read as a mark is escaped, so a title is
never a link or emphasis.

| | M3U / M3U8 | PLS |
| --- | --- | --- |
| The entry | a line that does not start with `#` | `FileN=` |
| Title | `#EXTINF:<seconds>[ attributes],<title>` on the line before; the comma is the first outside quotes | `TitleN=` |
| Length | the seconds of `#EXTINF`, a fraction rounded; zero or less is none | `LengthN=`, `-1` is none |
| Name of the list | `#PLAYLIST:`, shown as a heading | — |

Keys and directives are read in any case, a PLS's entries in the order of their numbers, and
a file that opens with `[playlist]` is a PLS whatever its name. A length is `m:ss`, and
`h:mm:ss` from an hour up. An `.m3u8` is UTF-8; the other two are read in the code page the
viewer detected. Any other `#` line is passed over.

**What is missing.** An entry that is not an address (`scheme://`) is looked for as a file:
as written when absolute, from the playlist's folder otherwise, and off Windows once more
with `\` taken as the separator. One that is not there gets `✗` before its path, and the
status line says `playlist: N entries, M not found (marked ✗)` when the list opens. The
folder is given by whoever opens the viewer, and only when the playlist is a file on this
disk: a copy fetched from a server or taken out of an archive has no folder, and nothing is
marked. The look is a `stat` per entry, made once when the list is laid out.

**Limits.** One megabyte; past it the status line says the document is too large and the
file stays text. A playlist with no entry is not laid out at all.

### 1.18 A QR code of the text (`Ctrl+Alt+Q`)

A way to get a line of text from this screen to a telephone that shares nothing with it but
a camera. `viewer.qr` and `editor.qr`, both on `Ctrl+Alt+Q` — the panels' `Ctrl+Alt+Q` is
another command — and `editor.qr` also a row of the editor's list (§2.2q).

**What is encoded.** In the editor the marked block, stream or column; with none, the whole
text as it stands. In the viewer the marked rows of a table, as `Ctrl+C` copies them (§1.11);
otherwise the whole of what the viewer is reading, decoded in its code page — for a laid-out
document that is its text. A whole file loses the line breaks at its end; a block is taken
as marked. The text is encoded as UTF-8 in one byte segment, at error correction L, in the
smallest version that holds it: at most 2 953 bytes, version 40. An empty text has no code.

**The drawing.** Half blocks — `▀`, `▄`, `█` and a space — so that one row of text is two
rows of modules and the modules come out square; black on white, set as colours and not
taken from the theme, because a reader wants the contrast the standard assumes; the
standard's quiet zone of four modules on every side; centred in the screen above the key
bar, over the viewer or the editor, which waits underneath as under a prompt. A version `v`
symbol takes `4v + 25` columns and half as many rows, rounded up: 29 × 15 for version 1,
185 × 93 for version 40. Any key closes it and is not passed on.

**What is not drawn.** A text over 2 953 bytes — `too long for a QR code: N bytes, at most
2953` — and a code larger than the text area of the window — `the QR code needs C×R cells`
— are said on the status line, and nothing is drawn cut: half a code reads as nothing.

**The encoder** is the `qrcodegen` crate, the reference implementation, MIT and without
dependencies; `fcmd-view/src/qr.rs` asks it for the modules and draws them. Its tests read a
version 1 symbol back — mask off, the zigzag, the byte segment — and check the finders, the
timing lines and the format bits of larger ones.

### 1.19 Windows shortcuts: what they say

A `.lnk` is laid out as a table of what it says, by the means a playlist is (§1.17): Markdown
made from it, the file put aside, `F2`/`Shift+F2` back to the bytes. Feature `shortcuts` of
`fcmd-view`, which the compact build leaves out; `fcmd-view/src/shortcut.rs`, no crate.

**What is read** (MS-SHLLINK): the header — its size `0x4C` and the class
`00021401-0000-0000-C000-000000000046` are what make a file one, and a file that fails either
stays bytes — with the flags, the target's attributes, size and last write, the icon index,
the show command and the hot key; *LinkInfo*, the local base path (the Unicode one when
present) joined to the common suffix, or the share's name joined to it, and the volume's kind,
serial and label; the counted strings — comment, relative path, working directory,
arguments, icon location — in UTF-16 or the ANSI page, which a shortcut does not name and is
read as Windows-1252; and among the extra data the environment block, the target with its
`%variables%` as written. With no *LinkInfo* the target is that block, or else the shell's
item list read as far as it is a path: a drive item, then file entries by the long name of
their `BEEF0004` block, or the short one when the long one cannot be told.

**Limits.** The first 256 KiB are read; every offset is checked against them, and a file cut
anywhere reads what it has.

**`Enter`** on a local `.lnk` whose target is a folder that exists goes into it (Total
Commander's behaviour); any other shortcut opens as before.

### 1.11 Table mode: the tabular formats

A commander opens a `.csv`, a `.jsonl` and a `.dbf` every day, and all three read as what they
are not: a wall of commas, a wall of braces, a wall of hex. What they want is one mode, not
three viewers — the screen is the same in every case (a header, columns, a cursor on a row),
and what differs between the formats is only how a record is read out of the bytes.

So: a `Table` mode beside `text`, `dump`, `hex`, `disasm` and `markdown`, and behind it a
reader trait that answers three questions and nothing else — what the columns are called, what
a column holds, and what is in the rows from *n* to *n + k*. The viewer keeps what it already
has: `F7` searches, `Alt+F8` goes to a row, `+`/`-` step to the next file, the chrome keys take
a row back, and `F2`/`Shift+F4` leave the mode for the source, because the source is sometimes
the thing one came to look at.

**Spreadsheets** (feature `sheets` of `fcmd-view`, out of the compact build): `.xlsx`, `.xlsm`,
`.xltx`, `.xltm`, `.ods` and `.ots` open in this mode by name, a sheet at a time —
`viewer.table.sheet.next`/`.prev` on `Ctrl+PgDn`/`Ctrl+PgUp`, round at the ends, the status
line naming the sheet (`sheet 2/3 Name`). XLSX: `xl/workbook.xml` lists the sheets and their
relationship ids, `xl/_rels/workbook.xml.rels` where each is; the shared strings are the text
of every run of an `si` (phonetic runs left out); `xl/styles.xml`'s `cellXfs` say what a number
is drawn as — the built-in dates and times (14–22, 27–36, 45–47, 50–58), percentages (9, 10),
and a workbook's own codes by their letters outside quotes and brackets — with `date1904`
honoured and Lotus's 29 February 1900 counted; every other number as *General*, fifteen
significant digits. A formula's saved value is the cell; nothing is evaluated. ODS: the
`table:table` of `content.xml`, each cell its `text:p` text as displayed, a comment left out;
`number-rows-repeated` and `number-columns-repeated` are written out only when the run has
something in it, so the million empty rows an ODS ends with are a count. A sheet is read a
**page** of 100 000 rows at a time (`document::SHEET_ROWS`, issue #113): its XML is inflated
and walked a piece at a time from the start — never held whole, so the 16 MiB `XML_LIMIT`
of the other parts does not apply to it, only a 4 GiB bound against a zip bomb — the rows
before the page passed over and the walk stopped at the first row after it. Moving past
either end of a page reads the next one or the one before, `End` the last (the height an
`.xlsx` gives in `<dimension ref>` takes it there in one read), `Home` the first; the pages
after the first are drawn under the first page's heading, and a mark, a sort or a filter is
of the page it was made on. The status line says `rows 100001–200000 of 250000`. The shared
strings and the styles are read whole within 128 MiB, because any cell may point at any of
them. Up to 1 024 columns, the rest cut and said. The heading is guessed as for delimited text and
`Ctrl+H` turns it round; a column with no heading is called by its letter; a column whose
cells all read as numbers is right-aligned. A workbook that cannot be read says so on the
status line (`viewer-sheet-too-large`, `viewer-sheet-unreadable`) and stays the view it was;
an empty sheet is refused like a file with no table in it.

**Shipped in 0.6.0: the mode, CSV/TSV and JSONL. In 0.7.0: DBF, read a window at a time.** `Shift+F3` in the viewer, and a file whose
name says it is tabular opens that way (`ui.table`, on by default, with the same key as the way
back to the source). **What opens by itself and what the key opens are not the same test**: a
name that says `csv`, `tsv`, `tab`, `jsonl`, `ndjson` or `dbf` opens as a table, because what a
file opens as has to be predictable, while `Shift+F3` will make a table of anything that reads
as one — tab-separated columns in a `.txt` are as common as in a `.tsv`, and a log laid out in
columns has no extension that says so. The key refuses only what has no table in it: a file
whose first bytes are not text, or one that does not come apart into two columns or more. The
same key goes back to the source, so a wrong guess costs one keystroke. The heading and its rule are drawn first and *stay* while the rows scroll
under them, because a table whose heading scrolled away is a wall of numbers again; `←`/`→`
move the window sideways and stop where the last column ends rather than scrolling into empty
space, `Ctrl+←`/`Ctrl+→` jump a whole column (the unit a table has and a wall of text has
not), `Home` and `End` go to the first and last screenful of *rows*, `Ctrl+F3` sorts by the
column the view is on and `Ctrl+F7` filters the rows; the status line says the format, the delimiter that was guessed, the
shape of the table (`rows × columns`) and what was left out. A cell wider than forty columns is
cut with a `…` — one 4 kB cell must not push every other column off the screen — and the
horizontal scroll reads the rest. A search finds what is on the screen, so a value is found in
its cell, as in a laid-out Markdown document.

**Sorting and filtering, and not editing.** `Ctrl+F3` sorts the rows by the column the view is
on — the same column `Ctrl+←`/`Ctrl+→` walks to — ascending, then the other way round, then back
to the order the records are in the file: a sort with no third press is a sort with no way out.
`Ctrl+F7` asks what a row has to hold and keeps only those, and an empty answer gives them all
back. `Ctrl+F3` because that is the key that sorts in the panels; `Ctrl+F7` because `F7` is the
key that looks for something, and this is the other thing one does with what one is looking for.

Both are **an index and nothing else**: one record number per visible row, built from the
records and thrown away to go back. Nothing is written, the records are untouched, and every
row keeps its own offset — so a search, a bookmark and `Alt+F8` still mean the record rather
than its place in the sorted list. A column whose every cell reads as a number sorts as
numbers, so a column of sizes does not put 1000 before 9; anything else sorts as text, with the
same natural comparison the panels sort names with. The status line says what the view is
doing — `↑name`, `↓size`, `/tor` — because a table sorted by a column one cannot see sorted is
a table one mistrusts, and a sort of a file the mode read only the start of says *that* out
loud as well. Both walk every record to read the key out of it, so above `MAX_VIEW` records
(200 000) they refuse and say so rather than reading a million records for a keystroke: a table
that large is one to query rather than to sort in a viewer.

**A cursor, marks and a copy (0.38.0).** `↑`/`↓` move a cursor over the rows and the window
follows it; `Ins` and `Shift+↓`/`Shift+↑` mark the cursor's row and move on, as in a panel, and
`Ctrl+C`/`Ctrl+Ins` put the marked rows — or the cursor's — on the clipboard as tab-separated
text with the heading first, the form a spreadsheet pastes into cells, quoting a cell that holds
a tab, a newline or a quote. Marks are kept by record number, so a sort or a filter does not
move them onto other records, and the copy follows the order on screen.

**The heading is guessed, not assumed (0.38.0).** For delimited text the first record is a
heading unless what is under it says otherwise: per column, where every cell below is a number a
first cell that is one votes for data and one that is not votes for a heading; where the cells
below share one length a first cell of another length votes for a heading; an empty first cell,
or one whose value recurs below, votes for data. No vote either way is a heading, which is what
nearly every export writes. Without one the columns are `#1`, `#2`… and the note says `no
heading`; `Ctrl+H` turns the guess round and reparses. JSON Lines and dBase name their fields
and have nothing to turn. The delimiters guessed are `,` `;` tab `|` and `^`, in that order on
a tie.

**A cell of delimited text or of JSON Lines is not edited**, and that is the decision rather
than a gap: writing one back means rewriting a line, and so every line after it, of a file
whose quoting and delimiter were guessed — and there is nothing honest to write at all for a
file that was read only as far as the limit. `F4` is where such a file is changed. The dBase
table is the one format that is written from this mode (below), because its records are of a
fixed length and one of them can be changed without moving another.

**The text formats are read whole**, up to a limit (`TABLE_LIMIT`, sixteen megabytes), exactly
as the Markdown render is and for the same reason — a column's width cannot be known from the
part of the file on screen. Above the limit the file opens as text, which is the viewer's usual
promise.

**A DBF is not**, and that is the shape the plan above asks for: its header says how many
records there are, how long one is and where they start, so the columns and their widths are
known without reading a single record and row *n* is one multiplication and one read. Nothing
but the window on screen is ever touched, so a two-gigabyte table opens as fast as a log does
and the size limit does not apply to it. One `Records` enum carries the difference — `Read`
for the formats that were parsed up front, `Dbf` for the one that seeks — and everything that
draws asks the table for the cells of a row rather than reaching into a vector.

What the DBF reader does with the field types: `C` is text with the padding off, `N` and `F`
are the numbers as written, `D` is `YYYYMMDD` shown as `YYYY-MM-DD` (and empty where the date
was never set), `L` is `true`/`false`, `I`/`Y`/`B`/`O` are the binary integer, currency and
double, `T` is a Julian day with milliseconds since midnight. The numeric
types sit on the right of their column and everything else on the left, because a column of
numbers is read down its last digit. A **deleted** record is shown rather than skipped — a
table whose deleted rows vanish is one whose row count does not add up, and finding them is
half of why anybody opens a DBF — and the `*` that says so has a **column of its own**, in
front of the fields, rather than being stuck on the first cell: in a column of numbers `*1`
reads as a number nobody can tell from `1`. The status line's `rows × columns` counts the
fields and not that column. The header's language byte picks the text encoding, and the DOS
code pages are read as DOS code pages: a table written in Germany under DOS carries `0x0F`
and is in code page 437, where reading it as Windows-1252 turns `temporäre` into `tempor„re`.
437 is the viewer's own table, the one it has had since it learned to show a DOS text file.
850, 852 and 865 are tables of this program's own as well, 128 entries each (`dbf.rs`), since
`encoding_rs` carries none of them: a table whose header names one is read exactly, and is
therefore written in full (below). 860, 861, 863, Kamenický and Mazovia still fall back to
the Windows table that agrees with them on most of the accented letters, and are read and
not written beyond ASCII. A **memo** field shows what the `.dbt` or `.fpt`
beside the table holds, on one line — a memo is written with newlines in it and a cell has one
line to give. Opening that second file is the *caller's* job, because what a path means — on
disk, inside an archive, on a server — is not the viewer's to decide: the application looks
for `.dbt` then `.fpt`, in either spelling, beside a table on disk. Three formats, each
recognised by what it holds rather than by its name: FoxPro's `.fpt` (block size big-endian
at offset 6, a block opening with its type and length), dBase IV's `.dbt` (block size at 20,
a block opening `FF FF 08 00` and its length), and dBase III's `.dbt` (blocks of 512, the
text running to the first `1A`). Where there is no memo file — a remote table whose bytes
were fetched without it, a `.dbt` that was lost — the cell says `memo:42`, the block number,
which is what there is to say. A picture or an object field says the same: a cell is no place
for either. A header that claims more records than
the file can hold is a truncated table: what is there is read and the status line says `cut`.

**What was learned from LookDBF** (the FAR plugin, BSD-3-Clause, read for its ideas and for
how Visual FoxPro numbers its bits; none of its code is here). All of it reads, and all of it
is the `dbf` feature except the view of the marked rows, which is any table's.

* **Visual FoxPro's nulls and fields of varying length.** The system field `_NullFlags` (type
  `0`, flag `0x01`) is the table's own bookkeeping and is **no column**; it keeps its room in
  the record. Its bits are dealt out in field order, the lowest bit of the first byte first:
  a `V` (varchar) or `Q` (varbinary) field takes one that says *shorter than the width*, the
  length then being the field's last byte; a field with the nullable flag (`0x02`) takes one
  that says *no value*; a field that is both takes two, in that order. A cell with no value
  shows `NULL`; a `V` shows its text, a `Q` its bytes in hex. Without `_NullFlags` nothing
  is null, whatever the fields' flags say.
* **Visual FoxPro's containers are tables.** `.dbc`, `.scx`, `.frx`, `.vcx`, `.mnx`, `.pjx`
  and `.lbx` open in table mode by name, each with its memo file — `.dct`, `.sct`, `.frt`,
  `.vct`, `.mnt`, `.pjt`, `.lbt` — found in either spelling of case, as `.dbt` and `.fpt`
  are.
* **A memo read whole**: `Enter` on a memo cell, or `m` (`viewer.dbf.memo`), shows the
  memo's complete text in place of the table — a derived view like a decompiler's listing
  (§1.6), titled with the field and the record, searched and scrolled as text. `Esc` and
  `Backspace` go back to the table, on the row it was left on; from the table `Esc` leaves
  the viewer as before. Up to 16 MiB of memo is read. A cell that is no text memo, an empty
  one, and one whose file is not beside the table each say so.
* **The structure** of a table is in the structure pane (`Shift+F11`, §1.8): the version,
  the record count, the last update, the header and record lengths and the code page; then
  every field with its type, width and decimals (`N 7.2`), its offset in the record and its
  flags (system, nullable, binary, autoincrement), `_NullFlags` included. A DBF has a
  version byte and no signature, so the pane believes one only when the header fits in the
  file, the field types are ones somebody writes and the widths add up to the record length.
* **Sums**: `Ctrl+F6` (`viewer.dbf.sums`) shows the sum of every numeric column — `N`, `F`,
  `I`, `Y`, `B` — over the marked rows, or over every row of the view when none is marked,
  with the count of rows that held a number beside each. Decimal fields are added as whole
  units of their smallest decimal, so a column of prices adds up to the cent; a `B` is a
  double and is added as one. An empty cell and a `NULL` add nothing and are not counted.
  The records are read on the spot, so the limit of the sort (`MAX_VIEW`, 200 000) applies.
* **The marked rows only**: `Ctrl+F5` (`viewer.table.marked.only`) keeps the view to the
  rows marked when it is pressed, and shows every row again when pressed again. It is an
  index of record numbers like the filter and works with it and with the sort; the status
  line says `marked only`. Marking goes on working inside the view.
* **The code page of a table that names none.** A language byte of zero is what Clipper
  writes. `Ctrl+T` (`viewer.dbf.codepage`) — and `F8` or `Shift+F8`, which in a dBase table
  mean the table's page, the viewer's own having nothing to say about a table read by its
  header — goes to the next of CP437, CP850, CP852, CP865, CP866, CP1250, CP1251, CP1252 and
  then back to the header's silence. The choice holds for that table for the session
  (reopened, it is still read so), is shown on the status line, and from then on what is
  typed into the table is **written in that page exactly**; until a page is chosen such a
  table takes ASCII alone, as before. A header that names its page is not argued with, and
  nothing is written into the header either way.
* **Export**: `Ctrl+F9` (`viewer.dbf.export`) writes the marked rows, or every row of the
  view, in the order the view shows them, to a new file whose name a dialog asks for —
  beside the table unless the name says where. A name that says dBase (`.dbf` and the
  container extensions) makes a **table** of the same structure: the header as it is with
  the new count and date, each record byte for byte with its deletion mark, and — because a
  memo field holds a block number, which a copied record keeps — the memo file copied
  **whole** under the new name, so every number still means what it meant; the status line
  says so. A Visual FoxPro table's link to its database is blanked in the copy. Any other
  name makes **CSV**: UTF-8, the field names first, one line a record, RFC 4180 quoting,
  each cell as the table shows it (a memo on one line) with the deletion mark in the first
  column, as `Ctrl+C` copies it. **A file that is there is never written over**: the name is
  refused when it is typed and again by the worker, which creates its files new, and a
  write that fails takes its half away. The table is only read, so no backup is asked for.

The keys are LookDBF's where those are free: its `F5`, `F6` and `F9` are the viewer's
disassembly, its way to the editor and the menu, so each takes `Ctrl`; its `Ctrl+I` is `Tab`
to a terminal, so the marked records are recalled with `Ctrl+R`.

**A DBF is also the one table that is written** (the author's rules of 25 November 2026;
`fcmd-view/src/dbf_write.rs`, the dialogs in `fcmd/src/dbfedit.rs`). On a local `.dbf` in table
mode: `Ctrl+F4` (`viewer.dbf.edit`) types a new value over the cell — the cursor's record, the
column the view is on, and the first field when the view is on the deletion flag's column —
`Ctrl+N` (`viewer.dbf.append`) appends an empty record and puts the cursor on it, `Ctrl+F8`
(`viewer.dbf.delete`) sets or clears the record's `*`, `Ctrl+D` (`viewer.dbf.delete.marked`)
and `Ctrl+R` (`viewer.dbf.recall.marked`) set or clear it on every marked record, and
`Shift+Del` (`viewer.dbf.pack`) packs. The keys are the panels' with `Ctrl`, as the sort is:
`F4` edits, `F8` deletes, and `Shift+Del` is the delete that cannot be taken back.

* **The backup comes first.** Before the first change to a table in a session a dialog says
  the table is about to be altered and that a backup is wanted, with two buttons, *Back up and
  edit* and *Cancel*. Nothing is written before the answer. The backup is a copy of the table,
  of its memo file and of its index files (below), each beside its original with
  the moment before the extension: `CLIENTI.DBF` → `CLIENTI.20261125-083015.DBF`,
  `CLIENTI.DBT` → `CLIENTI.20261125-083015.DBT`. A name that is taken is an error, never an
  overwrite, and a backup that fails half way removes its own copies; a change whose backup
  failed is not made. The table is then remembered for the session and not asked about again.
* **Indexes are a question, not a refusal** (the author's second rule of 25 November 2026, in place
  of the refusal the first one made). An index belongs to a table when its name **begins
  with the table's stem**, whatever the case, and its extension is `.ntx`, `.cdx`, `.mdx`,
  `.nsx` or `.idx` (and `.dcx`, the index of a Visual FoxPro container): for `pippo.dbf`,
  `PIPPO.CDX`, `pippo1.ntx` and `pippo_nome.ntx` count, and any other index in the folder
  is another table's and is ignored. A copy a backup made — `PIPPO.20261125-083015.CDX` —
  is not an index. Where a table has any, a dialog right after the backup names them and
  says that this program does not update them, so that after the change they must be
  rebuilt (reindexed) by the program they belong to; the buttons are *Go on* and *Cancel*,
  and cancel writes nothing. It is asked once for a table in a session, and applies to
  every way of writing: a cell, a new record, a deletion or recall of one record or of the
  marked ones, `Pack`. The look at the folder is made when the key is pressed, again when
  the question is answered, and again by the worker at the moment of the write
  (`check_indexes`): an index that was not among the ones agreed to — one that arrived
  while the question stood, or after it — stops the write and the question is asked again
  with it named. The index files themselves are never opened.
* **A value is written exactly or not at all.** `C`: the bytes of the text in the table's code
  page, padded with spaces, refused when longer than the field (never cut) or when a character
  has no byte in that page (never a `?`). Only a page the reader holds exactly is written in
  full — 437, 850, 852, 865, 866 and the Windows pages: where the language byte names none
  (Clipper writes zero) and no page has been chosen for the table (above), or names a DOS page
  read through its Windows cousin (860, 861, 863, …), ASCII alone is accepted, because the
  approximation that is good enough to read would put an accented letter on another byte
  than the table's own programs expect. A value written into a field that held `NULL` clears
  its bit in `_NullFlags`: it is a value now. `N`/`F`: an optional sign, digits, an optional point; right-aligned,
  with exactly the field's decimals; refused when it is not a number, when it has more
  significant decimals than the field (never rounded) or when it does not fit the width.
  `D`: `YYYY-MM-DD` as shown, or the eight digits, and a real day; stored `YYYYMMDD`. `L`:
  `true`/`false` (`T`, `F`, `Y`, `N`), stored `T`/`F`. Empty is spaces in every one. `M` and
  the binary types are read-only for now and say so before any dialog opens.
* **Every write leaves the header true**: the record count in bytes 4–7, the last-update date
  in bytes 1–3 (the year counted from 1900, as dBase III, Clipper and Harbour write it), and
  the `1A` after the last record, which is put there when the file ends without it. An
  appended record is written where the `1A` was, with the `1A` after it, and the count last,
  so a write cut short leaves the table saying what it said. Its text fields are spaces and
  its binary ones zeros; `_NullFlags` is zeros too, but for the bit of each `V` or `Q` field,
  which is empty by being zero long.
* **The marked records in one go.** `Ctrl+D` deletes and `Ctrl+R` recalls every marked
  record the view is showing, behind one question that says how many; they are written in
  one opening of the table, all or none — a number that is no record stops it before the
  first flag — and the status line says how many actually changed.
* **The original changes only by those record writes.** `Pack` counts the deleted records
  first and asks, saying how many; then the header and the records that stay go to a new file
  beside the table (`<name>.fcmd-pack`), which is synced and renamed over the original. A
  failure before the rename removes the new file and leaves the table untouched; a file
  already at that name is a `Pack` that did not finish, and is a refusal rather than something
  to overwrite. The memo file is not touched.
* **The table is open for writing only for the moment of a write.** Each change is a request
  to a worker that opens the file read-write, checks it and closes it; when it cannot be
  opened the message says that another program may be using it. The header on disk is compared
  with the one on screen first — a different field list is a refusal — and a file shorter than
  its header claims is not written; one with data after its last counted record is not
  appended to. A Visual FoxPro table with an autoincrement field is not appended to.
* **Local files only**: a table inside an archive or fetched from a server is a temporary
  copy, and the keys say so.

Not yet: writing memo fields, the binary field types and the fields of varying length;
keeping an index up to date rather than leaving it to be rebuilt; setting a field to `NULL`;
importing; and the structure editor (`docs/BACKLOG.md`).

All of dBase — the reader and the writer — is the `dbf` feature of `fcmd-view` and of `fcmd`,
in the default build and left out of the compact one (`--no-default-features`), where a `.dbf`
opens as bytes and these keys say that dBase tables are not in the build.

**The readers, in the order they are worth building.**

| Reader | What it is | The hard part |
| --- | --- | --- |
| CSV / TSV | delimiter-separated text, RFC 4180 quoting | guessing the delimiter (`,`, `;`, tab, `|`) from the first kilobytes and *saying* which was guessed; a quoted field may hold the delimiter and a newline, so a row is not a line |
| JSONL / NDJSON | one JSON object per line | the columns are the union of the keys of the first *N* records, in first-seen order, and a record that has a key the header does not shows it in an overflow column rather than being silently cut |
| DBF | dBase III/IV and FoxPro: a typed header, then fixed-length records | **Shipped in 0.7.0**, windowed: the field types, the deleted-record flag (shown, not skipped), the header's code page. The memo files beside it (`.dbt`, `.fpt`) followed in 0.7.2 — all three formats, each recognised by what it holds. Written a record at a time, behind a backup, and past its indexes only when told to go on (above). Visual FoxPro's nulls, varying fields and containers, the DOS pages 850/852/865, sums, export and the rest of what LookDBF taught: 0.48 |

**Reading a window, not a file**, wherever the format allows it — which is the promise the
viewer makes everywhere else. DBF is the best case: a fixed record length and a count in the
header mean row *n* is one seek, so a two-gigabyte table opens as fast as a log does. JSONL is
nearly as good: a line index is built as one scrolls and kept, so going to the end is a seek
and a scan rather than a parse of everything before it. CSV is the exception and it is the
Markdown exception again — columns cannot be laid out from the part of the file on screen — so
the widths are decided from a sample (the first *N* kilobytes, configurable) and the status
line says the widths are a sample rather than a measurement. A row wider than the sample
suggested is not re-laid out: it is marked, because a table whose columns moved while one
scrolled would be worse than one that admits its guess.

**What this mode is not.** It is not a query tool and not a spreadsheet: no editing, no
sorting, no filtering in the first version — those are the obvious next asks and each wants an
answer about writing the file back, which a viewer does not have. Parquet and SQLite stay out
too, and for a stated reason rather than an oversight: Parquet means a columnar stack (arrow)
that is larger than this whole program, and SQLite is a different shape of question — several
tables and a query language — which belongs to a plugin with its own panel.

### 1.7 Preview pipeline

```toml
[[preview]]
match = "*.png,*.jpg,*.webp,*.gif"
kind  = "image"           # built-in: image | markdown | archive | media | json | csv | hexdump
[[preview]]
match = "*.pdf"
cmd   = "pdftoppm -png -r 72 -f {page} -l {page} {file} -"
kind  = "image-stream"
timeout = "2s"
[[preview]]
match = "*.odt"
cmd   = "odt2txt {file}"
kind  = "text"
```

Rules: every preview runs in a task with a timeout and a memory cap; failures degrade to text
or hex, never block; results are cached by (path, size, mtime, geometry). Quick-view panel uses
the same pipeline at lower priority. The block-character renderer this promised is built and is
§1.14 — it is not a preview rule but a view of its own, because a picture one opened with `F3`
is the file and not a preview of it. The kitty, iTerm2 and sixel protocols are §1.14a, and a
video's frames §1.15.

## 2. Editor (`F4`)

**Implemented today** (M1, `fcmd-edit`): open and save with the encoding, EOL, BOM and
final-newline of the original preserved (`Eol::detect`, UTF-8/UTF-16LE/BE/CP1252/CP437);
`Shift+F4` for a new file; atomic save through `name.fcmd-tmp` + rename with the permissions
carried over; save-as; reload; refusal to overwrite a file that changed on disk without a
confirmation, which also offers to reload it or to see what changed (§2.2j); read-only files
opened and marked as such. Editing: insert, newline with
auto-indent, backspace, delete, delete to end of line, delete word left, tab expansion, indent
and outdent, delete / duplicate / move line, undo and redo grouped per command and per burst
of typing with a depth that is a setting (§2.2g), stream blocks
(`Shift+arrows`) and **column blocks** (`Alt+Shift+arrows`) with copy / cut / paste (a column
paste pads short lines), select all, search and replace as text or as a regular expression,
with whole words, capture references, *preserve style* and a list of every matching line
(§2.2h), go to line or `line:col`, bookmarks 0–9, smart home, and horizontal scrolling with tabs and wide
characters counted in display columns. Since 0.31.0, `Alt+B` to the matching bracket, `Alt+J`
to join the next line, `Alt+Shift+S` to sort the block's lines, `Alt+Shift+U` to drop the
ones that repeat an earlier line (the first of each stays where it is, so the block need not be
sorted), `Alt+Shift+R` to reverse them and `Alt+Shift+N` to number them from 1, right-aligned
to the widest, and `Alt+Shift+T` (or `editor.trim_trailing` at every save) to take trailing
blanks off — each one undo step. A stream block that ends at column 0 of a line does not
include that line. Since 0.41.0, `Shift+F8` converts the end of line, the byte order mark and
the code page (§2.2i).
**Still to come**: the rope (today's buffer is a `Vec<String>` of lines — enough for the
256 MiB open limit and far simpler to keep correct; it will be swapped for a rope when
streaming edits of larger files land), persistent-block mode, multi-caret, replace inside a
block only, macros, the buffer list (§2.3) and the external editor (§2.4).

### 2.1 Buffer

- Rope (`ropey`-style) with line index, undo tree, and a dirty-region tracker for rendering.
- Opens files up to the configured limit (default 256 MiB) fully; above it, read-only "huge
  file" mode with chunked editing refused and an explanation.
- Encoding on open = viewer's detection; on save: keep original encoding and EOL by default
  (FAR's `KeepEditorEOL`), with explicit conversion commands (§2.2i). BOM preserved unless
  changed.
- Atomic save: write `name.fcmd-tmp` in the same directory, copy permissions/owner where
  possible, fsync, rename. Option for in-place save for special files (`/proc`, sockets,
  hardlink-sensitive paths).
- External-change detection: if the file changed on disk while open, a save offers
  overwrite / reload / diff / cancel (§2.2j). Keeping the buffer is *Cancel*, and save-as is
  `Shift+F2` from there rather than a fifth button.

### 2.2 Editing model

| Area | Behaviour |
| --- | --- |
| Blocks | stream blocks (`Shift+arrows`) **and column blocks** (`Alt+Shift+arrows`) with the FAR semantics: typing replaces the block optionally, `Alt+I`/`Alt+U` indent/outdent, persistent-block mode copies/moves a block to the cursor (`Ctrl+Shift+P`/`Ctrl+Shift+M`) |
| Multi-caret | derived from a column block or `Ctrl+D`-style "add next occurrence" (M3) |
| Undo | grouped by typing burst and by command; configurable depth; redo; undo survives save — §2.2g, which also says why the burst is bounded by what was done and not by a 300 ms clock |
| Clipboard | the system clipboard through the terminal (`OSC 52`, SPEC 06 §11) — a block copied or cut goes on it as well as on the editor's own, which is what `Ctrl+V` pastes from, because what the terminal holds cannot be read back; still owed: a ring of the last 10 blocks |
| Indentation | detect per file (spaces vs tabs, width), auto-indent, smart home, trailing-space trim on save (opt-in), `.editorconfig` support |
| Lines | duplicate, delete, move up/down, join, sort selected lines, unique, reverse, number |
| Search/replace | shared engine with the viewer, plus **replace with capture groups**, count, a list of every match, and "preserve style" (the capitals of the replaced token — FAR's feature, re-implemented from the described behaviour) — §2.2h. Still owed: replace-in-selection, and the separator half of preserve style (`foo_bar` → `foo-bar` conventions) |
| Bookmarks | 0..9 per file, persisted in `history/editor.toml` along with the cursor position |
| Syntax | shipped — see §2.5. Bracket matching and a rainbow option are still to come |
| Big edits | search/replace across a whole file streams through the rope without materialising copies |
| Macros | record/play keystroke macros, scoped to the editor, saved by name |

### 2.2c `.editorconfig`

The `.editorconfig` files from the file's folder up to the first with `root = true` are read
when a local file opens in the editor (`fcmd-edit::editorconfig`), the nearer file and the
later section winning, with the format's globs (`*`, `**`, `?`, `[…]`, `{a,b}`, `{1..3}`).
What they say wins over the settings for that file only:

* `indent_style` — spaces or tabs for what `Tab` types; `indent_size` / `tab_width` — the width.
* `trim_trailing_whitespace` — over `editor.trim_trailing`, at every save.
* `end_of_line` and `insert_final_newline` — for a new or empty file only. An existing file
  keeps the endings it has, so opening one never turns into a change to every line.
* `charset` is not applied: the code page is detected from the bytes (§2.1), and a file whose
  bytes disagree with its `.editorconfig` is shown as it is.

### 2.2d Completing a word, and the character list

* `Alt+/` (`editor.complete`): the word before the cursor — letters, digits, `_` — finished with
  a longer word of the buffer that starts with it, the nearest line first (this one, then one
  above, one below, outwards), each word once. Pressed again with the cursor where the last one
  left it, the next candidate replaces it; after the last, the prefix as typed comes back. One
  undo step each. No dictionary: the file is the vocabulary.
* `Alt+Shift+C` (`editor.charmap`): a list over the editor of Latin-1, punctuation, currencies,
  arrows, mathematics, box drawing and blocks, geometric shapes and Greek, each row the
  character and its `U+` code, filtered by typing either. `Enter` inserts at the cursor.

### 2.2e Taking out lines by pattern

`Alt+Shift+D` (`editor.delete_matching`): a regular expression, and every line of the block —
or of the file, with no block — that matches it goes; a leading `!` inverts it, keeping only
the matching lines (vim's `:g/re/d` and `:v/re/d`, FAR's issue #10). One undo step; a file
left with nothing is one empty line; the status line says how many went.

### 2.2f Replacements kept and recent

`Alt+Shift+F7` (`editor.replace.templates`, FAR's issue #282) lists the replacements kept by
name — `[[editor.replace]]` blocks with `name`, `find` and `with` — and then the last thirty
pairs `Ctrl+F7` ran, newest first, kept with the dialogs' field histories in the state file.
`Enter` runs one on the file as `Ctrl+F7` would; `Ins` on any row asks for a name and writes it
into the settings; `Del` on a kept one removes it.

### 2.2g Undo: bursts, commands and the depth

One `Ctrl+Z` takes back one *step*, and a step is one of two things.

- **A command**: everything one command changed, however many edits it is made of — a
  replace-all, a pasted column block, a sorted block, a deleted line.
- **A burst**: keys of one kind pressed one after the other. There are three kinds — a
  character typed (`Tab` and a `Ctrl+Q` literal included), `Backspace`, and `Del` — and a key
  joins the burst before it only when it is of the same kind *and* the cursor is exactly where
  that burst left it. So a word typed is one step; typing and then rubbing out are two;
  `Backspace` and then `Del` are two.

Anything else ends a burst: any cursor movement (even away and back), `Enter`, any command,
a search that moves the cursor, an undo or a redo, and typing over a block (the block's
removal is a step of its own). FAR groups the same way.

SPEC drafts said "300 ms": a pause ending a burst. It is not implemented, on purpose. The
event loop is input-driven and keeps no timer (see `AGENTS.md`), a clock would make undo
depend on how fast one types, and the boundaries above already fall where a pause usually
does. A burst is therefore bounded by what was done, never by when.

The mechanism lives in `fcmd-edit`: the editor decides whether a key *may* continue a burst
(its kind and the cursor), the buffer decides whether the burst is still there to continue —
any edit recorded outside a burst's own key closes it, so a command can never be folded into
the typing before it. Redo puts the cursor where the last key of the burst left it. Text
typed after an undo empties the redo list as soon as it is a step.

`editor.undo_depth` (default 1000, 1 to 100 000) is how many steps a buffer keeps; the oldest
are forgotten first. It is read when a file is opened and survives a reload from disk. Undo
survives a save.

### 2.2h Search and replace in the editor

`F7` (`editor.search`) is the viewer's dialog (§1.4) with a third button, **All matches**;
`Ctrl+F7` / `F8` (`editor.replace`) is a dialog of its own: *Search for*, *Replace with*,
*As* (text or regular expression), *Case sensitive*, *Whole words only*, *Preserve style*,
and the buttons **Replace all**, **Replace next**, **Cancel**. Both open on what was last
looked for and how; the how is kept per open file. A search works line by line: no hit spans
two lines.

- **Whole words**: a hit counts only if the character right before it and the one right after
  it are not word characters (a letter or digit of any script, or `_`). It is decided on the
  hit's neighbours, not by wrapping the pattern in `\b…\b`, which would demand a word
  character at each end of the hit and so never find `++` or `-x`. A hit refused for its
  neighbours is retried one character further on, so an overlapping one that stands alone is
  not lost.
- **Capture references**: when the search is a regular expression the replacement is expanded
  with the `regex` crate's syntax — `$1`, `${1}`, `${name}`, `$$` for a dollar; a reference to
  a group that does not exist is empty. In a plain search the replacement is literal, dollars
  included.
- **Preserve style** (plain searches only): the replacement takes the capitals of what it
  replaces. All lower case → lower-cased; all upper case (two letters or more) → upper-cased;
  first cased letter a capital and the rest lower, which includes a single capital letter →
  the replacement's first letter capitalised and the rest as typed; any other shape → as
  typed. FAR's own rule also carries separators over (`foo_bar` ↔ `foo-bar` ↔ `fooBar`);
  that half is not implemented.
- **Replace all** is one undo step and reports the count. **Replace next** replaces the hit
  that is selected — or finds the next one first — as one undo step, and leaves the following
  hit selected. A block marked by hand is replaced as such, with the text as typed.
- **All matches** opens a list with one row per matching line — the line number, right-aligned,
  and the line — on the first hit at or below the cursor. The list filters as every list
  does; `Enter` selects that line's first hit as a search would, so `Shift+F7` / `Alt+F7`
  continue from it; `Esc` returns to the editor untouched. No hit at all is the same
  "not found" message as a failed search.
- An empty match (`^`, `$`, `x*`) can be replaced; it is not offered again right after a
  non-empty hit, the rule the regex engine itself iterates by.

The replacements of §2.2f run with the options the dialog was last set to.

### 2.2n Search as you type, and the word under the cursor

**`editor.search.incremental` (`Ctrl+S`)** asks for the text in a prompt drawn across the
last three rows of the editor's text rather than in the middle of the screen, and searches at
every key. What the editor was showing when the key was pressed — cursor, block, window, and
the last search — is kept (`EditorIsearch`).

- Each change to the text restores that state and runs `Editor::find` forwards from it, so a
  longer text narrows the hit and a shorter one goes back to the hit the shorter text had;
  the keys never walk the cursor down the file. A hit *at* the starting cursor counts. An
  empty text is the starting state.
- `↓` or `Ctrl+S` runs the same search on from the current hit, `↑` backwards from it; both
  wrap, as `Shift+F7` and `Alt+F7` do.
- The search is made with the mode, case and whole-words flags the `F7` dialog last set. A
  text that is not found, or a pattern that does not compile yet, is said on the status line
  as an error, with the cursor back at the starting state.
- After every step the hit is scrolled into the rows above the prompt.
- `Enter` closes the prompt and leaves the cursor on the hit, marked, with the text as the
  last search, so `Shift+F7` continues from there. `Enter` on an empty text changes nothing,
  the last search included. `Esc` restores everything that was kept.

**`editor.word.next` / `editor.word.prev` (`Ctrl+F3` / `Ctrl+Shift+F3`)** go to the next and
the previous occurrence of the word under the cursor — the run of letters, digits and
underscores the cursor is on or stands right after (`Editor::word_at_cursor`). The word is
matched exactly as written and only where it stands alone (the *whole words* rule of §2.2h),
whatever the dialog's flags are, and the last search is not touched. The search wraps; the
hit is selected like any other. A word with no other occurrence, and a cursor on no word, are
each said on the status line and move nothing.

### 2.2i Conversions: end of line, byte order mark, code page (`Shift+F8`)

A save writes what was read (§2.1). `Shift+F8` (`editor.convert`) is the one place that
changes it: a list of three groups separated by rules — *End of line* LF / CRLF / CR, *Byte
order mark* written / not written, and one row per code page, favourites first, in the order
of §1.12 — with the row that describes the file now marked in each group and the cursor on the
first of them. The list filters as every list does. `Enter` converts and returns to the
editor; `Esc` returns with nothing changed.

- **A conversion is an edit that touches no line.** It changes what the next save writes,
  marks the buffer modified, and is one undo step of its own — never joined to the typing
  before or after it — recorded with the whole of how the file was written before, so `Ctrl+Z`
  gives back end of line, mark and page together. Nothing is written until `F2`. A read-only
  buffer refuses it like any other edit; a row that is already true says so and records
  nothing.
- **End of line**: every line gets the chosen terminator. A file with mixed endings has no
  row marked, and any of the three is a change — including the majority one, which the status
  line was already showing.
- **Byte order mark**: only UTF-8, UTF-16LE and UTF-16BE have one; asking for it in any other
  page is refused with a message.
- **Code page**: the text in memory is Unicode and is not touched; the page is what it is
  encoded in at the next save. A page that cannot hold every character of the text
  (`Codepage::can_encode`) is refused and nothing changes — the save never writes a `?` for a
  character it could not encode. The mark follows the page: UTF-16 gets one, UTF-8 keeps what
  it had, any other page loses it.
- The editor's status line names the result: `LF`/`CRLF`/`CR`, the page, and ` BOM` when a
  mark is written.

This is not the viewer's `Shift+F8` (§1.12), which decodes the same bytes as another page.
That one is here too, behind a row of its own between the mark and the pages, *Read the file
again in another code page…*: it opens a second list of the pages, the one the file was read
in marked, and `Enter` reads the file from the disk again in the page chosen
(`Editor::reload_in`). A byte order mark stays a mark only when it is the chosen page's;
otherwise its bytes are text. It is not an edit: no undo step, the file not modified, the
cursor kept where it was and the undo history gone with the text it belonged to. A file with
unsaved changes is refused — the changes would go with it — and the status line says to save
them or take them back first.

### 2.2j A file changed underneath

The editor remembers the modification time of the file it opened or last wrote. `F2` on a
modified buffer whose file now has another time does not write: it asks *Changed on disk*,
with four buttons in this order — **Overwrite**, **Reload**, **What changed**, **Cancel** —
the first lit. `←`/`→`/`Tab`/`Shift+Tab` go round them, `Enter` takes the lit one, `Y` is
*Overwrite*, and `Esc`, `N` or `F10` is *Cancel*.

- **Overwrite** saves over the file as it is now.
- **Reload** is `editor.reload` (`Ctrl+R`): the file is read again, the unsaved edits and the
  undo history go, the cursor stays where it was if that line still exists.
- **What changed** opens the diff screen of §3 on two texts: on the left the file on disk,
  read as a reload would read it (BOM, detection, §1.11) and titled `name · on disk`; on the
  right the buffer as it stands, unsaved edits included, titled `name · in the editor`. Line
  endings are compared or ignored as the comparison dialog was last told, and `E` toggles it.
  The screen only shows: `F5` (merge), `F2` (write) and `F12` (screens) are refused with a
  message, since a merge would have to change either the buffer behind its undo history or a
  file somebody else has just written. `Esc`, `F10` or `F3` closes it and **asks the same
  question again**, on its first button. Either side larger than the diff's limit (§3), or a
  file that can no longer be read, says so and leaves the question open.
- **Cancel** returns to the editor with the buffer untouched and still modified.

A fetched copy of a remote file (SPEC 04) asks its own question when the server's
copy changed; that one still has two buttons.

### 2.2k Line numbers (`Alt+N`)

`editor.line.numbers` numbers the lines in a gutter on the left of the text and takes the
numbers away again; the key is mcedit's, FAR's editor having no such thing. It belongs to the
editor in front (`Editor::line_numbers`), and `editor.line_numbers` in the settings — a row of
the editor settings dialog, SPEC 10 §3.6 — is what every file opens with.

The gutter is as wide as the number of the buffer's last line and never narrower than three
digits, plus one blank cell (`Editor::gutter_width`), so the text does not step sideways when
a file grows past its ninth line. The numbers are right-aligned and drawn in `syntax.guide`
on `editor.bg` — the margin's colour, the one the block guides are drawn in. Everything else
the editor draws is moved right by the gutter's width and given what is left of the window:
the text, the syntax colours, the block guides, the marked block and the cursor. The
horizontal scroll moves the text and leaves the numbers; the mouse's text area begins after
the gutter, so a click on a number does nothing. A window with fewer than eight columns left
for the text shows the text and no numbers. The editor does not wrap lines, so a row is
always a line and every row has its number.

### 2.2l A block through a command; a file or an output read in; a block written out

Four commands, which mcedit has under keys of its own and FAR leaves to plugins. They sit on
`Alt+Shift` with the other block commands.

**`editor.block.pipe` (`Alt+Shift+P`)** asks for a command line and runs it with the marked
stream block on its standard input; what it prints on standard output replaces the block and
stays marked. With no block — or an empty one — the whole buffer is the input and is what is
replaced, and the prompt's title says which of the two it is. A column block is refused
before the prompt, because a rewritten text has no column to go back into.

- The text is handed over with `\n` between lines whatever the file's end of line, in UTF-8
  whatever its code page, and with a newline after the last line whether or not the block
  ends with one — a filter reads lines. The answer has its `\r\n` turned into `\n`, and the
  newline after its last line is taken off again when the input had none
  (`fcmd_edit::editor::settle_output`), so a block that ends in the middle of a line still
  does afterwards.
- The command is a `Request::EditorPipe`, run on the worker pool through the shell the command
  line uses (`run_pipe`), in the folder of the file being edited — the active panel's when
  the buffer has no local file. Standard output and standard error are read apart: only the
  first is the answer, and the second is the reason given when the command fails. The editor
  is not blocked while it runs.
- **Failure replaces nothing.** A command that cannot be started, ends with a status other
  than zero, is ended by a signal, or prints more than 64 MiB comes back as an error
  (`Event::EditorPiped` with `Err`), shown on the status line with what the command said,
  and none of its output reaches the buffer.
- **A stale answer replaces nothing.** The input is kept with the request; when the answer
  comes, it is put in only if the editor still has the same file open and
  `Editor::filter_input` still gives that very text. Otherwise the status line says the text
  changed and the answer is dropped. An editor parked under a dialog still takes its answer.
- The replacement is **one undo step** (`Editor::filter_replace`); after a whole-file filter
  the cursor stays on the line it was on, clamped to the new text.

**`editor.insert.output` (`Alt+Shift+O`)** runs a command the same way with nothing on its
standard input and inserts its output at the cursor (`Editor::insert_at_cursor`), without the
newline that ends its last line, as one undo step. A marked block is unmarked and not typed
over. A command that prints nothing inserts nothing and says so.

**`editor.insert.file` (`Alt+Shift+I`)** asks for a path — relative to the active panel's
folder, `~` expanded — and inserts that file at the cursor, decoded as `F4` would decode it
(`Buffer::open`: its own code page, byte order mark and line endings) and with its final
newline if it has one. A file that cannot be read, is over the editor's open limit or is not
on this machine is an error and inserts nothing.

**`editor.block.write` (`Alt+Shift+W`)** asks for a path and writes the marked block there
(`Editor::block_bytes`): the buffer's end of line and code page, no byte order mark. A column
block is written as its rows. With nothing marked it says so and does not ask. An existing
file is replaced, as save-as replaces one; the path of the file being edited is refused.

Reading a file in and writing a block out are done where the key is handled, as the editor's
own save is: both are one local file.

### 2.2m The case of a block (`Alt+C`)

`editor.case` opens a list of four — upper, lower, title, toggle — and `Enter` applies the
row under the cursor; `editor.case.upper`, `.lower`, `.title` and `.toggle` are the same four
as commands without the list, unbound. FAR ships this as the `editcase` plugin.

What is changed is the marked stream block; every line's piece of a column block; or, with
nothing marked, the word the cursor is on or stands right after (letters, digits and the
underscore, as for *whole words*). Neither a block nor a word is said on the status line and
changes nothing. One undo step in every case, and nothing is recorded when the text comes out
the same. A stream block stays marked on the new text, and the cursor stays where it was
when the length has not changed.

The mappings are Unicode's (`Case::apply`): `é` → `É`, `ß` → `SS`, and what has no case is
left as it is. Title case puts a capital on the first letter or digit after anything that is
neither, and small letters after it; an apostrophe inside a word does not start another
(`don't` → `Don't`). Toggle swaps each letter that has a case.

### 2.2o A paragraph to a width (`Alt+P`)

`editor.reflow` asks for a width in columns — 8 to 1000; an empty answer is the width last
used in this session, 72 to begin with, and the prompt's title names it — and lays out again
(`Editor::reflow`) the paragraph the cursor is in: the lines around it up to the nearest
blank line each way. With a block marked it is every paragraph among the block's lines, the
blank lines between them kept. mcedit's *format paragraph*; FAR leaves it to `align`.

The words of a paragraph, split at whitespace, are joined with one space and filled greedily
into lines no wider than the width, counted in display columns with the indent's tabs
expanded. Every line gets the leading whitespace of the paragraph's first line. A word wider
than what is left has a line to itself and is never cut. One undo step, nothing recorded when
the text comes out the same; the block is unmarked and the cursor goes to the paragraph's
first line. On a blank line with no block there is nothing to lay out, and the status line
says so. Something that is not a width is an error and changes nothing.

Not done: wrapping while typing, justification, and a comment's leader (`// `, `# `) carried
onto the lines it makes.

### 2.2p The date, the name and the path (feature 6.8)

`editor.insert.date` (`Ctrl+F5`) inserts the local date and time as `YYYY-MM-DD HH:MM` at the
cursor; `editor.insert.name` (`Alt+Shift+F`) the name of the file being edited and
`editor.insert.path` (`Ctrl+F`, FAR's key) its full path — for a copy fetched from a server,
the name and the address it has there rather than the temporary file's. Each is
`Editor::insert_at_cursor`: one undo step, a marked block left alone. A buffer with no path
has no name to insert and says so. The format of the date is not a setting.

### 2.2q The editor's own list of commands (`Alt+F9`)

`F9` in the editor is the menu bar, whose menus are the panels'. `editor.tools` is the
editor's own list: the commands of §2.2k–§2.2p, the QR code of §1.18 and §2.2b's choice of
syntax, in four groups parted by rules, each row its label and the key the keymap in use
binds it to (`Keymap::key_for`). `Enter` runs the row's command as its key would, with the editor back in
front first; the list narrows as one types.

### 2.2b Syntax highlighting

`fcmd-syntax` is a scanner, not a parser, and deliberately: it knows how a language writes a
comment, a string and a number, plus the words anyone would point at and call keywords. That
colours real files correctly and fits on a page, where a grammar per language would be a
compiler front end and a build-time dependency per language on top.

The unit is a line and the state carried from the one before it — a block comment, an
unterminated string, a Markdown fence. That is what makes both callers possible:

- The **editor** keeps the state each line starts in and extends it as the screen asks for
  lines further down, throwing it away from the first line an edit touched. Closing a comment
  uncolours the lines below it in the same frame, and a file of a million lines costs the
  scan of what is on screen plus whatever is above it, once.
- The **viewer** reads back at most a megabyte above the first row on screen to know what that
  row starts inside, and remembers where it stopped, so scrolling down reads each line once.
  A block comment opened within that megabyte — a form's `{ … }` of binary data, a licence in
  `/* … */` — keeps colouring the rows under it after its first line has scrolled off; one
  opened further up is not seen, which is the price of opening a two-gigabyte log instantly.
- **Block guides.** For Pascal and the forms written in it, the viewer draws a thin line down
  each open block, as the Delphi IDE does: from the line that opens it (`begin`, `try`,
  `case`, `repeat`, `asm`, a `class` or `record` declared with a body; `object`, `inherited`,
  `inline` and `item` in a form) to its `end` or `until`, in the column where that line starts,
  one per nested block, only through blank cells and never in the text that is copied. The
  colour is `syntax.guide`; wrapped lines have none, a row there not being a line.
  The **editor** draws the same guides in its text area, for the same two syntaxes and under
  the same `ui.syntax` switch, from the same reading of the words (`fcmd_view::guides`). It
  works them out for the lines on screen only, reading back above the first of them as far
  as the viewer does (256 KiB of text) for the blocks already open, and starting the scanner
  in the state the colouring has for that line, so a comment opened further up still hides
  its words. The answer is kept until an edit touches a line in the window or above it — an
  edit below the window, a cursor movement or a redraw costs nothing — and a change of tab
  width or of the window asks again. Columns are display columns with tabs expanded, shifted
  by the horizontal scroll; a guide whose column has scrolled off is not drawn. A marked
  block is drawn over the guides, and with *Show spaces and tabs* on a guide takes the place
  of the `·` in its cell.

Recognition is by file name, and in the editor by hand when the name is not enough:
`editor.syntax` (`Alt+Shift+Y`) lists every syntax of the table by name, in alphabetical
order, under two rows of its own — *what its name says*, which goes back to recognition by
name, and *plain text*, which colours nothing. The row in force is marked, and the list
narrows as one types, like every list. The choice is `Editor::set_syntax`, which throws away
the scan and the block guides so that both are worked out again from the first line, and it
is remembered per file in the state file's `[[seen]]` row for that path (`syntax`: a
syntax's name, `-` for plain text, absent for "by name"), beside the code page and the
position the viewer keeps there (§1.12) and under the same `viewer.remember` setting. The
editor's own place in the file — cursor line and column and first visible line — is kept on
the same row as `edit`, under `editor.remember` (on by default, FAR's *Save file position*):
written when the editor closes, applied when it opens, clamped to the file as it is then, and
never touched by the viewer. The
viewer rewriting that row when it closes the file keeps the editor's choice. The viewer
itself still goes by the name. The classes are `keyword`, `type`, `string`, `number`,
`comment`, `preproc`, `tag`, `attr`, `entity`, `function`; each is a `syntax.*` theme key, and
every built-in theme defines all of them in its own palette. Only the foreground is set, so a
coloured run never changes the colour of the page behind it. `ui.syntax = false` turns the
whole thing off, and the editor's status line names the language it is reading.

### 2.3 Multiple files

Buffer list (`F12`), next/previous buffer, "open all selected files from the panel", recent
files with positions, and a modified-indicator in the title. Closing with unsaved changes asks
per file with a "save all" action.

### 2.4 External editor

A per-mask association (`[[assoc]]`), `editor.external` or `$VISUAL`/`$EDITOR` name the
editor that is not ours; the panel waits for the process and refreshes afterwards. `Alt+F4`
is the other one of the two, whichever `F4` is (FAR's rule): the external one by default, and
ours once `editor.use_external` has given `F4` away. The viewer has the same pair
(`viewer.external`, `viewer.use_external`, `Alt+F3`). SPEC 06 §5a has the order and the
command line.

### 2.5 Hex mode (`F4` on a binary)

The viewer is read-only by contract — that is what lets it open a 40 GB file by seeking — so
editing bytes belongs here, in the editor, where undo, atomic save and the unsaved-changes
question already exist. `F4` on a file the panel knows to be binary opens the editor in hex mode
instead of text mode; `Shift+F4` picks the mode by hand either way.

| Thing | Behaviour |
| --- | --- |
| Panes | offset, hex, decoded; `Tab` moves between hex and text, typing in either writes the same byte |
| Insert vs overwrite | `Ins` toggles, and the title says which. Overwrite is the default, because in a binary a shifted byte usually breaks the file |
| Changed bytes | drawn in the "modified" colour until written, with a patch list — offset, old byte, new byte, and where the bytes are code, the instruction before and after |
| Undo | the editor's own undo stack, one entry per edit, so `Ctrl+Z` works the same as in text |
| Save | `F2`, through the same temp-file-and-rename path as a text save, so an interrupted save never leaves a half-written binary. In-place writing (no copy, for a device or a file too big to duplicate) is a separate, explicitly confirmed mode |
| Growing a file | insert mode past the end extends it; truncating is an explicit block operation, never a side effect |

### 2.5b Search and replace in hex mode

The keys are the text editor's, because they are the same commands (`editor.search`,
`editor.search.next`, `editor.search.prev`, `editor.replace`): `F7` searches, `Shift+F7` and
`Alt+F7` repeat the last search forwards and backwards, `Ctrl+F7` or `F8` replaces.

| Thing | Behaviour |
| --- | --- |
| The query | the dialog of §1.4: **text**, encoded through the buffer's code page (UTF-8 unless set otherwise — a binary does not say what its strings are written in, and UTF-8 is ASCII for everything ASCII), with the case-sensitive box; **hex** bytes with spaces anywhere and `??` for any byte (`DE AD ?? EF`); or a **regular expression** over the bytes |
| Where it starts | forwards at the cursor, or one byte past it when the cursor is already on a match; backwards, a match has to end at the cursor or before it |
| What is found | becomes the block, with the cursor on its first byte and the row scrolled into view |
| The ends of the file | a search that runs off one end starts again from the other, and the status line says that it did |
| Large files | the bytes are read through the piece table a window of 256 KiB at a time, the windows overlapping by at least the pattern's length less one, so a match lying across the edge of two is found and the file is never loaded whole. The search runs where the key was pressed, as the viewer's does (§1.4) |
| The replacement | typed the way the query was: hex digits when the search is in hex (no wildcards; an empty line deletes what was found), text through the code page otherwise. A regular expression's replacement is literal — no capture references |
| Lengths | a replacement as long as the match overwrites it. Any other length moves everything after it, so it is done only in insert mode (`Ins`); in overwrite mode it is refused with the two lengths, and a replace-all in which any one match is of another length is refused whole |
| One at a time | *Replace* in the dialog goes to each match from the cursor on and asks: **Replace**, **All** (this one and every one after it), **Skip**, **Cancel**. The question is drawn over the bytes, with the match marked behind it. It does not come round from the start |
| All at once | *All* in the dialog replaces every match in the file and says how many |
| Undo | each confirmed replacement is one step; a replace-all is **one** step however many matches it had. All of its matches point at the same stretch of typed bytes, so a hundred thousand replacements cost the bytes of one |
| Read-only | a read-only buffer and a device are searched, and refuse the replacement by name |

### 2.6 Blocks (`F3` marks, `F12` operates)

A marked byte range with operations on it, which is the other half of a usable hex editor:

| Operation | Notes |
| --- | --- |
| Write to a file | carve the block out; large ones go through the job engine (SPEC 03) with a progress bar and `Esc` |
| Read a file into it | overwrite or insert, the dialog says which and how the lengths compare |
| Fill with a byte | the byte is typed in hex or as a character |
| XOR with a key | a byte or a repeating key; the name says what it is, so nobody mistakes it for encryption |
| Copy / move from elsewhere | source offset and length in hex, within the same file; a move that would land inside its own source is refused rather than half done |
| Insert / delete | shifts everything after, with the new length shown before it happens |

Every one of them is a planned operation with a preview of the result's length, because the
failure mode of a hex editor is a file that is silently one byte wrong. `Esc` out of the menu,
or out of the question one of these asks, goes back to the editor with its patches intact:
changing one's mind about a fill byte must never be a way to lose an afternoon's work.

### 2.7 Search by instruction pattern (`F7` in the disassembly)

Over a disassembly, `F7` searches the instructions, not the bytes: nobody looking for a `call`
wants the four letters of it to appear in the file. The query is matched against the text the
disassembler prints, case-insensitively, with the operands' column padding collapsed so the
pattern does not have to know about it:

| Pattern | Finds |
| --- | --- |
| `call` | every call, `call rax` and `call 0x401000` alike |
| `mov *, eax` | every move into `eax`, whatever the destination |
| `jne *` | every conditional jump of that kind |
| `cmpsb` | `repe cmpsb` as well — a prefix does not hide the instruction |

`*` stands for whatever lies between two pieces of the pattern, and the pieces must appear in
the pattern's own order. With no `*` the query is simply a substring. `Shift+F7` and `Alt+F7`
walk to the next and the previous match, as they do for an ordinary search.

It decodes a window at a time, forwards from where the screen is or backwards towards the
start, because an instruction stream has no index to jump about in; `Esc` cancels a long walk.
For an architecture we cannot decode the search says so rather than searching the bytes behind
the reader's back.

### 2.8 Assembler (`F9`)

One instruction at a time, written where the cursor is. The dialog names the offset and the
architecture it is assembling for — the file's own header decides that, so a 32-bit PE is
assembled as 32-bit code on a 64-bit machine, and an architecture this cannot write (AArch64,
which §1.6 *reads*) is refused by name rather than assembled as x86 — and what comes back names the bytes, the
instruction the *disassembler* reads in them, and by how much the length changed if it did.
`Enter` writes into the patch list of §2.5, so `Ctrl+Z` takes it back and `F2` is still what
commits. The instruction typed last comes back with the dialog, because patching is repetitive
work.

The subset is the one a patcher types, and it is deliberately a subset:

| Form | Examples |
| --- | --- |
| no operands | `nop`, `ret`, `ret 8`, `int3`, `leave`, `syscall`, `ud2`, `cld`, `cqo` |
| register to register | `mov rbp, rsp`, `xor eax, eax`, `add r9, r10`, `cmp al, bl`, `xchg eax, ecx`, `test rcx, rcx` |
| register and a number | `mov eax, 0x2a`, `mov rax, 0x123456789`, `sub rsp, 0x18`, `and al, 0x0f` |
| one register | `inc rcx`, `dec rsi`, `not ebx`, `neg rdx`, `push rbp`, `pop r15`, `mul rbx` |
| a branch to an address | `jmp 0x401010`, `je 0x401040`, `call 0x402000`, `jmp short 0x401010`, `jne near 0x402000` |
| a branch through a register | `call rax`, `jmp r11` |
| an address | `mov eax, [rbx]`, `mov [rbx+8], rax`, `add eax, [rbx+rcx*4+8]`, `mov eax, [0x401000]`, `lea rdi, [rip+0x100]` |
| an address and a number | `mov dword [rbx], 1`, `cmp byte ptr [rsi], 0x2e`, `and qword [rsp+8], 0x0f` |
| an address through the stack or a branch | `push qword [rbx]`, `pop qword [rbx]`, `jmp qword [rbx]`, `call qword [rip+0x20]` |

A number is whatever the calculator of §2.9 reads: `0x2a`, `2Ah`, `0b101010`, `42`, `0x10+6`.
A branch is written as the address to arrive at, not as a displacement, and the shortest form
that reaches it is chosen unless `short` or `near` says otherwise.

**Addresses** are written the way a disassembly prints them, because retyping a line one has
just read is the whole job: `[base]`, `[base+disp]`, `[base+index*scale+disp]`, a bare `[disp]`,
and `[rip+disp]` with the displacement counted from the end of the instruction. The pieces may
be written in any order (`[8+rbx]` is `[rbx+8]`), a scale belongs to a register and only there,
and every number inside the brackets goes through the calculator of §2.9.

How wide the thing at an address is has to be known before anything is written, and there are
only two ways to know: the register on the other side of the instruction says so, or a size word
in front of the brackets does — `byte`, `word`, `dword`, `qword`, with masm's optional `ptr`.
When neither says, the instruction is refused with that sentence rather than guessed at: `mov
[rbx], 1` could write one byte or eight, and the difference is somebody's binary. A size word
that contradicts the register is refused too.

What is still **not** assembled: segment prefixes (`fs:[0x30]`), a 32-bit address inside 64-bit
code (the `0x67` prefix), far pointers, and the floating-point and vector instruction sets. Each
is refused by name rather than guessed at, and the hex pane is still there for bytes nobody can
spell. This is not a compiler and does not pretend to be one.

The encoding rules that are easy to get wrong are the ones the tests pin down by their bytes:
`rsp` and `r12` as a base need a SIB byte, `rbp` and `r13` as a base need a displacement even
when it is zero, an index with no base carries a 32-bit displacement whether one wrote it or
not, `rsp` cannot be an index at all, and `push`, `pop` and an indirect branch move a machine
word without a `REX.W` to say so. `[rip+disp]` is the one form that does not round-trip as
text, because the disassembler resolves it to the address it lands on — which is what one wants
to read; the bytes are checked directly instead.

Every encoding is decoded again by the disassembler before the dialog shows it, so what appears
is the instruction the processor will see rather than the one that was meant — and a bug in the
encoder shows up as a refusal rather than as a corrupted binary. The round trip is a test as
well: every form above is assembled, decoded, and assembled again from the decoder's own
spelling, and the bytes have to come out the same.

### 2.9 Calculator (`Alt+=`)

One line of arithmetic answered in decimal, hex, octal, binary and as characters at once, with
the bitwise and shift operators and literals in every base the tools around it use (`0x1f`,
`1Fh`, `0b1010`, `0o37`, `'PE'`). It is what a hex editor is asked for every ten minutes — how
far is this offset from that one, what is this field with the top bit set — and the same parser
reads the numbers typed into the assembler and the block operations, so a number means the same
thing everywhere in the program.

### 2.10 A block rewritten by a language model (0.44, `docs/06-ai-study.md` C5)

`ai.rewrite` — `Ctrl+Alt+W` in the editor. The model proposes; the diff shows; the user's
`Enter` applies, as one undo step (`Editor::replace_block`).

* **Asking.** A **stream** block with something in it must be marked, the buffer must take
  edits, and an `[[ai]]` service must exist; otherwise the status line says which is missing
  and nothing else happens. A prompt over the editor takes the words; empty words ask
  nothing. The request (SPEC 06 §14) carries the words as the question, an instruction to
  answer with the rewritten piece only, and the block as one inline text named after the
  file. Nothing else of the file goes. The send dialog of §14 is shown first, over the
  editor, *Cancel* lit, `F3` previewing; redaction and the local-only switch apply (§14.2).
* **The editor is never lost.** The dialog is drawn over the parked editor; *Cancel*, `Esc`
  and *Send* all bring it back, and the question goes out with the editor in front and
  usable. This holds for every question asked from the editor, `ai.explain` included; an
  answer *to read* that comes back while an editor is in front is not opened over it — the
  status line names its file in `fcmd-ai/`.
* **The answer is for the text that was sent.** When it arrives, the editor must be in front
  on the same file with a block whose text is byte for byte what was sent. If not — typed
  in, unmarked, another file, the editor closed, a prompt open over it — nothing is offered
  and the status line says so. An answer equal to the block, or empty, says so and opens
  nothing.
* **What is put in.** `ai_rewrite_text`: one code fence around the *whole* answer is taken
  off (with its language word), CRLF becomes LF, blank lines before and after are dropped
  but the first line's indentation is kept, and the text ends as the block ended — with a
  newline if the block had one, without if it had not.
* **The diff.** The editor is parked and §3's view opens on two texts — `name · the block`
  and `name · as the model rewrote it` — with no paths and no git behind it, so nothing can
  be written or staged. `Enter` restores the editor and replaces the block; `Esc`, `F10` or
  `F3` restores it untouched; `F2`, `F5` and `F12` say what the keys are instead of acting.
  Everything else (movement, `Alt+↑`/`Alt+↓`, the ignore switches) is the diff's own.
* **One step.** The delete and the insert are one undo group; the new text becomes the
  block; the buffer is modified and the file on disk is not touched until `F2`.

Also fixed here: a screen opened over a parked editor — this diff, the comparison with the
disk of §2.2j, the preview of §14.2 — is now what is drawn; before, the editor was painted
and the screen over it answered keys unseen.

### 2.11 Encode and decode a block (`Alt+Shift+B`)

The block — or, with none, the run of characters under the cursor — into or out of base64,
base32, UUencode, XXencode, yEnc, quoted-printable, hex, percent-encoding, HTML entities and
ROT13, chosen from a list like the case's (`Alt+C`): a row to encode and a row to decode for
each, one for ROT13, which is its own way back. The change is one `Ctrl+Z`. What a decode
gives that is not text — a picture written down in base64 — is not inserted: the status line
says so and the buffer is left as it was. The same codec module as the files and the viewer
(SPEC 03 §9a).

## 3. Diff: two files side by side (`Ctrl+Shift+D`)

Two files, two columns, and what differs marked — the screen a reader of two versions of the
same file wants, and the one gap a commander coming from Midnight Commander or Krusader notices
at once. `Compare by content` (§SPEC 03 §11) answers *which of these hundred pairs differ*; this
answers *and what, in this pair, is different*, which is a different question and needs a screen
rather than a selection.

**Which two files.** The one under each panel's cursor. Not a dialog: the question is already
answered by where the cursors are, which is how the comparison commands beside it in the same
menu work too. A cursor on `..` or on a directory says so instead of opening an empty screen.

**What it will not read.** A file on a server or inside an archive says so by name rather than
fetching a copy behind the reader's back: the whole of both files has to be in memory to line
them up, and a silent download of two hundred megabytes over SFTP is not what `Ctrl+Shift+D`
looks like it will do. The limit is 16 MiB a side (`fcmd_view::diff::MOST`) and a file over it
is refused with its size, because the alignment below is quadratic in the worst case and a
screen that hangs is worse than one that declines.

**The algorithm** is in `fcmd-core::diff`, with no dependency: patience diff — the lines that
occur exactly once on each side are the anchors, the longest rising sequence of them is kept,
and each region between two anchors is solved the same way again. A region with no unique line
left and at most 400 lines (`EXACT`) is finished with a proper longest-common-subsequence
table, which is where the quadratic cost is bounded; a larger anchorless region is reported as
one removal and one addition, which is what it is. Patience rather than Myers because the
answer is the one a reader expects — a moved function reads as moved, not as a thousand
alternating lines — and because the whole of it is a hundred lines one can read and verify.
Inside a changed pair of lines, `diff::inside` narrows the difference to the part that actually
changed, on character boundaries, and that part is drawn in the selection's colours: the word
diff is the eye's shortcut to the one character that matters.

**What is ignored.** Three questions, each a keystroke and each lining the files up again at
once, so one watches the answer change: `W` blanks, `C` case, `E` line endings. Line endings
start from `[compare] ignore_eol`, so the screen and the folder comparison agree about what
"the same" means; blanks and case start off, because they are a question one asks of the diff
in front of one rather than a setting one keeps.

**The screen.** Two equal columns with a rule between them, the left the *before* and the right
the *after*. Each side has five columns of line number, then the sign a unified diff would give
the line — `-` on the left of a removed or changed row, `+` on the right of an added or changed
one — then the text; a line that exists on one side only has a number on that side and nothing
on the other. The colours are the diff's own (`syntax.removed` and `syntax.added`, 0.39.0): red
on the left side of a row that differs, green on the right, the changed part in the selection's
colours on top. Two lines at the foot: the first says which hunk of how many is under the
cursor and the lines removed and added (a changed row counts one of each), the second the
keys — a line of their own since 0.45, so a narrow terminal cuts the end of the keys rather
than showing none of them. `Alt+↓` and
`Alt+↑` are the hunks, which is the key one presses forty times; the plain arrows, `PgUp`,
`PgDn`, `Home` and `End` are the rows, `←` and `→` scroll both columns sideways together, and
`Tab` changes which column is the one being read. `F1` opens the written chapter, `Esc`, `F3`
and `F10` close. Two files that are the same open all the same — one wants to see that they
are — and the screen says so rather than leaving the reader to scroll for a difference that is
not there.

**Taking a difference across.** `F5`, which is Midnight Commander's merge key: the focused
column takes the other one's version of the hunk at the top of the screen, so `Tab` chooses
which way it goes and `Alt+↓` chooses which hunk. Whole lines, because a hunk is whole lines
— a row only the other side has is inserted, a row only this side has goes, a row both have
with different text is replaced — and the incoming lines are re-ended to match the file they
are going into, so a Unix line dropped into a DOS file does not become the one bare newline in
it. A hunk one side has no lines in still has a place to go: where it goes is counted from the
rows before it rather than read off a line number it has not got. On a row both files agree
about, `F5` says there is no difference here rather than taking the next one by surprise.

Nothing reaches a disk until `F2`. The side that was merged into is marked with a `*` beside
its name, `F2` writes the marked side or sides — beside the original and renamed over it, as
everything else in the program replaces a file — and a side that was written is no longer
marked, so a second `F2` has nothing to do and says so. A side that refused keeps its mark.
`Esc` with something unwritten says so and takes the next `Esc` as the answer: this screen has
no dialog of its own, and a warning one can walk past deliberately is better than a question
one has to answer twice an hour.

**It is a screen**, so `F12` lists it with the viewers and editors and one steps away from it
and back.

### 3b. The unified layout, and the comparison saved as a patch (0.45)

**`U`** draws the same rows as one column and `U` again as two. It is a second layout and not
a second alignment (`Diff::unified`, `Diff::unified_window`): a row both files have is one
line carrying both its numbers, and a run of rows that differ is every line the left file
loses, `-` and red, followed by every line the right file brings, `+` and green — the order
`diff -u` writes a hunk in. A changed line's differing part is marked on both of its lines.
The position stays a row of the two-column view, so the hunks, `F5`, `F2`, `S` on git's diff
and the three ignore keys act on the same place in either layout and changing layout does not
move the reader; inside a run, whose `n` rows are between `n` and `2n` lines, each row is
given a line spread evenly through them, so scrolling by rows passes every line. The numbers
take five columns each, then the sign, then the text over the rest of the width; `←` and `→`
scroll it.

**`Shift+F2`** — "save as", as in the editor — writes the comparison as a unified diff
(`Diff::patch`): `--- left` and `+++ right` with the names the screen shows, then each hunk
under `@@ -a,n +b,m @@` with three lines of context (`diff::CONTEXT`), two changes whose
contexts touch sharing a hunk, a side with no lines in a hunk named by the line before it,
every line exactly as its file has it, and `\ No newline at end of file` after a last line
that has none — including the case where the text of the last line is the same and only one
file ends it, which is a change of its own. Checked against GNU `patch`: applied to the left
file it gives the right one.

It asks for a name in a prompt, offering the right file's name with `.diff` after it
(`changes.diff` for git's diff, which has no file of its own on that side); a relative name is
taken in the active panel's folder. The diff is set aside while the question is on the screen
and comes back when it is answered or left. The file is written through
`fcmd_jobs::replace_file`, the door `F2` writes a merge through: beside the name and renamed
over it. On this disk only; a name on a server or in an archive is refused.

What is saved is the alignment on screen. Merges not yet written are in it, since the patch
is of the two sides as they now stand; and with blanks or case ignored, a line the screen
calls the same is context in the left file's spelling — a patch to read, as `diff -uw` makes
one, not one that applies. Two files that do not differ have no patch, and the key says so
without asking for a name. In the comparison a save opens over the editor (§2.2j) and in a
model's proposed rewrite (§2.10) the key is refused with the others that write.

### 3a. Two files that are not text (0.45)

Lines are what §3 lines up, and a binary has none. When either of the two files looks binary
(`decode::looks_binary` on its first 4 KiB — the test `F3` uses to choose the dump mode, so a
UTF-16 text with a byte order mark is still text), `Ctrl+Shift+D` and `--diff` open a different
screen on the same pair: `fcmd_view::BinDiff`, byte against byte.

**By position.** Byte *n* of one against byte *n* of the other, from the first to the end of
the longer file, which is what `cmp` does. A byte inserted near the start makes everything
after it differ, and that is the truth about two files compared this way; lining two binaries
up around an insertion is a different tool, and a quadratic one.

**Off the UI thread, with no limit on size.** The key opens the screen at once and queues
`Request::BinCompare`; a worker reads both files in 64 KiB blocks (`bindiff::scan`), skips a
block that is the same on both sides with one comparison, and answers once with the two
lengths, the count of byte positions that differ, and the runs of consecutive differing bytes
as (offset, length). What one file has past the end of the other is one run, the last. The
runs are kept up to 65 536 (`MOST_RUNS`); past that the list is cut, the screen says so with a
`+` after the count, and the count of bytes that differ stays exact. `Esc` cancels the worker.
The 16 MiB limit of §3 does not apply: nothing is held in memory but the runs and the bytes on
the screen, which are read from the two open files when the place or the room changes.

**The screen.** The line under the frame names both files with their lengths in bytes — two
lengths that differ are the first thing one wants to know. Then one row per 4, 8, 16 or 32
bytes, as many as fit: the offset in hex, the left file's bytes in hex and as characters, a
rule, the right file's. A byte the two disagree about is drawn in the diff's own colours, red
on the left and green on the right; where a file has ended its side is empty. The foot says
which difference of how many the top row is at, the offset of the first one, and how many
bytes differ; under it are the keys. The screen opens with the first difference on its top
row.

**Keys.** `Alt+↓` and `Alt+↑` put the next and the previous run on the top row and say when
there is none, as the hunks of §3 do; `↑ ↓ PgUp PgDn Home End` move by rows; `Esc`, `F3` and
`F10` close. Two files with the same bytes open all the same and say so, on the status line
and on the foot, with their length. Nothing is merged and nothing is written: changing a byte
is the hex editor's work (§2.5).

A file on a server or inside an archive is refused by name, as in §3.
