//! A Windows Installer package (`.msi`) as a folder.
//!
//! An installer is a compound file (`cfb.rs`) holding a small relational database and the
//! streams the database refers to. Three things make it less plain than that sounds:
//!
//! * **The stream names are packed.** A compound file allows 31 characters for a name and a
//!   table is called `MsiAssemblyName`, so Windows Installer writes two characters of its
//!   64-letter alphabet (digits, letters, `.` and `_`) into one UTF-16 unit in the range
//!   U+3800–U+47FF, a single one into U+4800–U+483F, and puts U+4840 in front of a name that
//!   is a table. [`stream_name`] undoes it.
//! * **The tables are stored by column**, not by row: every row's first column, then every
//!   row's second. A cell is a 16- or 32-bit number with its sign bit flipped, or the number
//!   of a string in the pool that `_StringPool` and `_StringData` hold between them; what
//!   each column is comes from the table `_Columns`, itself stored the same way.
//! * **The files to install are in a cabinet**, usually a stream of the package, and named
//!   in it by the key of their row in the table `File` — `filE3A1…` rather than `app.exe`.
//!   The real name is in `File`, the folder in `Directory` by way of `Component`.
//!
//! What a reader sees: each cabinet as a folder, its files under the folders and names the
//! tables give them (or under the cabinet's own names where the tables say nothing); every
//! other stream as a file, a control character in its name written `[5]`; and the tables as
//! tab-separated text under `!Tables`. Read only.
//!
//! The cabinets are read by `cab.rs`, so what that cannot unpack — LZX, Quantum — is listed
//! here and refused when read, with the compressor's name; where a program on the machine
//! reads installers (`7z`, by the shipped table), such a package is handed to it whole
//! instead, as such a cabinet is (`Cache::read`). A package whose files lie beside
//! it, in a cabinet of their own or loose, has nothing of them inside to show.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Cursor, Read};
use std::path::Path;

use fcmd_core::{CancelToken, EntryKind};

use crate::archive::{normalise, ArcEntry};
use crate::cab;
use crate::cfb::{Cfb, Kind, ReadAt};
use crate::limits::Limits;
use crate::{ArcError, Result};

/// What stands in front of the name of a stream that is a table.
const TABLE_MARK: char = '\u{4840}';

/// The 64 characters a packed name is written in, in the order of their numbers.
const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._";

/// The most one table, or the string pool, may be and still be read: they are held whole.
/// The `File` table of a package of a hundred thousand files is about two megabytes.
const TABLE_CAP: u64 = 64 << 20;

/// How deep storages inside storages are followed.
const DEPTH: usize = 8;

/// The folder the tables are shown in.
const TABLES: &str = "!Tables";

/// Where an entry's bytes are, in the one number an [`ArcEntry`] keeps: the stream in the
/// top sixteen bits, and under it either a cabinet's own place (a folder number and an
/// offset, `cab.rs`) or one of the two marks below in the folder number's position. A
/// cabinet's real folder numbers stop at `0xFFFC`, so the marks collide with none.
const WHOLE_STREAM: u64 = 0xFFFF;
const TABLE_AS_TEXT: u64 = 0xFFFE;
const STREAM_SHIFT: u32 = 48;
const PLACE_MASK: u64 = (1 << STREAM_SHIFT) - 1;

fn place(stream: usize, within: u64) -> Option<u64> {
    (stream < 0xFFFF && within <= PLACE_MASK).then_some(((stream as u64) << STREAM_SHIFT) | within)
}

/// A stream's name as it was before Windows Installer packed it, and whether it is a table.
pub fn stream_name(raw: &str) -> (bool, String) {
    let table = raw.starts_with(TABLE_MARK);
    let mut out = String::with_capacity(raw.len() * 2);
    for c in raw.chars().skip(usize::from(table)) {
        match u32::from(c) {
            n @ 0x3800..=0x47FF => {
                let n = n - 0x3800;
                out.push(char::from(ALPHABET[(n & 0x3F) as usize]));
                out.push(char::from(ALPHABET[(n >> 6) as usize]));
            }
            n @ 0x4800..=0x483F => out.push(char::from(ALPHABET[(n - 0x4800) as usize])),
            _ => out.push(c),
        }
    }
    (table, out)
}

/// A name from inside the package as one name in a panel: nothing that would split it in
/// two or climb out, and a control character — `\u{5}SummaryInformation` starts with one —
/// written as its number in brackets, the way the tools that list these files write it.
fn shown(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '/' | '\\' => out.push('_'),
            c if c.is_control() => out.push_str(&format!("[{}]", u32::from(c))),
            c => out.push(c),
        }
    }
    match out.as_str() {
        "" => "(empty)".to_string(),
        "." | ".." => format!("({out})"),
        _ => out,
    }
}

/// `path`, or `path~2`, `path~3` when something is there already: two rows of `File` may
/// name the same file in the same folder, one for each condition it is installed under.
fn unique(path: String, taken: &mut HashSet<String>) -> String {
    let mut candidate = path.clone();
    let mut n = 2;
    while !taken.insert(candidate.clone()) {
        candidate = format!("{path}~{n}");
        n += 1;
    }
    candidate
}

fn le(bytes: &[u8], at: usize, width: usize) -> u32 {
    bytes.get(at..at + width).map_or(0, |b| {
        b.iter()
            .rev()
            .fold(0u32, |acc, byte| (acc << 8) | u32::from(*byte))
    })
}

/// The strings of the database, by number. Number 0 is "no string".
struct Pool {
    strings: Vec<String>,
    /// Are the numbers three bytes wide in the tables, rather than two? A package with more
    /// than 65 535 strings says so in the top bit of its code page.
    wide: bool,
}

