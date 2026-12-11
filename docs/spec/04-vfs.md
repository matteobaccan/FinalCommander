# SPEC 04 — Virtual filesystem

**Implemented today**: the trait and the capability flags; the `file` provider; and the
**netbox**'s `sftp` provider (`fcmd-net`) with the connection pool, the site list from
`[[site]]` blocks, host-key verification against `known_hosts` with a trust-on-first-use
prompt, agent / key-file / password authentication, listing, stat, mkdir (including `mkdir -p`,
which SFTP has no call for), delete, rename, symlinks, mode and mtime, and transfers in every
direction (up, down, server-to-server on one connection and between two) driven by the job
engine with progress and cancellation. A `Router` sends each path to the provider that owns it,
so nothing above the VFS knows whether a panel is local or remote.
Editing a remote file works too: `F4` fetches it, the editor edits the copy, and `F2` writes it
back with a change check and a rename into place (§5).
**Archives** (0.0.5): `fcmd-arc` reads zip and the tar family — plain, gzip, bzip2, xz and
zstd — with every decoder pure Rust, so the binary stays one file that cross-compiles without a
C toolchain. The format comes from the bytes first and the name second. `Enter` on an archive
opens it as a panel (§4's `!` paths), `F3` reads an entry, `F5` copies out through the job
engine, `Shift+F1` builds an archive and `Shift+F2` extracts one.
**Changing an archive** (0.3.0): the provider still reports `READ` and `SEEK`, because none of
these formats can be edited in place. A change goes through §4's rebuild instead, as one
transactional unit: the archive is streamed into a `.part` file beside it with the change
applied, the result is read back and verified, and only then does it replace the original.
`F4` edits an entry and saves it back, `F6` renames or moves one inside the archive, `F8`
takes entries out, and `F5`/`F6` into an archive put files in.
Since then the temporary panel, nesting (an archive inside an archive), archives on a server
(copied to a temporary file first, §4), and FTP, FTPS, WebDAV, S3, SCP, a shell-only SSH and
IMAP beside SFTP (§6) have shipped. **Still to come**: `trash` as a browsable provider, `watch`
for a provider that is not the local disk, and `copy_within` as a server-side operation.

## 1. The trait

```rust
#[async_trait]
pub trait Vfs: Send + Sync {
    fn scheme(&self) -> &'static str;
    fn caps(&self) -> Caps;                 // bitflags, see §2

    async fn list(&self, p: &VPath, sink: &mut dyn ListSink, ct: &CancelToken) -> Result<()>;
    async fn stat(&self, p: &VPath) -> Result<Meta>;
    async fn open_read(&self, p: &VPath) -> Result<Box<dyn AsyncRead + Unpin + Send>>;
    async fn open_write(&self, p: &VPath, o: WriteOpts) -> Result<Box<dyn AsyncWrite + Unpin + Send>>;
    async fn mkdir(&self, p: &VPath) -> Result<()>;
    async fn remove(&self, p: &VPath, recursive: bool) -> Result<()>;
    async fn rename(&self, from: &VPath, to: &VPath) -> Result<()>;
    async fn set_meta(&self, p: &VPath, m: &MetaPatch) -> Result<()>;
    async fn copy_within(&self, from: &VPath, to: &VPath) -> Result<CopyOutcome>; // server-side
    async fn watch(&self, p: &VPath, tx: WatchSender) -> Result<WatchHandle>;
    fn random_access(&self) -> bool;        // can we seek cheaply? (viewer/hex mode)
}
```

`ListSink` receives chunks so panels paint progressively. Everything is cancellable.

## 2. Capabilities

```
READ WRITE CREATE DELETE RENAME SEEK TRUNCATE
META_TIMES META_MODE META_OWNER XATTR STREAMS LINKS HARDLINKS
WATCH SERVER_SIDE_COPY RESUME RANDOM_WRITE CASE_SENSITIVE ATOMIC_RENAME
```

The UI *asks* before it offers: no "Set permissions" entry on a FAT or S3 path, no `F6` rename
inside a solid 7z, no hard-link command where `HARDLINKS` is absent. A missing capability
produces a precise message ("SFTP server does not support atomic rename"), never a generic
failure.

## 3. Providers

Split of responsibility: the **core** owns `file`, the archive schemes and `temp`/`trash`;
**all network schemes are delivered by the `netbox` first-party plugin** (SPEC 08 §8), which is
also the reference implementation of `vfs-provider`. The table's "crate" column therefore names
where the code lives, not whether it is linked into the binary.

| Scheme | Crate / mechanism | Caps | Milestone |
| --- | --- | --- | --- |
| `file` | `std::fs` + `fcmd-platform` | all native | M1 |
| `zip` | `zip` (**implemented, read + create**, deflate/deflate64/bzip2/lzma/xz, zip64); also the packages that are zips under another name — `.jar .war .ear .aar .apk .aab .ipa .whl .nupkg .vsix .xpi` | READ SEEK, CREATE as a whole archive | M2 |
| `tar` family | our own reader and writer (`fcmd-arc/src/tar.rs`: v7, ustar, GNU long names, PAX, base-256 sizes; written as ustar with PAX only where a field does not fit) + `flate2`/`lzma-rust2`/`ruzstd`/`bzip2`, all pure Rust (**implemented, read + create**) | READ SEEK (plain tar and zip only), CREATE as a whole archive | M2 |
| `7z` | `sevenz-rust2` (**implemented, read + create + rebuild**, LZMA/LZMA2/bzip2/deflate/PPMd, BCJ and delta filters) | READ, CREATE as a whole archive, WRITE as a rebuild — and deliberately not SEEK: a solid block is one stream, so one entry cannot be found without decoding what is in front of it | M2 |
| `cpio`, `rpm` | hand-written, no dependency (**implemented, read only**): newc, crc and odc headers, hard links answered with the bytes of the name that holds them; an `rpm` is its lead and two headers and a newc payload in gzip, bzip2, xz, zstd, lzma or none, told by its magic | READ SEEK for a `cpio`, READ for an `rpm`, whose payload is one compressed stream — and deliberately not CREATE: `rpmbuild` makes packages | M2 |
| `gz`, `bz2`, `xz`, `zst` alone | the tar family's codecs without the tar (**implemented, read + create + rebuild**): an archive of one entry, named by gzip's header or by the file's name less the suffix | READ, CREATE from one file, WRITE as new bytes for that entry — and nothing else: a second name, a directory, a rename or a removal are refused by name | M2 |
| `cab` | hand-written, no dependency (**implemented, read only**, `fcmd-arc::cab`): the header, the folder and file tables, and a folder's blocks with their checksums. Stored and **MSZIP** folders are unpacked here — MSZIP is deflate a block at a time, each block free to refer back into the 32 KiB before it, which is given to `flate2`'s decoder as a stored deflate block put in front of the real one, since the pure-Rust decoder takes no preset dictionary. A folder packed with **Quantum** or **LZX** is listed (the tables are not compressed) and not unpacked: the cache hands such a cabinet to a table's program when one claims it and is installed, and otherwise an entry refuses with the compressor's name and the program's. A file that crosses from one cabinet of a set into the next is listed and refused; the rest of that cabinet is read. Names are UTF-8 when the entry says so and Windows-1252 otherwise; times are DOS times read as UTC, as a zip's are | READ — a folder is one stream and a file a slice of it, so reading one unpacks what is in front of it; a test reads each folder once | M2 |
| `msi` | hand-written, on `fcmd-arc::cfb` and `fcmd-arc::cab` (**implemented, read only**, `fcmd-arc::msi`, §4e): the cabinets a package carries as folders, their files under the names its tables give them; the tables as text; the other streams as files | READ — a file is a slice of a cabinet's folder, as in a `cab` | M2 |
| `iso` | hand-written, no dependency (**implemented, read only**, `fcmd-arc::iso`, §4g): ISO 9660 with Rock Ridge or Joliet names, over a sector view that reads a plain `.iso`, raw sectors of 2352, 2336 and 2448 bytes (CloneCD `.img`, `.bin`) and the first data track of a Nero `.nrg` | READ SEEK — a file is a run of sectors | M2 |
| `rar`, `lha`, `arj`, `wim`… (and a disc image with UDF on it, and a `cab`, or an `msi`'s cabinet, packed with LZX or Quantum) | a program on the machine, from a MultiArc table (`docs/05-multiarc.md`); `7z` ships, `[[archiver]]` blocks add more | READ — and deliberately never WRITE (§9 there) | M2 |
| `ar` | hand-written, no dependency (**implemented, read only**): `.a`, `.ar`, and the Debian package family `.deb`/`.udeb`/`.ddeb`, whose `control.tar.*` and `data.tar.*` then open through §4's nesting. GNU and BSD long names both; the `/` and `/SYM64/` symbol tables are not listed as files | READ SEEK — and deliberately not CREATE: `ar` and `dpkg-deb` build these, and a `.deb` written without its `control.tar` would be a file that looks like a package and is not one | M2 |
| `sftp` | `russh` + `russh-sftp` (**implemented**, `fcmd-net`) | READ WRITE CREATE DELETE RENAME SEEK TRUNCATE META_TIMES META_MODE META_OWNER LINKS RESUME RANDOM_WRITE CASE_SENSITIVE | M1 |
| `ftp`/`ftps` | `suppaftp` (**implemented**, `fcmd-net`; explicit TLS with rustls, `MLSD` where the server has it) | READ WRITE CREATE DELETE RENAME META_TIMES (`MFMT`) META_MODE (`SITE CHMOD`) CASE_SENSITIVE — and deliberately not SEEK, TRUNCATE, RANDOM_WRITE, LINKS or RESUME | M2 |
| `webdav`/`davs` | hand-written over `reqwest` (**implemented**, `fcmd-net`; `PROPFIND`, `GET`, `PUT`, `MKCOL`, `DELETE`, `MOVE`, basic auth) | READ WRITE CREATE DELETE RENAME CASE_SENSITIVE — and deliberately not SEEK, TRUNCATE, RANDOM_WRITE, RESUME, LINKS, META_TIMES or META_MODE: a `PUT` replaces a file whole, and the server owns its time | M2 |
| `s3` | hand-written client over `reqwest` + `ring` (**implemented, read and write**, `fcmd-s3`; any S3-compatible endpoint) | READ SEEK WRITE CREATE DELETE RENAME SERVER_SIDE_COPY CASE_SENSITIVE — and deliberately not ATOMIC_RENAME, TRUNCATE, META_TIMES, META_MODE or LINKS | M3 |
| `smb` | `pavao`/system mount | varies | M3 |
| `adb`, `mtp` | external `adb` binary / `libmtp` | READ WRITE DELETE | M4 |
| `rclone` | `rclone rcd` JSON API bridge — one provider, dozens of backends | READ WRITE DELETE RENAME | M3 |
| `temp` | in-memory collection of real paths | pass-through | M2 |
| `trash` | XDG/Finder/Recycle Bin listing + restore | READ DELETE, restore verb | M3 |
| `proc`, `reg`, `git` | special views | READ (+ verbs) | M4 |

## 4. Nesting and the archive cache

`sftp://srv/backups/x.tar.gz!/etc!/nginx.conf` — each `!` opens a nested provider.

- A **container cache** keyed by (scheme, root, size, mtime) holds an open provider instance
  with its index; LRU-evicted by count and total memory, closed on idle timeout.
  **Implemented**: four archives, keyed by the file's path, size and modification time, so
  stepping in and out of one reads its index once and an archive rewritten under us is read
  afresh rather than answered from a stale index. One cache serves the panels and the job
  engine, so the index a panel read to draw itself is the one an unpack then reads from.
- Containers that are not files on this disk — one inside another archive, one on a server or
  in a bucket — are materialised to a temp file under a size limit and read from there.
  **Implemented** (`fcmd_arc::nest`): every decoder here reads a file and seeks in it, so the
  bytes are put on the disk once, under `<temp>/fcmd-<pid>/nested/`, and the copy is reused
  for as long as what it came out of has not changed — the stamp of the file at the bottom of
  the chain for a nested one, whatever the provider will say for a remote one. The copies go
  when the program does. The limit is `[arc] max_spill_mb` (default 1024), and a container
  over it is refused with its size and the limit rather than quietly filling the disk. The
  path stays what it is — `sftp://srv/outer.zip!/inner.zip!/readme.md` — because that is where
  the file really is; nothing above this layer learns that a copy happened. A container read
  from a copy can be written into as well — see the rebuild below, which rebuilds the copy and
  then puts it back where it came from. One on a server cannot: there is nowhere to put it
  back.
- **Getting entries out is a copy job** (`fcmd_jobs::ArcFs`, SPEC 03): the same progress,
  cancel, queue and background as a copy between two folders, because to the engine it is
  one. The bytes of an entry are reported as they are written, each once. An entry is
  written to `<name>.fcmd-part` beside its destination and renamed when it is whole, so a
  cancel, a damaged entry or a full disk leave nothing under the final name and no part
  either. For an archive a program reads (`docs/05-multiarc.md` §10) the engine first says
  which files it is about to ask for (`JobFs::foresee`), and the first of them starts the
  program **once** for all of them, in a folder of ours beside the destination
  (`.fcmd-unpack-<pid>-<n>`, the destination's own filesystem, so placing a file is a rename
  and nothing the size of a disc image goes through the temporary directory). A file is
  moved into place when it has all the bytes the listing gave it and the program has started
  on a later one — these programs write one file at a time, in the archive's order — or when
  the program has ended; a program that keeps to no order therefore costs only smoothness,
  never a half-written file. `Esc` kills the program and removes the folder; a program that
  fails is that reason against each file still waiting. An entry nobody foresaw (`F3`, the
  cache's own copies) is still one run into a temporary folder.
- **Testing** (`arc.test`, also `file.archive.test`; *Test archive* in the Files menu and in
  `Shift+F3`) is `Archive::verify`: every entry is read to nowhere and what does not come
  out whole is reported. What "whole" is checked with: a zip's and a 7z's CRC-32 per entry;
  for a compressed stream — alone or under a tar — gzip's CRC-32 and length, bzip2's block
  CRC, xz's check, and zstd's content checksum, which the decoder computes but does not
  compare and this does; a tar header's checksum; and for `ar`, `cpio` and `rpm`, which
  carry none, that every entry has the length it declares. A header that fails in a
  compressed tar ends the walk and is one line against the archive (nothing after it can be
  found), with the entries before it counted as read. An archive a program reads is handed
  to that program's `Test` line, once, with the names in a list file; an exit code the table
  counts as success is a whole archive, and otherwise each line of its standard error (or
  the lines of its standard output that speak of an error) is looked through for one of the
  names it was given — as whole words, the longest winning, nothing about the wording
  assumed — and becomes that entry's reason, or the archive's when it names none. A table
  with no `Test` line extracts everything into a temporary folder instead and can only say
  that it failed. It runs as a job outside the queue (SPEC 03 §5): entries and bytes
  counted, inside an entry too, against the totals the index gives; `Esc` stops it, and
  kills the program. The end is one line when everything was whole, and otherwise a list
  of every bad entry with its reason, filtered by typing, where `Enter` goes to the entry.
  A failure that is not about an entry — the archive would not open — is an error box.
- An encrypted container asks for its password rather than refusing. **Implemented** for 7z,
  whose header may itself be encrypted: the refusal the reader answers with is the one the
  panel and the viewer turn into a masked prompt, and the answer goes into the container
  cache, which keeps it for the session and never writes it anywhere. Every later read of that
  archive — the listing, then each entry opened out of it — uses it, so the question is asked
  once; a wrong password asks again. Writing an encrypted archive is not here, and neither is
  reading a zip encrypted with AES, which wants a part of the `zip` crate this build leaves
  out and says so.
- A 7z this program writes puts each file in a block of its own unless the pack dialog's
  **solid** box is ticked, in 7-Zip's own sense of the word. One file per block is the default
  because the common act in a file manager is reading one file out of an archive, and a solid
  block has to be decoded from its start to reach anything in it; ticked, a block closes at 64
  files or 128 MB, so even then reading one file never decodes a whole tree. A tar is solid
  whatever anybody asks and a zip cannot be, so both ignore the box.
- Nesting depth limit (default 4) to stop zip-bomb recursion; entry-count and expansion-ratio
  guards on every archive read, with the limits in config and the refusal explained.
  **Implemented** as `[arc]` in the config file (`max_entries`, `max_total_mb`, `max_ratio`,
  `max_depth`, `max_spill_mb`): the refusal names the limit that fired and what the archive
  asked for, because a user who meets one has to decide whether to raise it. An entry whose name climbs out of the
  archive (`../../etc/passwd`) is pinned at the root rather than trusted, so no extraction can
  be talked into writing outside where it was told to.
- Writes to a nested container rebuild the outer container; the UI warns and the job engine
  treats it as one transactional unit (write to temp, verify, atomic replace).
  **Implemented** for a container on a local disk, as `fcmd_arc::rebuild`: a list of changes
  (`Put`, `Remove`, `Rename`) is applied while the old archive is streamed into
  `archive.<ext>.part` beside it, the result is opened and checked against the plan, and only
  then is it renamed over the original. The archive cache is dropped before and after, so no
  panel answers from a stale index. A cancelled or failed rebuild deletes the `.part` file and
  leaves the archive exactly as it was. What a format allows is used: a zip entry nobody named
  moves across as the compressed bytes it already is, so one change to a large archive is a
  copy rather than a recompression. `Change::Touch` is the third change beside `Put`,
  `Remove` and `Rename`: it keeps an entry's bytes and writes its mode or its modification
  time, which live in the entry's header and cannot be patched in a compressed stream — in a
  zip only that entry is decompressed and written again, a tar writes every header anyway,
  and a 7z records the mode where `p7zip` does, in the top half of the attribute word.
  A container inside another container is rebuilt too, as `fcmd_arc::rebuild_in`: it is read
  from a copy, so the copy is rebuilt and then put back into the archive it was taken out of,
  which may itself be a copy — so it goes on outwards until the file on this disk, which is
  the one that really changes. Three zips deep is three rebuilds, each atomic in itself, and
  an interruption leaves an outer archive still holding the old inner one rather than a broken
  archive. The container cache is dropped for every level it touches, and the copies made at
  each level are stale the moment the file at the bottom of the chain is rewritten, so the
  next listing reads the archive that was just written rather than the copy it came from. A
  container on a *server* is still read-only, and says so: the copy could be written, but
  nothing would then put it back where it came from.

### 4b. An SQLite database as a container

FAR's SQLiteDB plugin, as one more read-only container (`fcmd-arc::sqlite`, `Format::Sqlite`):

* **Recognised** by the first sixteen bytes, `SQLite format 3\0`, and offered by name for
  `.sqlite`, `.sqlite3`, `.db3` and `.s3db`. A `.db` is let in only when those bytes are
  there, because many `.db` files are not SQLite.
* **Entries.** Each table and view is `name.csv` (a `/` in the name becomes `_`), its bytes the
  rows of `SELECT *` as RFC 4180 CSV with a header of the column names; NULL is an empty field,
  a blob is `x'…'` as SQLite writes one. `schema.sql` holds the `CREATE` statements. The
  sizes are the CSVs' real sizes, which costs one read of each table when the database is
  opened. SQLite's own `sqlite_*` tables are left out.
* **Never written.** The connection is `SQLITE_OPEN_READ_ONLY`; the container is not writable
  (`Format::writable`), so `F6`, `F8` and `F7` inside it are refused like an `rpm`'s.
* **Queries.** `sql:<statement>` on the command line runs on the database the panel is in, or
  the one under the cursor, on the worker; the rows go to a CSV in a temporary folder of the
  session's own (`fcmd-sql-<pid>`, removed on exit) and open in the viewer's table mode. The
  read-only connection is what refuses a statement that writes — SQLite's own error, not a
  list of words guessed safe here. Only a database on this disk: one inside an archive or on a
  server is browsed through the cache's copy, and is not queried.
* SQLite is compiled in (`rusqlite` with `bundled`), the one C library in `fcmd-arc`; the
  release matrix compiles C already for `ring`.

### 4c. A JSON document as a container

FarNet's JsonKit, as a container (`fcmd-arc::json`, `Format::Json`), offered for `.json`:

* An object or an array is a folder; an object's keys are its entries' names (a `/` becomes
  `_`, an empty key `(empty)`, two keys that would then collide get `~2`), an array's items are
  `[0]`, `[1]`, …, in the document's own order.
* A value that is not a container is a file. A string's bytes are the string itself, so a
  value holding a script, a certificate or a path reads as what it is; a number, `true`,
  `false` and `null` are their JSON. `F3`, `F5` and `Alt+F7` work on them as on any file.
* Read only, and a document over 64 MiB is refused with a reason — that is data for the
  viewer's table mode (`jsonl`) or a query, not a tree. Broken JSON says the line and column.
* `F3` and `F4` on the `.json` itself in the panel are unchanged; `Enter` is what goes in.

### 4d. Mail: an mbox and a message as containers

FARMail's and MailView's idea — their code is GPL and none of it is used (`fcmd-arc::mail`):

* **An mbox** (`.mbox`, `.mbx`) is a folder of its messages, `0001 Subject.eml` in the order
  they were appended, split at a `From ` line at the top or after a blank line; `>From `
  quoting is undone (mboxrd), and the separating blank line is the mbox's, not the message's.
* **A message** (`.eml`, or one of an mbox's, which the archive cache opens the same way) is a
  folder of `headers.txt` (unfolded, RFC 2047 encoded words decoded), `message.txt` and
  `message.html` (the first text and HTML parts, in UTF-8 whatever charset they were sent in),
  and each attachment under its own name (`filename` or `name`, RFC 2231 included), decoded
  from base64 or quoted-printable; a part with no name is `partN.<ext>`. Multiparts nest.
* **`structure.txt`** (0.43) is in every message opened this way: the tree of its parts as
  the walk met them, kept instead of flattened — one line per part with its type, its
  transfer encoding, its decoded size and its name, drawn with `├`, `└` and `│`. A
  `message/rfc822` part shows the attached message's own tree under it; the attachment
  itself stays one `.eml` file, which opens in turn. An attachment that is itself called
  `structure.txt` becomes `2 structure.txt`, by the rule for any duplicate name. The viewer's
  structure pane shows the same tree from the same code (SPEC 05 §1.8).
* **An Outlook message** (`.msg`, 0.43; `fcmd-arc::msg`) is the same folder. The file is an
  OLE compound file, read by our own reader and no crate (`fcmd-arc::cfb`, MS-CFB): the
  header, the DIFAT (the 109 entries of the header and the chain of sectors after them), the
  FAT, the directory, the mini-FAT and the mini-stream, in sectors of 512 bytes (version 3)
  or 4096 (version 4). A storage's children are a red-black tree in the file and a flat list
  here, since nothing is inserted. Everything in the file is checked before it is used: a
  sector number against the size of the file, a stream's length against the file (or the
  mini-stream) that would have to hold it, every chain against the length of its table — a
  chain longer than its table has looped, and is an error — and a directory entry is given
  to the first storage that reaches it, so a tree that loops lists each entry once. On top
  of that, MS-OXMSG: the fixed-size properties from `__properties_version1.0` (32 bytes of
  header in the file's message, 24 in an attached one, 8 in a recipient or an attachment),
  the others from their `__substg1.0_XXXXYYYY` streams, strings as UTF-16 (`001F`) or as
  bytes (`001E`) in the code page the message names (`PR_MESSAGE_CODEPAGE`, else
  `PR_INTERNET_CPID`, else 1252).
  * `headers.txt` is written from the properties: `From` (the sender's name, and the SMTP
    address where the message has one — `PR_SENDER_SMTP_ADDRESS` before
    `PR_SENDER_EMAIL_ADDRESS`, which inside Exchange is a directory path), `To`/`Cc`/`Bcc`
    from the `__recip_version1.0_#` storages (or the display lines when there are none),
    `Subject`, `Date` (`PR_CLIENT_SUBMIT_TIME`, else `PR_MESSAGE_DELIVERY_TIME`, in UTC) and
    `Delivered` when both are there and differ; the transport headers Outlook kept
    (`PR_TRANSPORT_MESSAGE_HEADERS`) follow after an empty line.
  * `message.txt` is the plain body (`0x1000`); `message.html` the HTML one (`0x1013`, as
    its bytes). The compressed RTF (`0x1009`) is unpacked (`fcmd-arc::rtf`, MS-OXRTFCP: the
    LZFu dictionary with its preset, and the CRC, a mismatch being a body that is not read)
    and used for what is missing: read as text when there is no plain body — control words
    dropped, `\par` and its kin as line breaks, `\'hh` in the code page `\ansicpg` names,
    `\uN` with its fallback skipped, font and colour tables and every `\*` group left out —
    and unwrapped to HTML when there is no HTML body and the RTF says `\fromhtml`
    (MS-OXRTFEX: the `\*\htmltag` groups kept, the `\htmlrtf` stretches dropped). RTF that
    wraps neither is the form the message was written in and is kept as `message.rtf`.
  * Attachments (`__attach_version1.0_#`) come out under `PR_ATTACH_LONG_FILENAME`, else
    the short name, else the display name, else `attachmentN.bin`, with separators and
    control characters replaced. An attached message — a storage where the data would be
    (`__substg1.0_3701000D`) with a property table of its own — is a folder `Name.msg/`
    holding the same files, sixteen levels deep at most.
  * `structure.txt` for a `.msg` is the forms its body is kept in (`text/plain`,
    `text/html`, `application/rtf  compressed`) and the attachments with their MIME type
    (`PR_ATTACH_MIME_TAG`, else `application/octet-stream`), an attached message with its
    own tree under it.
  * The limits of §4 apply: the count of entries to the directory of the compound file and
    to the files that come out, the total size to what they add up to.
* Read only, and a file over 512 MiB is refused. Mail on a server is read through IMAP
  (§6.6); sending is not planned.

### 4e. A Windows installer as a container

The idea is the MSI packer plugin of Total Commander's; none of its code is used
(`fcmd-arc::msi`). An `.msi` — and an `.msm`, a merge module — is an OLE compound file, read
by the reader of §4d (`fcmd-arc::cfb`), holding a database and the streams it refers to.

* **Stream names are unpacked.** Windows Installer writes two characters of a 64-letter
  alphabet (`0-9A-Za-z._`, in that order) into one UTF-16 unit, `0x3800 + a + 64·b`, a
  single one as `0x4800 + a`, and puts U+4840 in front of the name of a table. Anything
  outside those ranges is itself.
* **The database** is read as far as the names of the files need and no further. The string
  pool is `_StringPool` (a code page whose top bit says string numbers are three bytes wide
  rather than two, then a length and a use count per string, a string of 64 KiB or more
  taking two places) over `_StringData` (the strings end to end, in that code page). A
  table is stored by column — every row's first cell, then every row's second — a cell
  being a string's number, a 16- or 32-bit integer with its top bit flipped, or, for a
  column whose value is a stream, a mark that there is one; zero is null. What a table's
  columns are comes from `_Columns` (table, number, name, type), whose own layout is fixed.
  A table or a pool over 64 MiB is not read.
* **A cabinet in the package** — any stream that is not a table and starts `MSCF`, which is
  how the `Media` table's `#Data1.cab` is stored — is a folder, read by `fcmd-arc::cab`
  straight out of the compound file, the stream's sectors followed where they lie and the
  package never held in memory. A file in it is named by the key of its row in `File`, so
  it is shown under what the tables say instead: the long half of `FileName`
  (`short|long`), in the folder its `Component_` names through `Component.Directory_` and
  the chain of `Directory.Directory_Parent`, each step the long target of `DefaultDir`
  (`target:source`). The root of that tree (`TARGETDIR`) has no name worth showing; a
  directory called `.` is its parent under another key, except straight under the root,
  where it is a folder Windows names at install time and its key is shown
  (`ProgramFilesFolder`). Keys are matched without case; a file the tables do not know
  keeps the cabinet's name; two rows that give one path are `name` and `name~2`. A chain of
  directories that loops is cut at 64 steps.
* **The tables** are files too, `!Tables/<Table>.tsv`: tab-separated UTF-8, a heading line,
  integers in decimal, null as nothing, a stream as `[stream]`, and a tab, a line end or a
  backslash inside a string written `\t`, `\n`, `\r`, `\\`.
* **Every other stream** is a file under its unpacked name, a control character written as
  its number in brackets (`[5]SummaryInformation`); a storage inside the package is a
  folder, eight levels deep at most. A package with no string pool has no tables to show:
  its table streams are then files like the rest, marked `!`.
* What `fcmd-arc::cab` cannot unpack (LZX, Quantum) is listed and refused with the
  compressor's name, and the cache hands such a package to a table's program when one
  claims it and is installed, as it does a cabinet (§3). Files a package leaves outside
  itself — an external cabinet, loose files beside the `.msi` — are not shown: they are
  not in it.
* Read only. The limits of §4 apply to the directory of the compound file and to the
  entries that come out.

### 4f. An animated GIF as a container of its frames

The idea is the GIF packer plugin of Total Commander's; none of its code is used
(`fcmd-arc::frames`, on the `gif` crate the viewer's pictures already bring in).

* **Not by its name.** A `.gif` is not in the list of names `Enter` goes into (§4), and is
  not in the `<arc>` group: `Enter` on a picture opens the picture, as before. The way in
  is `nav.into` — `Ctrl+PgDn` — which is `nav.enter` on everything except a file whose name
  ends in `.gif`, where it goes to the root of the file as a container. No byte is read to
  decide what the key does; a path typed or remembered that leads inside one opens the
  same way, the bytes (`GIF8`) naming the format.
* **Only when it moves.** The index plays the whole file and counts: fewer than two frames
  is a refusal, *it has one frame*, which the panel answers by going back to the folder the
  picture is in, cursor on it, with the reason in the interface's language
  (`arc-one-frame`). An animation cut short — or left without its trailer — is the frames
  before the cut, when there are at least two.
* **A frame is what is seen, not what is stored.** The entries are `frame-0001.gif`,
  `frame-0002.gif`, … (four digits, or as many as the count needs), each a GIF of one frame
  the size of the logical screen: the canvas after that frame was drawn. The frames are
  composed in order on a transparent canvas — a frame's rectangle clipped to the canvas,
  its transparent colour leaving what was there — and each frame's disposal is applied
  before the next is drawn: *keep* and *unspecified* leave it, *background* clears its
  rectangle to transparent, *previous* puts back the canvas as it was before the frame.
* **Colours.** A still's palette is the colours on its canvas, exactly, when there are at
  most 256 with the transparent one — any animation with one palette. A canvas that has
  gathered more from frames with local palettes is reduced to 256 by the encoder
  (NeuQuant), so such a still is close and not identical.
* **Sizes** in the listing are the sizes of the stills, each written once to be measured;
  reading entry *n* plays the file again up to frame *n*. Timing, looping and comments are
  not carried into a still.
* **Limits.** A logical screen of more than 2²⁵ pixels is refused before anything is
  allocated, a single frame is held to the same memory, and the count of frames to §4's
  limit on entries. Read only.
* Behind the feature `frames` of `fcmd-arc`, which `fcmd`'s `full` turns on: the compact
  build has no pictures and no frames, and says so when asked for them.

### 4g. A disc image as a container

The idea is the ISO plugin of Total Commander's; none of its code is used (`fcmd-arc::iso`).
Two layers, and the first knows nothing of the second.

* **The sector view.** A file system on a disc counts in logical sectors of 2048 bytes; an
  image says where sector 0 starts, how far apart sectors are and where the 2048 bytes sit
  in each. The shapes read: 2048 bytes back to back (a plain `.iso`); raw sectors of 2352
  bytes — twelve of sync `00 FF×10 00`, a header whose fourth byte is the mode, data at
  byte 16 in Mode 1 and at byte 24 in Mode 2 Form 1, after its subheader (CloneCD's `.img`,
  a `.bin`); 2336 bytes, Mode 2 without sync and header, data at byte 8; 2448 bytes, a raw
  sector followed by its subchannel.
* **Which shape** is found, never assumed from the name: the primary volume descriptor
  (`01 "CD001"`) is looked for at logical sector 16 under each shape in turn, a raw sector
  that carries its sync being believed about its mode. The first place it is found is the
  layout; a file where it is found nowhere is not a disc image, and answers as a file
  nothing reads.
* **Nero.** An `.nrg` ends with `NER5` and an eight-byte offset, or `NERO` and a four-byte
  one, pointing at a run of chunks (four letters, a big-endian length, the bytes). `DAOX` /
  `DAOI` (disc at once: a header of 22 bytes, then per track the sector size and the
  offsets of index 0, index 1 and the end, in 42 or 30 bytes) and `ETN2` / `ETNF` (track
  at once: per track an offset and a length, in 32 or 20 bytes) say where tracks start;
  each is tried, in order, with the sector size the chunk gives first, and the first that
  holds a descriptor is the disc — the first data track. Where no chunk reads, the usual
  places are tried as for any image: the start of the file, and behind a lead-in of 150
  sectors. Written from the published descriptions of the format and tested on images
  built by the tests, not on ones Nero wrote.
* **ISO 9660.** The descriptors from sector 16; the directories from the root, breadth
  first, a directory read whole (at most 32 MiB) and a sector visited once, so a tree that
  points back at itself ends. Names, best first: **Rock Ridge** when the root's own record
  announces it (`SP`) — `NM` names, through `CE` continuation areas; `PX` permission bits;
  `SL` symbolic links; `CL`/`RE` relocated directories — else **Joliet** (a supplementary
  descriptor whose escape sequence is `%/@`, `%/C` or `%/E`; UCS-2 big-endian), else the
  primary names as Latin-1, without the `;1` and the trailing dot. A record's date is the
  entry's time, with its offset from Greenwich applied.
* **Extents.** A file in several extents (flag `0x80`) is one entry when each extent
  starts where the one before ended, which is how they are mastered; scattered extents and
  interleaved files are left out, and associated files (resource forks) are not listed.
* **UDF.** `NSR02` or `NSR03` in the recognition sequence after the descriptors means the
  disc also carries UDF, which is not read here and may hold more than the ISO 9660 side.
  Such an image is marked as *read here, but not all of it*, like a cabinet packed with LZX
  (§3): the cache hands it to a table's program when one claims the name and is installed
  — `7z` claims `.iso` — and otherwise the ISO 9660 listing stands. A disc with no ISO 9660
  descriptor at all is not this format, and goes to the table or to nobody.
* **By name and by bytes.** `.iso` and `.nrg` are in the list of names `Enter` goes into
  (§4) and in `<arc>`. `.img` and `.bin` are not: on a file of this disk with one of those
  names `nav.enter` asks `iso::is_disc_image` — a handful of reads of a few bytes — and
  goes in only on a yes; on a no the file is opened as any other. This is the one place a
  key reads a file to decide, beside `.db`. A path that leads inside an image under any
  name opens by its bytes.
* **Not read:** an audio track, the later sessions of a multisession disc (the first data
  track's sectors are counted from zero), El Torito boot images, Mode 2 Form 2 sectors
  (read as if they held 2048 bytes), a `.cue` sheet and CloneCD's `.ccd`/`.sub`.
* Read only. A file comes out by seeking to its first sector, through a buffer the steps
  between sectors are taken in; nothing but one directory is ever held in memory. The
  limits of §4 apply to the entries; a file that runs past the end of a cut image is
  refused by name with the number of bytes missing.

## 5. Editing inside a VFS

**Implemented today for `sftp`**: `F4` on a remote file fetches it into
`<temp>/fcmd-<pid>/<name>`, opens the editor on that copy (the header and every message show
the remote path, not the temp one), and `F2` writes it back. The write-back uploads to
`name.fcmd-part` and renames it over the target, so the file on the server keeps its old bytes
until the new ones are completely there. Before writing, the server's size and mtime are
compared with what they were when the file was fetched: a file someone else has changed brings
up a confirmation instead of being overwritten. If the write-back fails, the error names both
the reason and the local copy, so the edits are never lost silently. `Shift+F2` onto an
`sftp://` path writes the buffer up the same way, and `Shift+F4` on a remote panel plus a save
creates a file on the server. SFTP version 3's rename cannot replace an existing file and
`russh-sftp` has no `posix-rename` extension yet, so the old file is removed between the upload
and the rename; if the rename then fails the bytes are still on the server under the
`.fcmd-part` name, and the message says so.
**Implemented for archives** (0.3.0), the same shape: `F4` on
`/home/me/a.zip!/b.txt` copies the entry to `<temp>/fcmd-<pid>/<name>`, the editor edits that
copy, and `F2` sends it back in as §4's rebuild — a `Put` for that one name. There is no
change check to make, because the container is a local file and the rebuild reads it in full
anyway; if it fails, the error names the reason and the local copy. `F6` and `F8` inside an
archive are the same mechanism with `Rename` and `Remove` instead.
**Still to come**: watching the temp file so an external program's save is picked up, and the
"open with" mechanism — "wait for the program to exit, then write back" (FAR behaviour).

## 6. Connection manager

`[[site]]` blocks in `fcmd.toml` (no secrets). The spec first said `sites.toml`; the
single-file rule (SPEC 07 §1) moved them into the one config file, and the OS keyring is not
used yet — see the note below.

```toml
[[site]]
id = "jump"
scheme = "sftp"
host = "jump.example.net"
port = 22
user = "mb"
auth = "agent"              # agent | key:<path> | keyring | ask
charset = "utf-8"
start_dir = "/srv"
keepalive = "30s"
compress = true
max_kbps = 500              # a copy to or from it goes no faster (JobOptions::max_rate)
```

Features: folder grouping, per-site keymap of a start action, host-key verification with a
TOFU prompt and a known-hosts file, proxy/jump-host chains (`ProxyJump`), connection reuse
across panels and jobs, automatic reconnect with the operation queue paused, and an explicit
"disconnect" command. Passwords/passphrases are only ever stored in the OS keyring, never in
config; `--no-keyring` forces prompting.

**Implemented today** (`Ctrl+Shift+N` opens the list, `Alt+Shift+N` closes the active panel's
connection, and a `sftp://user@host:port/dir` URL typed into `Ctrl+L` connects): the site list
with groups and a connected marker, `auth = "agent" | "key:<path>" | "ask"`, one pooled
connection per `user@host:port` shared by both panels and every job, host-key verification
with the fingerprint shown before anything is recorded, a changed host key refused outright,
the password or key passphrase asked for in a masked prompt and kept only for the
connection attempt, and one jump host per site (§6.3). Since 0.36.0 a password that worked can
be kept in fcmd's own encrypted secrets file (`fcmd-secrets.vault`, SPEC 07) and is taken from
there the next time; the OS keyring is not used, so the secrets travel with the settings.
**Not yet**: chains of more than one jump host, automatic reconnect, and `charset`.

### 6c. The host key, and the two cases that are not the same case

**A key nobody has seen** is a question: the fingerprint is on the screen, `Enter` records it
in `known_hosts` and connects, `Esc` does neither. Trust on first use, and one key at a time —
saying yes to one host is not saying yes to every host from now on, so the flag is cleared
after the attempt it was set for.

**A key that is recorded and different** is not a question, and it is deliberately not asked
as one. A rebuilt server and somebody in the middle look exactly alike from here, and a dialog
that offered *accept the new key* beside *cancel* would be answered with `Enter` by the same
reflex that answers every other dialog. So the connection is refused, and what the dialog
offers instead is the *file*: it names `known_hosts` and the line the old key is written on,
and its other button opens that file in the editor **on that line**, with *Cancel* under the
cursor. Taking the line out is the reader's own act, which is what `ssh` makes one do, for the
same reason. Nothing here ever rewrites `known_hosts` for a key that changed.

### 6.1 How the netbox is tested

Two layers, because a provider that can only be tested against someone's server is not tested:

- everything above the wire (paths, listings, transfers, the job engine's view of a remote
  filesystem) runs against `fcmd_net::memory::MemorySftp`, an in-memory SFTP server;
- the wire itself runs against a **real SSH server started in the test process** on a loopback
  port (`crates/fcmd-net/tests/live_sftp.rs`): key exchange, the host-key decision including
  trust-on-first-use writing to a `known_hosts` file, password authentication, the `sftp`
  subsystem, and every call the provider makes.

### 6.2 Tunnels

A connection is a session, and a session can carry more than the files. `direct-tcpip` — what
`ssh -L` is built on — makes a port on this machine stand for a port the *server* can reach,
and the netbox opens one on the session the panel is already using: one authentication, one
host-key check, one connection, one more channel.

- The spec is `[local:]host:port`, or a port on its own, which is the server's own loopback on
  the same number. Parsed before anything is opened, so a typing mistake is answered by the
  dialog rather than by a worker.
- **The local end binds 127.0.0.1.** A tunnel is the server's network handed to this machine;
  binding it to every interface hands it to the network this machine is on. There is a flag for
  that case and nothing sets it by accident.
- Each connection to the local port opens its own channel, and the bytes are copied both ways
  until either end stops. A far end that refuses costs the connection that arrived and nothing
  else: the session, and the panel on it, carry on.
- Closing a tunnel drops its listener and every channel on it, which frees the port at once.
  The list shows connections carried, open now, and refused.

### 6.3 The jump host

`jump` on a `[[site]]` is `ssh -J`: the one host this site is reached *through*, written as
`host`, `user@host` or `user@host:port` (an IPv6 literal in brackets, as everywhere else
here). No user means the session's own, because a bastion in front of one's own servers
usually wants the same name; no port means 22, because a jump host is an SSH server whatever
port the destination listens on. It is SFTP only — FTP and WebDAV have nothing to build a
tunnel out of — and a `jump` on one of those is refused with a sentence rather than ignored.

Three steps, and nothing clever about any of them:

1. a session on the bastion, authenticated and host-key-checked **under its own name** —
   trusting the destination's key says nothing about the machine standing in front of it;
2. a `direct-tcpip` channel from the bastion to the destination's host and port, the same
   kind of channel §6.2's tunnels are made of;
3. the destination's own SSH session *inside that channel*: its own key exchange, its own
   host-key decision, its own authentication.

The point of the third step is what the bastion does **not** get. It carries a stream it
cannot read; nothing here decrypts anything on the way, and no key of the reader's is
forwarded to it. That is the difference between `ProxyJump` and the agent forwarding people
reach for instead.

**The bastion is authenticated with the agent, or with the same key file the session uses —
never with the destination's password.** A password typed for one machine must not be sent to
another, and asking for a second one would mean a second secret through the pool, the prompts
and the retry: a bigger change than this, and the thing to do the day somebody has a bastion
that wants one. A site that authenticates with a password therefore tries the agent for its
jump host, and the error says so when there is no agent to try.

The bastion's connection is held for as long as the session it carries — the channel lives
inside it — and both are disconnected, innermost first, when the panel disconnects.

**One hop, not a chain.** `ssh -J a,b,c` is a list; this is a single host. The shape
generalises (step 3 could itself be a jump), and until somebody has two bastions in a row it
is a field to fill in rather than a list to edit.

### 6.5b SSH without SFTP (`fcmd-net/src/shell.rs`)

When `request_subsystem("sftp")` is refused or the SFTP session does not start, and `echo`
answers on an exec channel, the site is served by `ShellFs`: one exec channel per command,
words quoted for `sh`, `ls -la --time-style=+%s` with a plain `ls -la` fallback (busybox, BSD:
no time then), `cat` to read and `cat >` to write, `mkdir`/`rm`/`rmdir`/`mv`/`ln -s`/`chmod`/
`touch -d @` for the rest. The command layer is the `Exec` trait, tested against the local
`sh`.

### 6.6 IMAP, read only (`imap://`, `imaps://`)

`fcmd-net/src/imap`: `LOGIN`, `LIST`, `EXAMINE`, `UID FETCH`, `LOGOUT` by hand over one
connection, a command at a time, literals read whole. Mailboxes are folders with the server's
separator turned into `/`; a selectable mailbox lists its messages as `<uid> <subject>.eml`,
the subject's encoded words decoded, sized by `RFC822.SIZE` and dated by `INTERNALDATE`. A
message is fetched with `BODY.PEEK[]`, which leaves `\Seen` alone, and is refused over 256 MiB.
`EXAMINE` rather than `SELECT`, and the provider's caps are `READ` only, so nothing a panel can
ask for writes to the server. TLS is rustls with the machine's roots, the same as FTPS'.
Tested against an in-process fake server (`imap/fake.rs`).

### 6.7 Sessions brought in from other programs (`fcmd-net/src/import.rs`)

`net.sites.import` (*Commands → Import sessions…*) reads the file under the cursor in a local
panel and adds what it holds to the stored sessions. The file is recognised by its content,
not its name:

* a `.reg` export (UTF-16 with BOM, UTF-8, or `REGEDIT4` text) with FAR's
  `…\Plugins\FTP\Hosts\…` keys (FAR 1.x and 2.x), or with WinSCP's or NetBox's
  `…\Sessions\<name>` keys;
* a `WinSCP.ini`, with its `[Sessions\<name>]` sections.

A FAR host may be `host`, `host:port`, `ftp://host/path` or `LABEL:host`; the label and the
plugin's folders become the session's group, `Description` its name. WinSCP's `FSProtocol`
gives SFTP (0–2), FTP or FTPS (5, with `Ftps`) and WebDAV (6); S3 sessions (7) are left out
and said to be, as is a session with no host. A `/` in a WinSCP name is a group.

A session already stored with the same scheme, host, port and user is left as it is; a name
already taken gets ` (2)`. The list of sessions opens on the first one added, and the status
line counts what was added, what was already there and what was left out.

Passwords: a value FAR's FTP plugin kept with its one-byte XOR cipher (key = first byte XOR
second, with `0x50` set) is decoded and, when the secrets file is open, kept there under the
connection's key, never in `fcmd.toml`. A value that does not decode to printable text — other
FAR builds keep it another way — is dropped, and that session asks for its password when it is
opened, as every imported session without one does. WinSCP's stored passwords are not read.

Where the registry panel is built (Windows, SPEC 06 §17) and the cursor is not on a `.reg` or
an `.ini`, the same import reads the registry itself: FAR's and FAR 2's `Plugins\FTP\Hosts`
and `SavedHistory`, WinSCP's `Sessions` and NetBox's, each exported in memory as a `.reg` file
would be and read by the same parser. A key that is not there is passed over.

FAR's command history (`…\Far\SavedHistory`, FAR 1.x and 2.x): `Lines`, a `REG_MULTI_SZ`
newest first (UTF-16 from `regedit` 5, bytes from `REGEDIT4`), and `Times`, a FILETIME per
line. After the sessions a confirmation names the count and how many are new; on yes the lines
go before the program's own history, oldest first, each dated as FAR dated it in the history
marks, a line already there left where it is, and the result trimmed to `ui.command_history`.
FAR 3 keeps its history in a database and is not read.

## 7. Performance rules

- `list` must yield the first chunk in under 100 ms on a warm local directory; providers that
  cannot (remote) show the spinner immediately and never block the UI thread.
- `stat` storms are avoided: listing uses the directory entry's own type/size where the OS
  provides it (`d_type`, `FindFirstFileEx` info level), and extra metadata is a second pass.
- Remote providers batch and pipeline (SFTP: concurrent reads with a window; S3: list
  continuation prefetch).
- Every provider has a conformance test and a latency-injection test (500 ms per call) that the
  UI must survive without a dropped frame.

## 8. Object storage

A bucket is not a filesystem, and the provider does not pretend otherwise. There are no
directories in it: `2024/08/13/access.log` is **one key with slashes in it**, not four nested
things, and nothing in the service holds a list of what is "in" `2024/08/`.

What makes it browsable is one parameter of a listing. Ask for the keys under `2024/08/` with
`/` as the **delimiter** and the service answers with two lists: the objects directly there,
and the set of prefixes one level below — which is a directory's files and its subdirectories,
computed by the service rather than by us. That is the whole trick, and it is what makes the
size of the bucket beside the point: a prefix with forty objects under it costs **one request**
whether the bucket holds a thousand keys or ten million, because the service never sends the
rest.

### 8.1 A bucket with 1.7 million objects in it

The question is worth answering with figures rather than with confidence, so the figures are
measured — `cargo test --release -p fcmd-core --lib a_bucket_sized_listing -- --ignored
--nocapture` builds a listing of 1.7 million rows whose names are shaped like the keys such a
bucket really holds (`2024/08/13/customer-00012345/event-0000000678.json`) and times it.

| | |
| --- | --- |
| Memory for the rows | ~310 MiB (136 bytes per row, 81 MiB of names, 6 MiB of order) |
| Ordering them by name | ~6 s |
| Ordering them by size or date | ~0.7 s |
| Requests to list them | ~1700, one per thousand keys |
| Wall clock for those requests | one to three minutes, and no way around it |

So the honest answer has two halves:

- **Browsing that bucket by prefix is instant**, and stays instant at ten times the size. Each
  level is one request and a few dozen rows. This is how the panel works by default, and it is
  the shape the service is built for.
- **A flat listing of all 1.7 million keys is a different thing**: minutes of requests, a third
  of a gigabyte, and six seconds every time the sort order changes. It is allowed, because
  sometimes it is what someone needs, and it is capped: `listing_cap` (default 100 000 rows)
  stops it at a number the panel can work with, and the panel then says `(partial)` in the
  footer for as long as that listing is on screen, with a line explaining why. A listing that
  was cut short and does not say so is the only unacceptable outcome.

The cap is enforced through [`Dir`], which is what a provider returns to the panel: the rows,
whether that is all of them, and a line to show when it is not. Every other caller uses `list`
and gets the rows alone, because a local directory is always read whole and should not pay for
the question.

### 8.2 The shape of a path

`s3://[profile@]bucket/prefix`. The profile names an `[[s3]]` block of the configuration —
which host, which region, which credentials — because unlike SFTP the host is not part of the
path: two buckets of one account live at the same host, and the same bucket name at two
providers is two different things. An empty bucket (`s3://work@/`) lists the buckets the
credentials can see.

### 8.3 Writing

**Implemented** (0.3.0). `fcmd_s3::jobs::ObjectFs` is the job engine's filesystem for `s3://`
paths: it wraps another `JobFs` exactly as the archive layer does, takes the paths that are
its own and hands everything else through, so the engine runs unchanged and `F5`, `F6`, `F7`
and `F8` arrive with their dialog, progress bar, overwrite question and `Esc` already working.

| Operation | How | 
| --- | --- |
| local → bucket | one `PUT`, the body streamed off the disk, or **in parts** over 64 MiB (§8.3b). The signature covers the body, so the file is read twice: once to hash it, once to send it — `UNSIGNED-PAYLOAD` would save the first read and not every service that speaks this protocol accepts it. |
| bucket → local | one `GET`, written to the file a chunk at a time, so an object larger than this process is not a problem. Cancelling removes the partial file. |
| key → key, one service | `PUT` with `x-amz-copy-source`: the service does it and the bytes never come here. |
| key → key, two services, or bucket ↔ server | down to a staging file under the temporary directory, then up again, and the staging copy goes however it ends. |
| `F7` | the empty object named `prefix/` — the convention every console uses to show a prefix with nothing in it yet. The first real key under it makes the marker redundant. |
| `F6` | a copy and a delete. **Not atomic**, which is why `ATOMIC_RENAME` is absent: a failure between the two leaves both keys, and that is reported rather than hidden. |
| `F8` | one `DELETE` per key. A key that is not there is not an error — the end state asked for is the end state. |

What is not expressible, and is therefore refused rather than faked: appending, writing into
the middle, truncating, resuming, any kind of link, a modification time, and permission bits
(a bucket's access is its policy, not a number). A copy into a bucket consequently does not
preserve the file's time, which is what every other client of these services also does.
`apply_meta` returns success having done nothing, because a copy that failed on that account
would fail every copy.

Still to come: a **batch delete** (`POST ?delete`) would turn a thousand keys into one request
rather than a thousand, at the price of a `Content-MD5` the signer does not compute yet.

A service configured without credentials can read and nothing more. That is not expressible in
`Caps`, which describes a provider and not each of the services behind it, so the rows it
returns carry `READONLY` and `S3Vfs::writable` answers the question before an attempt is made.

### 8.3b A large file goes up in parts

One `PUT` is the better answer while it works: one signature, one round trip, and nothing left
behind if it fails. It stops working at five gigabytes, which is the service's own limit for a
single request, and well before that it is an all-or-nothing bet on a long transfer — an hour
of upload thrown away by one dropped connection.

So a file over `SINGLE_PUT_MOST` (64 MiB) goes up as a multipart upload: `POST ?uploads` for an
id, a `PUT ?partNumber=N&uploadId=…` per part, and `POST ?uploadId=…` with the list of parts
and their tags, which is the request that makes the object exist. A part is 8 MiB
(`PART_SIZE`), doubled as often as it takes to fit the file into ten thousand parts, which is
the service's limit on the count. Each part is signed over its own bytes, read from where they
lie in the file rather than copied — `sign::sha256_file_range` — and sent one at a time: a file
manager's upload shares a connection pool with the rest of the program, and a part that fails
is retried by the same code that retries every other request.

**A failure aborts the upload** (`DELETE ?uploadId=…`), with a cancellation token of its own so
that `Esc` cannot cancel the cleanup as well. This is not tidiness: until the completion
arrives the parts are stored and the object is not, and stored parts are a charge on somebody's
account that no listing shows.

The completion is also the one request whose failure can arrive inside a `200` — the service
answers while it assembles — so the body is read and an error in it is reported as an error.

From outside, none of this shows: `put_file` answers with the number of bytes written whichever
way they went. `Client::with_parts` sets the two limits, which is how the tests drive the whole
of the path with a thirty-byte file.

What is still not here: **resuming** an upload that was interrupted — the parts and the id
would have to outlive the session, which means writing them down somewhere — and sending
several parts at once, which is a throughput decision rather than a correctness one.

### 8.4 Prefixes and keys

A path cannot say whether it means a prefix or a key — underneath it is a `PathBuf`, and
nothing in it survives the difference between `2024/08` and `2024/08/`. So a prefix is derived
by appending the delimiter, and asking what one path *is* takes a request: a `HEAD` that
answers makes it an object, and a `HEAD` that does not is followed by a one-key listing, since
a prefix nothing lives under does not exist at all.

### 8.4b Addressing, and the services that are not AWS

AWS wants the bucket in front of the host (`logs.s3.eu-west-1.amazonaws.com`); MinIO, Ceph,
Garage, a LocalStack in a container and an IP address want it at the front of the path. The
endpoint says which, and two cases override it:

- a bucket whose name is not a DNS label — a dot in it, an upper-case letter, over 63
  characters — goes in the path whatever the endpoint prefers, because `my.bucket.s3.amazonaws.com`
  is a host no certificate covers and the request would fail at the handshake, where no error
  message can explain itself;
- a service that answers "this bucket is in another region" and names it is followed once, and
  the answer remembered for that bucket, rather than leaving someone to find the setting.

### 8.4c TLS, and the certificate authority a company runs

`rustls`, so there is one TLS implementation on every platform and no OpenSSL to find or
link — but the trust anchors come from the **machine's own store**, not from a root list
compiled into the binary. The reason is the common case rather than the pretty one: an
S3-compatible endpoint inside a company is usually a MinIO or a Ceph behind that company's own
certificate authority, which the machine has been told about and a bundled list cannot be. With
the system store the endpoint works as soon as everything else on that machine works.

### 8.5 Credentials

**Not in `fcmd.toml`.** A secret access key is a password, and this program has never written a
password into its configuration file. An `[[s3]]` block says *where* its keys come from and the
provider reads them from the two places the rest of the machine already keeps them: the `AWS_*`
environment variables, and `~/.aws/credentials` — the file every AWS tool shares, in the INI
format they all write, profiles and session tokens included. `credentials = "anonymous"` signs
nothing, which is how a bucket with a public read policy is browsed.

**The two shared files, read together** (`fcmd_s3::creds::SharedFiles`). Beside
`~/.aws/credentials` sits `~/.aws/config`, which holds what is not a secret about each profile
— its region above all. `AWS_SHARED_CREDENTIALS_FILE` and `AWS_CONFIG_FILE` say where they are
when they are not in `~/.aws/`. The two name their profiles differently and both spellings are
read: `[work]` in the credentials file is `[profile work]` in the configuration, where only
`[default]` goes without the word, and `[sso-session …]` and `[services …]` are not profiles at
all. The keys of a profile come from the credentials file, else from its section of the
configuration, where the AWS tools accept them too — always both halves from one section. The
region comes from the configuration.

The files are INI as the AWS tools write it and are read by a few lines of our own
(`creds::parse_ini`) rather than by a crate: headings, `key = value`, whole-line comments with
`#` or `;`, a comment after a value when a blank precedes it (a secret may hold either
character, and never a blank), and the indented lines under a key with nothing after its `=` —
`s3 =` and its nested settings — skipped rather than taken for keys of the profile. Nothing in
them is ever an error: a file another tool wrote is read for what can be read in it.

**The region of a service** is its block's `region` when that names one; otherwise
`AWS_REGION`, then `AWS_DEFAULT_REGION`, then the region its profile has in the configuration
file, then `us-east-1` — the order the AWS tools keep, so a shell that sets the variable means
here what it means to them. With the environment as the source the profile asked is the one
`AWS_PROFILE` names, `default` when it names none.

**Choosing a profile** (`net.s3.profile`, *Commands → AWS profile of an object store*). The
command is about one service: the one the panel is in, or the `s3://name@` row under the cursor
in the sessions panel, or the only one configured. A worker reads the two files — a key handler
reads no disk — and a list opens: *Environment*, every profile either file names (`default`
first, the others by name) with its region beside it, and *Anonymous*; the row in force is
marked and the cursor is on it. `Enter` writes the choice into the block as `credentials =
"aws:work"` would be by hand, so *Save setup* keeps it and without it the choice lasts the
session, and hands the block to a worker that looks the keys and the region up again and puts
the service in the place of the one of its name (`S3Vfs::set_service`). The clients kept for
that service's buckets were built on the old keys and go with them; a panel in one of its
buckets is read again, since what it may see has changed; the status line says as whom the
service signs now and for which region, or that no keys were found.

**Only static keys.** A profile that signs another way — single sign-on, an assumed role, a
`credential_process` — is a profile and is listed, marked *no keys*; choosing it changes
nothing and says why. Each of those is a protocol of its own, and the AWS command line is the
tool that speaks them: `aws configure export-credentials --format env` puts the keys it
obtains where this program reads them.

### 8.5b A link to an object

`net.s3.link` — `Ctrl+Alt+O` in a panel that is in a bucket, *Commands → Shared link to an
object* — makes a URL that reads the object under the cursor with no keys at all, and copies it
to the clipboard: what one sends to somebody who has no account. A list asks the one thing
there is to ask, how long it stays good: **1 hour, 24 hours or 7 days**, the last being the
most the protocol allows (`sign::PRESIGN_MOST`).

It is a *presigned* `GET`: Signature Version 4 with everything a signed request carries in its
headers moved into the query — `X-Amz-Algorithm`, `X-Amz-Credential` (the key id and the
scope), `X-Amz-Date`, `X-Amz-Expires`, `X-Amz-SignedHeaders=host`, the session token when the
keys are temporary — and `X-Amz-Signature` over all of them. Only `host` is a signed header and
the body is declared `UNSIGNED-PAYLOAD`, because whoever follows the link is a browser or
`curl`. `Signer::presign` builds the query, sorted, once, and the URL and the canonical request
are the same string. The client asked for it is the one the panel has been using, so the host
is addressed the way the service is (§8.4b) and a bucket that turned out to live in another
region is signed for the region it answers from.

**Signed here, sent nowhere.** The link is arithmetic on the key this process already holds;
no request goes out to make it, and the service first hears of it when somebody follows it —
and checks it by signing the same words with the same key. Three things follow, and the help
says them:

- whoever has the link can read that one object until it expires, and nobody else's leave is
  asked: it is a password to one object with a date on it;
- it cannot be taken back short of deleting the object or revoking the key that signed it;
- signed with **temporary credentials** (a session token) it stops working when they do,
  whatever duration was chosen.

It is offered for an object and nothing else: a prefix is not a thing a `GET` reads, a file
that is not in a bucket has no service to check a signature, and a service configured without
keys has nothing to sign with — each is refused with its reason, the last by the provider
(`S3Vfs::presign`) since it is the one that knows. The clipboard is the terminal's (SPEC 06
§11); with `ui.clipboard` off the link is not made visible any other way, and the line says
the clipboard is off rather than that something was copied.

### 8.6 What works, and what is not there yet

Browsing, and reading. A prefix opens as a directory, `F3` brings an object down to a temporary
copy and shows that — the same path a file on a server takes, with `net.fetch_limit_mb` as the
ceiling — and the viewer's own machinery (seeks, hex mode, the disassembler reading an
executable's headers) then works on a local file, which is the point of fetching rather than
issuing a range request per movement over a network that charges by the request.

Not there yet: **a copy out through the job engine**. `F5` from a bucket to a local panel needs
`JobFs` implemented for object storage — `facts`, `read_dir` and `copy_file` — and that is the
next increment rather than this one.

Both of those are **shipped** (0.3.0 and after): `ObjectFs` is the job engine's filesystem for
`s3://`, so `F5`, `F6`, `F7` and `F8` work, and a file over 64 MiB goes up in parts (§8.3b) —
which is the protocol of its own this paragraph used to say was not worth shipping half-done.
What the capabilities still say nothing about is what object storage does not have: no
permissions, no timestamps, and no rename that is not a copy and a delete.

### 8.7 How it is tested

Without an AWS account, and without pretending. There is an S3 service in the test process —
`fcmd_s3::fake` — with a map of buckets behind it, and it is stricter than the real thing in
two ways that matter:

- **It verifies the signature**, recomputed from the request line it received rather than from
  anything the client passed in. That catches the whole class of bug where the URL and the
  canonical request disagree — a key encoded twice, a query sorted differently, a port in the
  host header — which against a real service is a `SignatureDoesNotMatch` with no indication of
  which byte was wrong.
- **It pages**, and the page size can be set to three, so a listing that forgets to follow the
  continuation token fails in a test rather than in a bucket with a million objects in it. It
  caught exactly that: a token that was percent-encoded on the way out and so asked for the
  same page for ever.

The signature itself is tested against `botocore`, the library the AWS command line signs with,
run against a frozen clock — and one of those vectors is the worked example AWS publishes the
signature of, so the chain is anchored at both ends.

The presigned link (§8.5b) has both kinds of test as well. `Signer::presign` is compared, whole
query string, with the worked example of the AWS documentation — *Authenticating Requests:
Using Query Parameters*, `GET examplebucket/test.txt` on 24 May 2013, good for 86400 seconds,
signature `aeeed9bb…f604d404`. And the fake checks a presigned request the way the service
does, signature first and then the clock, so one test follows a link with a bare HTTP client
that has no keys and reads the object, and sees a link past its time, one with its duration
rewritten and one pointed at the object beside it all refused.

## 9. FinalCommander Link: another machine's folder in a panel, on the LAN

Decided with the author on 23–25 November 2026 (`docs/BACKLOG.md`). One FinalCommander shows
a folder of another, on the same local network, in a panel, as SFTP shows a server's; the
person at the other machine says yes first, and everything between the two is encrypted. It
is meant for one's own machines and a colleague's on the same network, not for the
internet: reaching a machine elsewhere is what SFTP is for.

### 9.1 Identity

- Every installation has an **ID**: nine decimal digits, chosen at random the first time and
  kept in `link-id` in the configuration folder, shown as `123 456 789` — a number one reads
  out over the phone. It names a machine; it is not a secret, and knowing it gives nothing
  without the other side's yes.
- Beside it the installation makes a **key pair** (ECDSA P-256, through `ring`, which is
  already in the binary) and a self-signed certificate for it (`rcgen`), kept in the same
  folder as `link-key.der` (readable by the user alone) and `link-cert.der`. The certificate's
  SHA-256 is the machine's *fingerprint*; the ID is only how it is found. Nothing is written
  until the Link is first used, to call or to accept calls.

### 9.2 Off until asked for

Accepting calls is off by default: a FinalCommander nobody set up answers no one. It is
turned on by *Commands → Link: accept calls on/off* (`net.link.accept`), which shares the
active panel's folder, or at start by `link.accept = true` with the folder in `link.share`.
While on, it listens on a TCP port of the system's choosing and on UDP **47831** for
discovery; it stops when turned off or when the program ends. `link.name` is the name callers
see (empty: the machine's own). Calling another machine needs nothing turned on.

### 9.3 Finding a machine

- A Link machine is a **netbox site** like an SFTP or FTP one: protocol *Link*, the host is
  the other machine's ID (spaced or not), the user is the name of the folder it shares —
  empty for the one it offers first.
- Opening it sends a UDP broadcast `FCMD-LINK/1 who <id>` — to the all-ones address and to
  the /24 broadcast of the network the default route leaves by, because Windows sends the
  all-ones one out of a single network when there are several (WSL, VirtualBox, a VPN); a
  machine that accepts calls and has that ID answers to the sender alone with
  `FCMD-LINK/1 here <id> <tcp port> <name>`. No answer in two seconds is said so, with the
  reasons most likely: the Link is not on there, or the machine is on another network.
- **By address.** No broadcast crosses from one network to another — a second router, a
  Wi-Fi kept apart from the wired network — so the host may be the other machine's IP address
  instead of its ID, and the call goes straight to its TCP port (the site's port, 47831 by
  default). The called side listens on 47831 unless `link.port` says otherwise or another
  program holds it, and its status line shows its address beside its ID. The fingerprint is
  then kept under the ID the machine gives in its hello.
- **Private addresses only**, at both ends: RFC 1918, link-local, IPv6 unique-local and
  link-local, and loopback (the tests). A packet or a connection from anything else is dropped
  unread.

### 9.4 A call, and the person who says yes

1. The caller opens a TLS 1.3 connection (`rustls`, already in the binary), each side showing
   its own certificate; neither trusts a certificate authority — each takes the other's
   fingerprint as what it will check, and the handshake's signature proves the key.
2. Both sides derive **six digits** from the two fingerprints. The caller's status line shows
   them while it waits — `calling 123456789: the code on its screen must be 042 917` — and the
   called side's dialog shows the same six. One comparison, by the person who answers, on the
   phone or across the room: a machine in the middle would make them differ.
3. The called side's dialog opens over the panels (a call that arrives over an editor or
   another dialog waits until the panels are back): who is calling (name, ID, address), the
   folder asked for, and the code. Its buttons are *Accept* and *Cancel*, and the lit one is
   *Cancel*: the dialog may open while somebody is typing, and an `Enter` meant for the
   command line, or a `y` of a word, refuses rather than lets a stranger in. Refusing tells the
   caller at once; no answer in sixty seconds is a refusal, and the dialog goes away.
4. The caller keeps the fingerprint of every machine it has reached, in `link-known` beside
   the identity; a later call that brings a different one is refused, naming the file, so a
   reinstalled machine is a line the person removes on purpose.
5. While accepting calls the called side shows `LINK` in the corner of its status line, with
   the number of callers reading it (`LINK 1`), and says on the status line who began and who
   left. `Ctrl+Alt+L` on the panels (*Commands → Link: hang up*, `net.link.hangup`) ends every
   session at once; turning the Link off does too.

### 9.5 The PIN, for one's own machines

`fcmd --link-pin` sets a PIN (at least six characters, asked twice without being shown; an
empty one removes it). A caller that gives it is let in without the dialog, read only. On the
caller's side the PIN is the netbox session's password: authentication *ask*, and it is asked
for when the session is opened, like any password.

The PIN never crosses the network:

1. The caller's ask says it has a PIN. The called side answers with the salt it keeps — or
   with none when no PIN is set here, and the call then goes to the person as in §9.4 — or
   with a refusal while the caller's address is locked out.
2. Both sides hold `PBKDF2-HMAC-SHA256(PIN, salt, 100 000 rounds)`: the caller computes it,
   the called side keeps it. That value, not the PIN, is what `link-pin` beside the identity
   holds, readable by the user alone.
3. They run **SPAKE2** (`spake2`, RustCrypto, MIT OR Apache-2.0, on Ed25519) with it, the
   caller's fingerprint as identity A and the called side's as identity B: inside the TLS
   session, and bound to the two machines, so a listener learns nothing and a machine in the
   middle gets one guess per call.
4. Each side sends an HMAC-SHA256 of a label of its own under the key SPAKE2 gave — the caller
   first. A wrong PIN shows as a caller's proof that does not check: the call is refused,
   `wrong PIN`. The caller checks the called side's proof in turn, so a machine that does not
   hold the PIN cannot pretend to have let it in.
5. Five wrong PINs from one address lock it out for ten minutes, counted for as long as the
   server runs.

The PIN is read at every call, so `--link-pin` counts from the next one without a restart.
Both the panels' Link (§9.2) and the one without a screen (§9.10) honour it.

### 9.6 What is shared

One folder, read only, named after its last component: the active panel's folder when the
Link is turned on from the panels, or `link.share`. A panel that is not on a folder of this
computer shares nothing, and says so. A path from the caller is resolved under the share and
refused if it climbs out — `..`, an absolute path, or a symbolic link that leads outside — on
the called side, whatever the caller sends.

### 9.7 The protocol

Over the TLS stream, frames of a kind byte, a length (four bytes, big-endian) and that many
bytes: JSON for every message, raw bytes for a file's contents. A frame over 1 MiB ends the
connection. Each side first sends `{version, id, name}`; the caller then asks for a share and
a mode, and the called side answers yes (with the mode granted) or no with a reason. After
that, requests carry a number and an operation — `read_dir`, `stat`, `read_link`,
`canonicalize`, `open`, `read` (up to 256 KiB at an offset, answered by a data frame),
`close` — and the answer carries the same number. The writing operations are in the protocol
already (`create_dir`, `remove_file`, `remove_dir`, `rename`, `set_meta`, `create`, `write`,
`commit`) and **read only is enforced by the called side**: a read-only session refuses every
one of them there, whatever a modified caller sends.

### 9.8 On the caller's side

The provider is `link://<share>@<id>:47831/path`, a `RemoteFs` like SFTP's (§3): the panel
lists it, `F3` views, `F5` copies from it, find and compare read it. The session is read only,
so the panel's writing keys are refused as on any read-only provider.

### 9.9 Built in steps

1. Done: identity, discovery, the call and its dialog, the six digits, TLS, the known
   fingerprints, a read-only share, the provider on the caller's side, Link sites in the
   netbox, the status line's corner and its key.
2. Done: the PIN with SPAKE2 (§9.5) and the Link without a screen (§9.10).
3. Next: read and write, a list of shares, the machines met before on the called side, and
   *Find on the network* in the netbox (`who *`).

Tested with two instances in one process on loopback: a call refused, one accepted whose
writes are refused at the called end, a path that climbs out, the discovery, a hang-up from
the called side, and a call from the netbox's dialer through the dialog's answer to a
listing. The PIN: the right one lets a caller in without the person, a wrong one is refused
and counted, the fifth locks the address out, and a PIN given to a machine without one goes
to its person.

### 9.10 Without a screen: `fcmd --link-serve`

For a machine nobody sits at — a router with a USB stick, a home server, a Raspberry Pi —
`fcmd --link-serve [FOLDER]` accepts calls with no terminal taken over, until the process is
stopped. The folder is the path given, or `link.share`; it is offered read only, under its
own name.

- **The PIN or nothing.** There is no person to answer, so a caller without the PIN is turned
  away at once and told why, and the program will not start until a PIN is set.
- **What it prints**: the ID, the name and the TCP port first, then one line per call with
  the time, the caller's name, ID and address — refused (no PIN, wrong PIN, locked out), in,
  left. On a router that is the system log (`logread`), under systemd the journal.
- `link.port` fixes the TCP port (0, the default, is 47831 when free and any port otherwise;
  callers on the same network learn it from the broadcast), so that a firewall can be opened
  for it and for UDP 47831. It applies to the panels' Link too.
- `packaging/openwrt/fcmd-link` is a procd service for `/etc/init.d/`, and
  `packaging/systemd/fcmd-link.service` a systemd user service; both run `--link-serve` and
  start it again if it stops. The compact build has the Link, so a router's small archive
  serves too.