impl Pool {
    /// `index` is `_StringPool` — a code page, then a length and a use count for each
    /// string — and `data` is `_StringData`, the strings end to end with nothing between.
    fn read(index: &[u8], data: &[u8]) -> Pool {
        let page = le(index, 0, 4);
        let wide = page & 0x8000_0000 != 0;
        // Code page 0 is "neutral": ASCII, which every Windows page reads alike.
        let decoder = match page & 0x7FFF_FFFF {
            0 => encoding_rs::WINDOWS_1252,
            cp => crate::rtf::code_page(cp),
        };
        let mut strings = vec![String::new()];
        let count = index.len() / 4;
        let (mut i, mut at) = (1, 0usize);
        while i < count {
            let mut len = le(index, i * 4, 2) as usize;
            let uses = le(index, i * 4 + 2, 2) as usize;
            i += 1;
            // A string of 64 KiB or more takes two places: an empty one whose use count is
            // the high half of the length, and then its own with the low half.
            if len == 0 && uses != 0 && i < count {
                len = (uses << 16) | le(index, i * 4, 2) as usize;
                i += 1;
            }
            let Some(bytes) = at.checked_add(len).and_then(|end| data.get(at..end)) else {
                break;
            };
            strings.push(decoder.decode_without_bom_handling(bytes).0.into_owned());
            at += len;
        }
        Pool { strings, wide }
    }
}

const VALID: u16 = 0x0100;
const STRING: u16 = 0x0800;
const NULLABLE: u16 = 0x1000;

/// One column of a table: its name and the bits `_Columns` gives for its type.
struct Column {
    name: String,
    kind: u16,
}

impl Column {
    /// A column whose value is a stream of the package, named after the table and the row's
    /// keys; the cell only says whether there is one.
    fn is_binary(&self) -> bool {
        self.kind & !NULLABLE == STRING | VALID
    }

    fn is_string(&self) -> bool {
        self.kind & STRING != 0 && !self.is_binary()
    }

    /// How many bytes a cell of this column takes, or `None` for a type nobody documented.
    fn width(&self, wide: bool) -> Option<usize> {
        if self.is_binary() {
            Some(2)
        } else if self.is_string() {
            Some(if wide { 3 } else { 2 })
        } else {
            match self.kind & 0xFF {
                0..=2 => Some(2),
                4 => Some(4),
                _ => None,
            }
        }
    }
}

struct Table {
    name: String,
    /// The stream its rows are in.
    stream: usize,
    columns: Vec<Column>,
}

/// The database of a package: its strings, and what each table's columns are.
struct Database {
    pool: Pool,
    tables: Vec<Table>,
}

enum Cell<'a> {
    Null,
    Int(i32),
    Text(&'a str),
    /// A stream is there; its bytes are not in the table.
    Binary,
}

/// The rows of one table, read out of its stream a cell at a time.
struct Rows<'a> {
    pool: &'a Pool,
    columns: &'a [Column],
    bytes: Vec<u8>,
    count: usize,
    /// How wide each column's cells are, and how many cell-widths come before it.
    widths: Vec<usize>,
    before: Vec<usize>,
}

impl<'a> Rows<'a> {
    fn new(pool: &'a Pool, columns: &'a [Column], bytes: Vec<u8>) -> Option<Rows<'a>> {
        let widths: Vec<usize> = columns
            .iter()
            .map(|c| c.width(pool.wide))
            .collect::<Option<_>>()?;
        let row: usize = widths.iter().sum();
        let count = bytes.len().checked_div(row).unwrap_or(0);
        let mut before = Vec::with_capacity(widths.len());
        let mut sum = 0;
        for w in &widths {
            before.push(sum);
            sum += w;
        }
        Some(Rows {
            pool,
            columns,
            bytes,
            count,
            widths,
            before,
        })
    }

    fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name == name)
    }

    fn cell(&self, row: usize, column: usize) -> Cell<'_> {
        let (Some(col), Some(&width)) = (self.columns.get(column), self.widths.get(column)) else {
            return Cell::Null;
        };
        // By column: all of the first column's cells, then all of the second's.
        let raw = le(
            &self.bytes,
            self.before[column] * self.count + row * width,
            width,
        );
        if raw == 0 {
            return Cell::Null;
        }
        if col.is_binary() {
            Cell::Binary
        } else if col.is_string() {
            self.pool
                .strings
                .get(raw as usize)
                .map_or(Cell::Null, |s| Cell::Text(s))
        } else if width == 2 {
            Cell::Int(i32::from((raw as u16 ^ 0x8000) as i16))
        } else {
            Cell::Int((raw ^ 0x8000_0000) as i32)
        }
    }

    fn text(&self, row: usize, column: Option<usize>) -> Option<&str> {
        match self.cell(row, column?) {
            Cell::Text(s) => Some(s),
            _ => None,
        }
    }

    /// The table as tab-separated text, a heading first. A tab, a line end or a backslash
    /// inside a value is written `\t`, `\n`, `\r`, `\\`, so a row stays a line.
    fn tsv(&self) -> Vec<u8> {
        let mut out = String::new();
        let heading: Vec<&str> = self.columns.iter().map(|c| c.name.as_str()).collect();
        out.push_str(&heading.join("\t"));
        out.push('\n');
        for row in 0..self.count {
            for column in 0..self.columns.len() {
                if column > 0 {
                    out.push('\t');
                }
                match self.cell(row, column) {
                    Cell::Null => {}
                    Cell::Int(n) => out.push_str(&n.to_string()),
                    Cell::Binary => out.push_str("[stream]"),
                    Cell::Text(s) => {
                        for c in s.chars() {
                            match c {
                                '\t' => out.push_str("\\t"),
                                '\n' => out.push_str("\\n"),
                                '\r' => out.push_str("\\r"),
                                '\\' => out.push_str("\\\\"),
                                c => out.push(c),
                            }
                        }
                    }
                }
            }
            out.push('\n');
        }
        out.into_bytes()
    }
}

/// The two tables that say what the others are, whose own columns are fixed.
fn catalogue(name: &str) -> Option<Vec<Column>> {
    let column = |name: &str, kind: u16| Column {
        name: name.to_string(),
        kind,
    };
    match name {
        "_Tables" => Some(vec![column("Name", 0x2D40)]),
        "_Columns" => Some(vec![
            column("Table", 0x2D40),
            column("Number", 0x2502),
            column("Name", 0x0D40),
            column("Type", 0x0502),
        ]),
        _ => None,
    }
}

impl Database {
    /// The database of the package, or `None` for a compound file that has none — which is
    /// then only its streams.
    fn read(cfb: &Cfb, src: &mut dyn ReadAt) -> Option<Database> {
        let mut streams: BTreeMap<String, usize> = BTreeMap::new();
        for index in cfb.children(cfb.root()) {
            let entry = cfb.entry(index)?;
            if entry.kind == Kind::Stream {
                if let (true, name) = stream_name(&entry.name) {
                    streams.entry(name).or_insert(index);
                }
            }
        }
        let bytes = |src: &mut dyn ReadAt, name: &str| -> Option<Vec<u8>> {
            cfb.read(src, *streams.get(name)?, TABLE_CAP).ok()
        };
        let pool = Pool::read(&bytes(src, "_StringPool")?, &bytes(src, "_StringData")?);

        // `_Columns`: one row for each column of each table, in no promised order.
        let mut columns: BTreeMap<String, Vec<(i32, Column)>> = BTreeMap::new();
        if let Some(raw) = bytes(src, "_Columns") {
            let own = catalogue("_Columns")?;
            let rows = Rows::new(&pool, &own, raw)?;
            for row in 0..rows.count {
                let (Some(table), Cell::Int(number), Some(name), Cell::Int(kind)) = (
                    rows.text(row, Some(0)),
                    rows.cell(row, 1),
                    rows.text(row, Some(2)),
                    rows.cell(row, 3),
                ) else {
                    continue;
                };
                columns.entry(table.to_string()).or_default().push((
                    number,
                    Column {
                        name: name.to_string(),
                        kind: kind as u16,
                    },
                ));
            }
        }
        let mut tables = Vec::new();
        for (name, &stream) in &streams {
            let found = match catalogue(name) {
                Some(fixed) => fixed,
                None => {
                    let Some(mut listed) = columns.remove(name) else {
                        continue;
                    };
                    listed.sort_by_key(|(number, _)| *number);
                    listed.into_iter().map(|(_, column)| column).collect()
                }
            };
            tables.push(Table {
                name: name.clone(),
                stream,
                columns: found,
            });
        }
        Some(Database { pool, tables })
    }

    fn rows(&self, cfb: &Cfb, src: &mut dyn ReadAt, table: &str) -> Option<Rows<'_>> {
        let table = self.tables.iter().find(|t| t.name == table)?;
        self.rows_of(cfb, src, table)
    }

    fn rows_of<'a>(
        &'a self,
        cfb: &Cfb,
        src: &mut dyn ReadAt,
        table: &'a Table,
    ) -> Option<Rows<'a>> {
        let bytes = cfb.read(src, table.stream, TABLE_CAP).ok()?;
        Rows::new(&self.pool, &table.columns, bytes)
    }

    /// Where each file is installed, by the key of its row in `File` — which is its name in
    /// the cabinet: `ProgramFilesFolder/Acme/app.exe`.
    fn installed_names(&self, cfb: &Cfb, src: &mut dyn ReadAt) -> HashMap<String, String> {
        let mut out = HashMap::new();
        let Some(files) = self.rows(cfb, src, "File") else {
            return out;
        };
        // Directory: its key, the directory it is in, and `target:source` names of which
        // each may be `short|long`.
        let mut directories: HashMap<String, (Option<String>, String)> = HashMap::new();
        if let Some(rows) = self.rows(cfb, src, "Directory") {
            let (key, parent, name) = (
                rows.column("Directory"),
                rows.column("Directory_Parent"),
                rows.column("DefaultDir"),
            );
            for row in 0..rows.count {
                if let Some(k) = rows.text(row, key) {
                    directories.insert(
                        k.to_string(),
                        (
                            rows.text(row, parent).map(str::to_string),
                            rows.text(row, name).unwrap_or(".").to_string(),
                        ),
                    );
                }
            }
        }
        let mut components: HashMap<String, String> = HashMap::new();
        if let Some(rows) = self.rows(cfb, src, "Component") {
            let (key, directory) = (rows.column("Component"), rows.column("Directory_"));
            for row in 0..rows.count {
                if let (Some(k), Some(d)) = (rows.text(row, key), rows.text(row, directory)) {
                    components.insert(k.to_string(), d.to_string());
                }
            }
        }
        let (key, component, name) = (
            files.column("File"),
            files.column("Component_"),
            files.column("FileName"),
        );
        for row in 0..files.count {
            let (Some(k), Some(n)) = (files.text(row, key), files.text(row, name)) else {
                continue;
            };
            let mut parts = files
                .text(row, component)
                .and_then(|c| components.get(c))
                .map(|d| folders(&directories, d))
                .unwrap_or_default();
            parts.push(shown(long_name(n)));
            out.insert(k.to_string(), parts.join("/"));
        }
        out
    }
}

/// The long half of `short|long`, or the whole of a name that has only one.
fn long_name(name: &str) -> &str {
    name.rsplit('|').next().unwrap_or(name)
}

/// The folders above a file, outermost first.
///
/// The root of the tree (`TARGETDIR`, whose name is `SourceDir`) is where the installer is
/// told to install and has no name worth showing. A directory called `.` is its parent
/// under another key — except straight under the root, where it is one of the folders
/// Windows names at install time (`ProgramFilesFolder`), and its key is the only name it has.
fn folders(directories: &HashMap<String, (Option<String>, String)>, start: &str) -> Vec<String> {
    let is_root = |key: &str| {
        directories
            .get(key)
            .is_none_or(|(parent, _)| parent.as_deref().is_none_or(|p| p == key))
    };
    let mut parts = Vec::new();
    let mut at = start;
    // Bounded, because a table can say that two directories are each inside the other.
    for _ in 0..64 {
        let Some((Some(parent), names)) = directories.get(at) else {
            break;
        };
        if parent == at {
            break;
        }
        let target = long_name(names.split(':').next().unwrap_or(names));
        if !target.is_empty() && target != "." {
            parts.push(shown(target));
        } else if is_root(parent) {
            parts.push(shown(at));
        }
        at = parent;
    }
    parts.reverse();
    parts
}

fn broken(name: &str, reason: impl std::fmt::Display) -> ArcError {
    ArcError::Broken {
        path: name.to_string(),
        reason: reason.to_string(),
    }
}

fn open(path: &Path, name: &str) -> Result<File> {
    File::open(path).map_err(|e| ArcError::Io {
        path: name.to_string(),
        source: e,
    })
}

/// Does this stream start the way a cabinet does?
fn is_cabinet(cfb: &Cfb, src: &mut dyn ReadAt, index: usize) -> bool {
    // A stream too small for a cabinet's header is not asked: reading four bytes of it
    // would still mean walking its chain.
    cfb.entry(index).is_some_and(|e| e.size >= 36)
        && cfb
            .stream(Borrowed(src), index)
            .ok()
            .and_then(|mut stream| {
                let mut magic = [0u8; 4];
                stream.read_exact(&mut magic).ok().map(|()| magic)
            })
            .is_some_and(|magic| magic == cab::MAGIC)
}

/// A source lent for one question, where [`Cfb::stream`] wants one of its own.
struct Borrowed<'a>(&'a mut dyn ReadAt);

impl ReadAt for Borrowed<'_> {
    fn read_at(&mut self, offset: u64, len: usize) -> Vec<u8> {
        self.0.read_at(offset, len)
    }

    fn size(&mut self) -> u64 {
        self.0.size()
    }
}

pub(crate) fn index(
    path: &Path,
    name: &str,
    limits: &Limits,
    cancel: &CancelToken,
) -> Result<cab::Index> {
    let mut file = open(path, name)?;
    let mtime = file.metadata().and_then(|m| m.modified()).ok();
    let cfb = Cfb::open(&mut file, limits.entries).map_err(|reason| broken(name, reason))?;
    let database = Database::read(&cfb, &mut file);
    let installed = database
        .as_ref()
        .map(|db| db.installed_names(&cfb, &mut file))
        .unwrap_or_default();
    // A cabinet's names are matched to the table's keys without case, as the installer
    // itself matches them.
    let folded: HashMap<String, &String> = installed
        .iter()
        .map(|(key, path)| (key.to_lowercase(), path))
        .collect();

    let mut out: Vec<ArcEntry> = Vec::new();
    // Why some of it cannot be read here, when that is so: a cabinet's own reason.
    let mut beyond: Option<String> = None;
    let mut taken: HashSet<String> = HashSet::new();
    let entry = |path: String, size: u64, kind: EntryKind, at: Option<u64>| ArcEntry {
        path,
        size,
        packed: None,
        mtime,
        mode: Some(if kind == EntryKind::Dir { 0o555 } else { 0o444 }),
        kind,
        link_target: None,
        at,
    };
    let full = |out: &Vec<ArcEntry>| -> Result<()> {
        if out.len() > limits.entries {
            return Err(ArcError::Refused {
                path: name.to_string(),
                reason: format!("it holds more than {} entries", limits.entries),
            });
        }
        Ok(())
    };

    let mut stack: Vec<(usize, String, usize)> = vec![(cfb.root(), String::new(), 0)];
    while let Some((storage, prefix, depth)) = stack.pop() {
        for index in cfb.children(storage) {
            if cancel.is_cancelled() {
                return Err(ArcError::Cancelled);
            }
            let Some(found) = cfb.entry(index) else {
                continue;
            };
            let (table, decoded) = stream_name(&found.name);
            match found.kind {
                Kind::Root => {}
                Kind::Storage => {
                    if depth < DEPTH {
                        let inner = unique(format!("{prefix}/{}", shown(&decoded)), &mut taken);
                        out.push(entry(inner.clone(), 0, EntryKind::Dir, None));
                        stack.push((index, inner, depth + 1));
                    }
                }
                // The tables of a database that could be read are shown as text, below.
                Kind::Stream if table && depth == 0 && database.is_some() => {}
                Kind::Stream => {
                    let leaf = if table {
                        format!("!{decoded}")
                    } else {
                        decoded
                    };
                    let inner = unique(format!("{prefix}/{}", shown(&leaf)), &mut taken);
                    let listed = is_cabinet(&cfb, &mut file, index)
                        .then(|| {
                            let stream = cfb.stream(open(path, name).ok()?, index).ok()?;
                            cab::index_from(&mut BufReader::new(stream), name, limits, cancel).ok()
                        })
                        .flatten();
                    let Some(listed) = listed else {
                        // Any other stream, and a cabinet whose tables cannot be read:
                        // the bytes, as they are.
                        let at = place(index, WHOLE_STREAM << 32);
                        out.push(entry(inner, found.size, EntryKind::File, at));
                        continue;
                    };
                    if cancel.is_cancelled() {
                        return Err(ArcError::Cancelled);
                    }
                    out.push(entry(inner.clone(), 0, EntryKind::Dir, None));
                    if beyond.is_none() {
                        beyond = listed.beyond;
                    }
                    for member in listed.entries {
                        let key = member.path.trim_start_matches('/');
                        let real = installed
                            .get(key)
                            .or_else(|| folded.get(&key.to_lowercase()).copied())
                            .map_or(key, |p| p.as_str());
                        let at_path = unique(normalise(&format!("{inner}/{real}")), &mut taken);
                        out.push(ArcEntry {
                            path: at_path,
                            size: member.size,
                            packed: None,
                            // The cabinet's own date for the file, which is the file's.
                            mtime: member.mtime.or(mtime),
                            mode: None,
                            kind: EntryKind::File,
                            link_target: None,
                            at: member.at.and_then(|at| place(index, at)),
                        });
                    }
                }
            }
            full(&out)?;
        }
    }

    if let Some(db) = &database {
        for table in &db.tables {
            if cancel.is_cancelled() {
                return Err(ArcError::Cancelled);
            }
            let Some(rows) = db.rows_of(&cfb, &mut file, table) else {
                continue;
            };
            let inner = unique(format!("/{TABLES}/{}.tsv", shown(&table.name)), &mut taken);
            let at = place(table.stream, TABLE_AS_TEXT << 32);
            out.push(entry(inner, rows.tsv().len() as u64, EntryKind::File, at));
        }
        full(&out)?;
    }
    Ok(cab::Index {
        entries: out,
        beyond,
    })
}

/// One entry, opened for reading.
pub(crate) enum Opened {
    /// A slice of a cabinet's folder: the stream it is in, and how far into it.
    Cabinet(cab::FolderReader, u64),
    /// Bytes that are the entry from their first to their last.
    Plain(Box<dyn Read>),
}

/// The entry the index put at `at`.
pub(crate) fn open_entry(path: &Path, name: &str, at: u64) -> Result<Opened> {
    let mut file = open(path, name)?;
    let cfb = Cfb::open(&mut file, usize::MAX).map_err(|reason| broken(name, reason))?;
    let stream = (at >> STREAM_SHIFT) as usize;
    let within = at & PLACE_MASK;
    match within >> 32 {
        WHOLE_STREAM => {
            let stream = cfb.stream(file, stream).map_err(|r| broken(name, r))?;
            Ok(Opened::Plain(Box::new(BufReader::with_capacity(
                64 * 1024,
                stream,
            ))))
        }
        TABLE_AS_TEXT => {
            let text = Database::read(&cfb, &mut file)
                .and_then(|db| {
                    let table = db.tables.iter().find(|t| t.stream == stream)?;
                    Some(db.rows_of(&cfb, &mut file, table)?.tsv())
                })
                .ok_or_else(|| broken(name, "the table is not there any more"))?;
            Ok(Opened::Plain(Box::new(Cursor::new(text))))
        }
        _ => {
            let stream = cfb.stream(file, stream).map_err(|r| broken(name, r))?;
            let (folder, offset) = cab::folder_from(Box::new(stream), name, within)?;
            Ok(Opened::Cabinet(folder, offset))
        }
    }
}

/// Packages written for the tests: no `.msi` fixture exists, and one built here says in
/// the test what it holds.
#[cfg(test)]
pub(crate) mod build {
    use super::*;
    use crate::cfb::build::{stream, Item};

    /// The packing [`stream_name`] undoes.
    pub(crate) fn packed_name(name: &str, table: bool) -> String {
        let number = |c: char| ALPHABET.iter().position(|a| char::from(*a) == c);
        let mut out = String::new();
        if table {
            out.push(TABLE_MARK);
        }
        let chars: Vec<char> = name.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let Some(first) = number(chars[i]) else {
                out.push(chars[i]);
                i += 1;
                continue;
            };
            match chars.get(i + 1).copied().and_then(number) {
                Some(second) => {
                    out.push(
                        char::from_u32(0x3800 + first as u32 + ((second as u32) << 6)).unwrap(),
                    );
                    i += 2;
                }
                None => {
                    out.push(char::from_u32(0x4800 + first as u32).unwrap());
                    i += 1;
                }
            }
        }
        out
    }

    #[derive(Clone)]
    pub(crate) enum Val {
        Null,
        Int(i32),
        Str(&'static str),
    }

    /// A key that is a string, a string, a 16-bit and a 32-bit number, and a stream.
    pub(crate) const KEY: u16 = 0x2D48;
    pub(crate) const TEXT: u16 = 0x1DFF;
    pub(crate) const SHORT: u16 = 0x1502;
    pub(crate) const LONG: u16 = 0x0104;
    pub(crate) const BINARY: u16 = 0x0900;

    pub(crate) struct Sheet {
        pub(crate) name: &'static str,
        pub(crate) columns: Vec<(&'static str, u16)>,
        pub(crate) rows: Vec<Vec<Val>>,
    }

    /// The streams of a database holding `sheets`, with string numbers two bytes wide or
    /// three.
    pub(crate) fn database(sheets: &[Sheet], wide: bool) -> Vec<Item> {
        let mut strings: Vec<String> = Vec::new();
        let mut number = |s: &str| -> u32 {
            match strings.iter().position(|k| k == s) {
                Some(i) => i as u32 + 1,
                None => {
                    strings.push(s.to_string());
                    strings.len() as u32
                }
            }
        };
        let width = |kind: u16| {
            Column {
                name: String::new(),
                kind,
            }
            .width(wide)
            .unwrap()
        };
        // A table by column, each cell already a number.
        let lay = |columns: &[u16], rows: &[Vec<u32>]| -> Vec<u8> {
            let mut out = Vec::new();
            for (c, kind) in columns.iter().enumerate() {
                for row in rows {
                    out.extend_from_slice(&row[c].to_le_bytes()[..width(*kind)]);
                }
            }
            out
        };
        let mut items = Vec::new();
        let mut names: Vec<Vec<u32>> = Vec::new();
        let mut columns: Vec<Vec<u32>> = Vec::new();
        for sheet in sheets {
            names.push(vec![number(sheet.name)]);
            for (i, (name, kind)) in sheet.columns.iter().enumerate() {
                columns.push(vec![
                    number(sheet.name),
                    u32::from((i as u16 + 1) ^ 0x8000),
                    number(name),
                    u32::from(*kind ^ 0x8000),
                ]);
            }
            let kinds: Vec<u16> = sheet.columns.iter().map(|(_, kind)| *kind).collect();
            let rows: Vec<Vec<u32>> = sheet
                .rows
                .iter()
                .map(|row| {
                    row.iter()
                        .zip(&kinds)
                        .map(|(value, kind)| match value {
                            Val::Null => 0,
                            Val::Str(s) => number(s),
                            Val::Int(n) if width(*kind) == 2 => u32::from(*n as u16 ^ 0x8000),
                            Val::Int(n) => *n as u32 ^ 0x8000_0000,
                        })
                        .collect()
                })
                .collect();
            items.push(stream(&packed_name(sheet.name, true), &lay(&kinds, &rows)));
        }
        items.push(stream(&packed_name("_Tables", true), &lay(&[KEY], &names)));
        items.push(stream(
            &packed_name("_Columns", true),
            &lay(&[KEY, SHORT, TEXT, SHORT], &columns),
        ));
        // UTF-8, and the top bit for three-byte string numbers.
        let mut pool = Vec::new();
        pool.extend_from_slice(&(65001u32 | if wide { 0x8000_0000 } else { 0 }).to_le_bytes());
        let mut data = Vec::new();
        for s in &strings {
            pool.extend_from_slice(&(s.len() as u16).to_le_bytes());
            pool.extend_from_slice(&1u16.to_le_bytes());
            data.extend_from_slice(s.as_bytes());
        }
        items.push(stream(&packed_name("_StringPool", true), &pool));
        items.push(stream(&packed_name("_StringData", true), &data));
        items
    }
}

#[cfg(test)]
mod tests {
    use super::build::*;
    use super::*;
    use crate::cab::tests::{cabinet, noise, Member, Unit};
    use crate::cfb::build::{file, storage, stream};
    use crate::{Archive, Format};

    fn s(text: &'static str) -> Val {
        Val::Str(text)
    }

    /// The three tables that say where a file goes, for a package that installs
    /// `Acme/app.exe` and `Acme/docs/Caffè.txt` under Program Files.
    fn sheets() -> Vec<Sheet> {
        vec![
            Sheet {
                name: "Directory",
                columns: vec![
                    ("Directory", KEY),
                    ("Directory_Parent", TEXT),
                    ("DefaultDir", TEXT),
                ],
                rows: vec![
                    vec![s("TARGETDIR"), Val::Null, s("SourceDir")],
                    vec![s("ProgramFilesFolder"), s("TARGETDIR"), s(".")],
                    vec![s("INSTALLDIR"), s("ProgramFilesFolder"), s("ACME~1|Acme")],
                    vec![s("SAME"), s("INSTALLDIR"), s(".")],
                    vec![s("DOCS"), s("SAME"), s("docs:srcdocs")],
                ],
            },
            Sheet {
                name: "Component",
                columns: vec![
                    ("Component", KEY),
                    ("ComponentId", TEXT),
                    ("Directory_", TEXT),
                ],
                rows: vec![
                    vec![s("c_app"), Val::Null, s("INSTALLDIR")],
                    vec![s("c_docs"), Val::Null, s("DOCS")],
                ],
            },
            Sheet {
                name: "File",
                columns: vec![
                    ("File", KEY),
                    ("Component_", TEXT),
                    ("FileName", TEXT),
                    ("FileSize", LONG),
                    ("Sequence", SHORT),
                ],
                rows: vec![
                    vec![
                        s("f_app"),
                        s("c_app"),
                        s("APP.EXE|app.exe"),
                        Val::Int(70_000),
                        Val::Int(1),
                    ],
                    vec![
                        s("f_note"),
                        s("c_docs"),
                        s("CAFF~1.TXT|Caffè.txt"),
                        Val::Int(5),
                        Val::Int(2),
                    ],
                    vec![
                        s("f_twin"),
                        s("c_app"),
                        s("app.exe"),
                        Val::Int(-3),
                        Val::Null,
                    ],
                ],
            },
        ]
    }

    /// A cabinet of the three files the tables name and one they do not.
    fn files(method: u16, app: &[u8]) -> Vec<u8> {
        cabinet(&[Unit {
            method,
            members: vec![
                Member {
                    name: "f_app",
                    body: app,
                },
                Member {
                    name: "F_NOTE",
                    body: b"hello",
                },
                Member {
                    name: "f_twin",
                    body: b"two",
                },
                Member {
                    name: "stray.bin",
                    body: b"?",
                },
            ],
            blocks: None,
        }])
    }

    fn package(major: u16, wide: bool, cab: &[u8]) -> Vec<u8> {
        let mut items = database(&sheets(), wide);
        items.push(stream(&packed_name("Data1.cab", false), cab));
        items.push(stream("\u{5}SummaryInformation", b"properties"));
        items.push(stream(&packed_name("Icon.app.ico", false), b"an icon"));
        file(major, items)
    }

    fn write(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn open(path: &Path) -> Archive {
        Archive::open(path, &Limits::default(), &CancelToken::new()).expect("the package")
    }

    fn read(archive: &Archive, inner: &str) -> Vec<u8> {
        archive.read(inner, &CancelToken::new()).unwrap()
    }

    #[test]
    fn a_packed_stream_name_reads_as_what_it_says() {
        // `_Tables` as Windows Installer writes it: the mark, three pairs and a single.
        let written = "\u{4840}\u{3f7f}\u{4164}\u{422f}\u{4836}";
        assert_eq!(stream_name(written), (true, "_Tables".to_string()));
        assert_eq!(packed_name("_Tables", true), written);
        for name in [
            "File",
            "Data1.cab",
            "MsiAssemblyName",
            "a",
            "Binary.New_1",
            "x y",
        ] {
            for table in [false, true] {
                assert_eq!(
                    stream_name(&packed_name(name, table)),
                    (table, name.to_string())
                );
            }
        }
        // What was never packed is left as it is.
        assert_eq!(
            stream_name("\u{5}SummaryInformation"),
            (false, "\u{5}SummaryInformation".to_string())
        );
    }

    #[test]
    fn a_cabinet_is_a_folder_of_the_files_under_their_installed_names() {
        let dir = tempfile::tempdir().unwrap();
        // Long enough to cross a block, and for the cabinet to leave the mini-stream.
        let app = noise(70_000, 7);
        // Both sector sizes, both widths of string number, stored and packed.
        for (major, wide, method) in [(3, false, 1), (4, true, 1), (3, true, 0)] {
            let path = write(
                dir.path(),
                &format!("setup-{major}-{wide}-{method}.msi"),
                &package(major, wide, &files(method, &app)),
            );
            let archive = open(&path);
            assert_eq!(archive.format(), Some(Format::Msi));

            let mut root: Vec<String> = archive
                .list("/")
                .iter()
                .map(|e| e.name.to_string_lossy().into_owned())
                .collect();
            root.sort();
            assert_eq!(
                root,
                [
                    "!Tables",
                    "Data1.cab",
                    "Icon.app.ico",
                    "[5]SummaryInformation"
                ]
            );
            assert_eq!(
                archive.entry("/Data1.cab").map(|e| e.kind),
                Some(EntryKind::Dir)
            );

            let mut inside: Vec<&str> = archive
                .entries()
                .iter()
                .filter(|e| e.kind == EntryKind::File && e.path.starts_with("/Data1.cab/"))
                .map(|e| e.path.as_str())
                .collect();
            inside.sort();
            assert_eq!(
                inside,
                [
                    "/Data1.cab/ProgramFilesFolder/Acme/app.exe",
                    // The second row that names the same file in the same folder.
                    "/Data1.cab/ProgramFilesFolder/Acme/app.exe~2",
                    // `.` is its parent, and `target:source` is the target.
                    "/Data1.cab/ProgramFilesFolder/Acme/docs/Caffè.txt",
                    // Not in the table: the cabinet's own name for it.
                    "/Data1.cab/stray.bin",
                ]
            );
            let at = "/Data1.cab/ProgramFilesFolder/Acme";
            assert_eq!(
                archive.entry(&format!("{at}/app.exe")).unwrap().size,
                70_000
            );
            assert_eq!(read(&archive, &format!("{at}/app.exe")), app);
            assert_eq!(read(&archive, &format!("{at}/app.exe~2")), b"two");
            assert_eq!(read(&archive, &format!("{at}/docs/Caffè.txt")), b"hello");
            assert_eq!(read(&archive, "/Data1.cab/stray.bin"), b"?");

            // The other streams are files, as they are.
            assert_eq!(read(&archive, "/[5]SummaryInformation"), b"properties");
            assert_eq!(read(&archive, "/Icon.app.ico"), b"an icon");

            // And the whole of it comes out when it is tested.
            let report = archive
                .verify(&CancelToken::new(), &mut |_, _, _| {})
                .unwrap();
            assert!(report.is_whole(), "{:?}", report.bad);
        }
    }

    #[test]
    fn the_tables_are_tab_separated_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "setup.msi", &package(3, false, &files(0, b"x")));
        let archive = open(&path);
        let mut tables: Vec<String> = archive
            .list("/!Tables")
            .iter()
            .map(|e| e.name.to_string_lossy().into_owned())
            .collect();
        tables.sort();
        assert_eq!(
            tables,
            [
                "Component.tsv",
                "Directory.tsv",
                "File.tsv",
                "_Columns.tsv",
                "_Tables.tsv"
            ]
        );
        let text = String::from_utf8(read(&archive, "/!Tables/File.tsv")).unwrap();
        assert_eq!(
            text,
            "File\tComponent_\tFileName\tFileSize\tSequence\n\
             f_app\tc_app\tAPP.EXE|app.exe\t70000\t1\n\
             f_note\tc_docs\tCAFF~1.TXT|Caffè.txt\t5\t2\n\
             f_twin\tc_app\tapp.exe\t-3\t\n"
        );
        assert_eq!(
            archive.entry("/!Tables/File.tsv").unwrap().size,
            text.len() as u64,
            "the size listed is the size read"
        );
        let names = String::from_utf8(read(&archive, "/!Tables/_Tables.tsv")).unwrap();
        assert_eq!(names, "Name\nDirectory\nComponent\nFile\n");
    }

    #[test]
    fn a_value_that_is_a_stream_or_holds_a_tab_stays_one_cell() {
        let dir = tempfile::tempdir().unwrap();
        let mut items = database(
            &[Sheet {
                name: "Binary",
                columns: vec![("Name", KEY), ("Data", BINARY), ("Note", TEXT)],
                rows: vec![
                    vec![s("logo"), Val::Int(1), s("a\tb\\c\nd")],
                    vec![s("none"), Val::Null, Val::Null],
                ],
            }],
            false,
        );
        items.push(stream(&packed_name("Binary.logo", false), b"BM"));
        let path = write(dir.path(), "b.msi", &file(3, items));
        let archive = open(&path);
        assert_eq!(
            String::from_utf8(read(&archive, "/!Tables/Binary.tsv")).unwrap(),
            "Name\tData\tNote\nlogo\t[stream]\ta\\tb\\\\c\\nd\nnone\t\t\n"
        );
        assert_eq!(read(&archive, "/Binary.logo"), b"BM");
    }

    #[test]
    fn a_package_without_tables_is_its_cabinets_and_its_streams() {
        let dir = tempfile::tempdir().unwrap();
        let cab = files(1, b"program");
        let path = write(
            dir.path(),
            "bare.msi",
            &file(
                3,
                vec![
                    stream(&packed_name("media.cab", false), &cab),
                    stream(&packed_name("Lonely", true), b"\x01\x02"),
                    storage("Sub/1", vec![stream("inner", b"deep")]),
                ],
            ),
        );
        let archive = open(&path);
        let mut all: Vec<&str> = archive
            .entries()
            .iter()
            .filter(|e| e.kind == EntryKind::File)
            .map(|e| e.path.as_str())
            .collect();
        all.sort();
        assert_eq!(
            all,
            [
                // A table nothing describes is a stream like another, marked as 7-Zip marks it.
                "/!Lonely",
                "/Sub_1/inner",
                "/media.cab/F_NOTE",
                "/media.cab/f_app",
                "/media.cab/f_twin",
                "/media.cab/stray.bin",
            ]
        );
        assert_eq!(read(&archive, "/media.cab/f_app"), b"program");
        assert_eq!(read(&archive, "/Sub_1/inner"), b"deep");
        assert_eq!(read(&archive, "/!Lonely"), b"\x01\x02");
    }

    #[test]
    fn a_cabinet_packed_with_what_is_not_here_is_listed_and_refused_by_name() {
        let dir = tempfile::tempdir().unwrap();
        let cab = cabinet(&[Unit {
            method: 3,
            members: vec![Member {
                name: "f_app",
                body: &[0u8; 1000],
            }],
            blocks: Some(vec![(vec![0x5b, 0x80, 0x80, 0x8d], 1000)]),
        }]);
        let path = write(dir.path(), "lzx.msi", &package(3, false, &cab));
        let archive = open(&path);
        let inner = "/Data1.cab/ProgramFilesFolder/Acme/app.exe";
        assert_eq!(archive.entry(inner).unwrap().size, 1000);
        assert!(archive.beyond().unwrap().contains("LZX"));
        let refusal = archive
            .read(inner, &CancelToken::new())
            .unwrap_err()
            .to_string();
        assert!(refusal.contains("LZX"), "{refusal}");
    }

    #[test]
    fn directories_that_hold_each_other_end_somewhere() {
        let mut directories = HashMap::new();
        directories.insert("A".to_string(), (Some("B".to_string()), "a".to_string()));
        directories.insert("B".to_string(), (Some("A".to_string()), "b".to_string()));
        assert_eq!(folders(&directories, "A").len(), 64);
        assert!(folders(&directories, "nowhere").is_empty());
    }

    #[test]
    fn what_is_not_a_package_says_so_and_a_damaged_one_never_panics() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "text.msi", b"this is not an installer");
        let refusal = Archive::open(&path, &Limits::default(), &CancelToken::new())
            .unwrap_err()
            .to_string();
        assert!(refusal.contains("broken archive"), "{refusal}");

        let whole = package(3, false, &files(1, &noise(9_000, 3)));
        // Cut anywhere, and with rubbish anywhere: an error or a shorter listing.
        for cut in (0..whole.len()).step_by(97) {
            let path = write(dir.path(), "cut.msi", &whole[..cut]);
            if let Ok(archive) = Archive::open(&path, &Limits::default(), &CancelToken::new()) {
                for entry in archive.entries() {
                    if entry.kind == EntryKind::File {
                        let _ = archive.read(&entry.path, &CancelToken::new());
                    }
                }
            }
        }
        for at in (0..whole.len()).step_by(53) {
            let mut bytes = whole.clone();
            bytes[at] ^= 0xFF;
            let path = write(dir.path(), "bad.msi", &bytes);
            if let Ok(archive) = Archive::open(&path, &Limits::default(), &CancelToken::new()) {
                for entry in archive.entries() {
                    if entry.kind == EntryKind::File {
                        let _ = archive.read(&entry.path, &CancelToken::new());
                    }
                }
            }
        }
    }

    #[test]
    fn the_limit_on_entries_refuses_a_package_that_lists_too_many() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "many.msi", &package(3, false, &files(0, b"x")));
        let tight = Limits {
            entries: 3,
            ..Limits::default()
        };
        match Archive::open(&path, &tight, &CancelToken::new()) {
            Err(ArcError::Refused { .. }) | Err(ArcError::Broken { .. }) => {}
            other => panic!("{:?}", other.map(|a| a.entries().len())),
        }
    }
}
