//! Disc images: ISO 9660, and the files a compact disc is kept in.
//!
//! Two things are read here, one on top of the other.
//!
//! **The sector view.** A file system on a disc counts in sectors of 2048 bytes, and an image
//! does not always store them back to back. [`Layout`] says where logical sector 0 starts in
//! the file, how far apart the sectors are and where the 2048 bytes sit in each:
//!
//! * a plain `.iso` — 2048 bytes a sector, from the first byte of the file;
//! * raw sectors of 2352 bytes (CloneCD's `.img`, the `.bin` of a BIN/CUE pair): twelve bytes
//!   of sync, a four-byte header whose last byte is the mode, then the data — at byte 16 in
//!   Mode 1 and at byte 24 in Mode 2 Form 1, which has a subheader of eight bytes in front;
//! * 2336 bytes, a Mode 2 sector without its sync and header, the data after the subheader;
//! * 2448 bytes, a raw sector with its 96 bytes of subchannel after it;
//! * Nero's `.nrg`, which is one of the above with a list of chunks after the tracks and a
//!   footer at the very end that says where the list starts ([`nero_tracks`]).
//!
//! Which one a file is, is settled by looking for the primary volume descriptor — a byte of 1
//! and the letters `CD001` at logical sector 16 — in each place it could be ([`layout_of`]).
//! A raw sector that carries its sync says its own mode and is believed; everything else is
//! tried in turn. A file with no descriptor in any of those places is not a disc this reads,
//! which is how a floppy or a memory stick's `.img` is left alone: nothing is claimed that
//! was not found.
//!
//! **ISO 9660** over that view ([`index`]): the volume descriptors, then the directories from
//! the root down. A disc usually says its names more than once, and the best is taken:
//!
//! * *Rock Ridge*, when the root says so (`SP`) — the POSIX names (`NM`, continued through
//!   `CE`), the permission bits (`PX`), symbolic links (`SL`) and directories moved to keep
//!   the tree eight deep (`CL`, `RE`);
//! * else *Joliet*, a second tree with names in UCS-2;
//! * else the primary tree's own names, without the `;1` every file carries.
//!
//! A file in several extents is read when they follow one another on the disc, which is how
//! every mastering program writes one; scattered extents and interleaved files are left out,
//! and the index says so. A disc that also carries UDF says that too, because the UDF side may
//! hold more than the ISO 9660 one — a program that reads UDF is then the better reader, and
//! the cache hands the image to it where it is installed.
//!
//! Read only. Nothing is ever held in memory but one directory at a time: a file comes out by
//! seeking to its first sector and reading its length.

use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::{Duration, SystemTime};

use fcmd_core::{CancelToken, EntryKind};

use crate::archive::{days_from_civil, ArcEntry};
use crate::{ArcError, Limits, Result};

/// What the file system counts in.
const SECTOR: u64 = 2048;

/// A primary volume descriptor's first six bytes: its type, and the standard's name.
const PRIMARY: &[u8; 6] = b"\x01CD001";

/// What every raw sector begins with.
const SYNC: [u8; 12] = [0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0];

/// How far apart sectors can be in an image, the plain one first.
const STRIDES: [u64; 4] = [2048, 2352, 2336, 2448];

/// The lead-in a disc-at-once image keeps in front of its first track: two seconds.
const PREGAP: u64 = 150;

/// No directory of a real disc comes near this; one that claims more is not read.
const DIRECTORY_MAX: u32 = 32 << 20;

/// How deep the walk goes. The standard says eight and Rock Ridge goes past it; a tree
/// deeper than this is a loop that the sector numbers did not give away.
const DEPTH_MAX: usize = 64;

/// Where the logical sectors are in an image file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Layout {
    /// Where logical sector 0 starts in the file, sync and all.
    start: u64,
    /// From one sector to the next.
    stride: u64,
    /// Where its 2048 bytes of data are in each sector.
    data: u64,
}

/// Could a file called this be a disc image without its name saying so?
///
/// An `.iso` and an `.nrg` are offered by their names. An `.img` is whatever was copied off a
/// device — a compact disc, a floppy, a memory stick — and a `.bin` is anything at all, so
/// these two are let in only when their bytes say so ([`is_disc_image`]).
pub fn could_be_image(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".img") || lower.ends_with(".bin")
}

/// Does this file hold a disc this crate reads? A handful of reads of a few bytes each, at
/// the places a volume descriptor can be; a file that cannot be opened answers no.
pub fn is_disc_image(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let Ok(len) = file.metadata().map(|m| m.len()) else {
        return false;
    };
    layout_of(&mut file, len).is_some()
}

fn bytes_at<R: Read + Seek, const N: usize>(file: &mut R, at: u64) -> Option<[u8; N]> {
    let mut out = [0u8; N];
    file.seek(SeekFrom::Start(at)).ok()?;
    file.read_exact(&mut out).ok()?;
    Some(out)
}

/// The layout of an image, or `None` for a file that is not one.
pub(crate) fn layout_of<R: Read + Seek>(file: &mut R, len: u64) -> Option<Layout> {
    // Where a track is said to start, then the start of the file, which is where every
    // image without a table of its own keeps its only track.
    let mut starts = nero_tracks(file, len);
    starts.push((0, None));
    for (start, declared) in starts {
        let declared = declared.filter(|d| STRIDES.contains(d));
        for stride in declared.into_iter().chain(STRIDES) {
            if let Some(found) = shape_at(file, len, start, stride) {
                return Some(found);
            }
        }
    }
    // And behind a lead-in nothing announced: an `.nrg` whose chunks did not read, or a
    // disc-at-once image under another name.
    STRIDES
        .into_iter()
        .find_map(|stride| shape_at(file, len, PREGAP * stride, stride))
}

/// Is there a volume descriptor sixteen sectors of this size after `start`?
fn shape_at<R: Read + Seek>(file: &mut R, len: u64, start: u64, stride: u64) -> Option<Layout> {
    let sector = start.checked_add(16 * stride)?;
    if sector.checked_add(stride)? > len {
        return None;
    }
    let offsets: &[u64] = match stride {
        2048 => &[0],
        2336 => &[8, 0],
        _ => match bytes_at::<_, 16>(file, sector) {
            // A sector that carries its sync says what it is.
            Some(head) if head[..12] == SYNC => match head[15] {
                1 => &[16],
                2 => &[24],
                _ => return None,
            },
            _ => &[16, 24],
        },
    };
    offsets.iter().find_map(|&data| {
        (bytes_at::<_, 6>(file, sector + data)? == *PRIMARY).then_some(Layout {
            start,
            stride,
            data,
        })
    })
}

/// Where the tracks of a Nero image start, and the sector size where the image says it.
///
/// The file ends with a footer — `NER5` and an offset of eight bytes, or `NERO` and one of
/// four, in the older version — that points at a run of chunks: four letters, a length, the
/// bytes. Two kinds of chunk say where tracks are. A disc written at once has `DAOX` (`DAOI`
/// in the old version): a header of 22 bytes and then, for each track, its sector size and
/// the offsets of its index 0, its index 1 and its end. A disc written track by track has
/// `ETN2` (`ETNF`): for each track its offset and its length, and no sector size. Every
/// number is big-endian.
///
/// Anything that does not read as that answers with what was found so far, which may be
/// nothing: the caller looks in the usual places as well.
fn nero_tracks<R: Read + Seek>(file: &mut R, len: u64) -> Vec<(u64, Option<u64>)> {
    let mut tracks = Vec::new();
    let Some(tail) = len
        .checked_sub(12)
        .and_then(|at| bytes_at::<_, 12>(file, at))
    else {
        return tracks;
    };
    let mut at = if &tail[..4] == b"NER5" {
        be64(&tail[4..])
    } else if &tail[4..8] == b"NERO" {
        u64::from(be32(&tail[8..]))
    } else {
        return tracks;
    };
    // A few dozen chunks is a long list; the bound is for a list that loops or lies.
    for _ in 0..256 {
        let Some(head) = bytes_at::<_, 8>(file, at) else {
            break;
        };
        let size = u64::from(be32(&head[4..]));
        let Some(end) = at.checked_add(8 + size).filter(|end| *end <= len) else {
            break;
        };
        let (skip, each, wide, dao) = match &head[..4] {
            b"DAOX" => (22, 42, true, true),
            b"DAOI" => (22, 30, false, true),
            b"ETN2" => (0, 32, true, false),
            b"ETNF" => (0, 20, false, false),
            b"END!" => break,
            _ => {
                at = end;
                continue;
            }
        };
        // A disc holds 99 tracks, so a table is never more than a few kilobytes.
        let mut table = vec![0u8; size.min(8 * 1024) as usize];
        if file.seek(SeekFrom::Start(at + 8)).is_err() || file.read_exact(&mut table).is_err() {
            break;
        }
        for track in table.get(skip..).unwrap_or_default().chunks_exact(each) {
            tracks.push(match (dao, wide) {
                (true, true) => (be64(&track[26..]), Some(u64::from(be16(&track[12..])))),
                (true, false) => (
                    u64::from(be32(&track[22..])),
                    Some(u64::from(be16(&track[12..]))),
                ),
                (false, true) => (be64(track), None),
                (false, false) => (u64::from(be32(track)), None),
            });
        }
        at = end;
    }
    tracks
}

fn be16(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}

fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn be64(b: &[u8]) -> u64 {
    u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// The logical sectors of an image as one run of bytes.
///
/// Reading goes sector by sector, stepping over whatever the image keeps between one
/// sector's data and the next. The steps are taken inside the buffer where they fit, so a
/// file read out of raw sectors costs no more system calls than one read out of plain ones.
pub(crate) struct Sectors<R: Read + Seek> {
    inner: BufReader<R>,
    layout: Layout,
    /// The logical position: bytes of data from the start of sector 0.
    pos: u64,
    /// Where the file itself is, once that is known.
    at: Option<u64>,
}

impl<R: Read + Seek> Sectors<R> {
    fn new(file: R, layout: Layout) -> Sectors<R> {
        Sectors {
            inner: BufReader::with_capacity(64 * 1024, file),
            layout,
            pos: 0,
            at: None,
        }
    }

    /// Exactly these bytes, from this logical position.
    fn read_exact_at(&mut self, pos: u64, buf: &mut [u8]) -> io::Result<()> {
        self.pos = pos;
        self.read_exact(buf)
    }
}

impl<R: Read + Seek> Read for Sectors<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let within = self.pos % SECTOR;
        let want = buf.len().min((SECTOR - within) as usize);
        if want == 0 {
            return Ok(0);
        }
        let beyond = || io::Error::new(io::ErrorKind::InvalidInput, "past the end of the image");
        let physical = (self.pos / SECTOR)
            .checked_mul(self.layout.stride)
            .and_then(|n| n.checked_add(self.layout.start + self.layout.data + within))
            .ok_or_else(beyond)?;
        match self.at {
            Some(at) if at == physical => {}
            Some(at) => match i64::try_from(i128::from(physical) - i128::from(at)) {
                Ok(step) => self.inner.seek_relative(step)?,
                Err(_) => {
                    self.inner.seek(SeekFrom::Start(physical))?;
                }
            },
            None => {
                self.inner.seek(SeekFrom::Start(physical))?;
            }
        }
        self.at = None;
        let read = self.inner.read(&mut buf[..want])?;
        self.at = Some(physical + read as u64);
        self.pos += read as u64;
        Ok(read)
    }
}

fn io_error(name: &str, source: io::Error) -> ArcError {
    ArcError::Io {
        path: name.to_string(),
        source,
    }
}

/// The image at `path` through its sector view, or `None` for a file that is not a disc.
fn open(path: &Path, name: &str) -> Result<Option<Sectors<File>>> {
    let mut file = File::open(path).map_err(|e| io_error(name, e))?;
    let len = file.metadata().map_err(|e| io_error(name, e))?.len();
    Ok(layout_of(&mut file, len).map(|layout| Sectors::new(file, layout)))
}

/// The bytes of one file: `size` of them from logical sector `lba`.
pub(crate) fn reader(path: &Path, name: &str, lba: u64, size: u64) -> Result<impl Read> {
    let mut sectors = open(path, name)?.ok_or_else(|| ArcError::Unknown(name.to_string()))?;
    sectors.pos = lba.saturating_mul(SECTOR);
    Ok(sectors.take(size))
}

/// Where a directory is and how long it says it is.
type Extent = (u32, u32);

/// What the volume descriptors say.
struct Volume {
    root: Extent,
    joliet: Option<Extent>,
    udf: bool,
}

/// Read the descriptors, which start at sector 16 and go on one a sector.
///
/// ISO 9660's own end with a terminator, and the sectors after it may hold the recognition
/// sequence of another standard: `NSR02` or `NSR03` between `BEA01` and `TEA01` is UDF.
fn volume<R: Read + Seek>(sectors: &mut Sectors<R>) -> Option<Volume> {
    let mut sector = [0u8; SECTOR as usize];
    let (mut root, mut joliet, mut udf, mut ended) = (None, None, false, false);
    for n in 16..80u64 {
        if sectors.read_exact_at(n * SECTOR, &mut sector).is_err() {
            break;
        }
        match &sector[1..6] {
            b"CD001" if !ended => match sector[0] {
                1 if root.is_none() => root = root_of(&sector),
                // A supplementary descriptor is Joliet's when its escape sequence names
                // one of the three levels of UCS-2.
                2 if joliet.is_none()
                    && sector[88..90] == *b"%/"
                    && matches!(sector[90], b'@' | b'C' | b'E') =>
                {
                    joliet = root_of(&sector)
                }
                255 => ended = true,
                _ => {}
            },
            b"CD001" | b"BEA01" | b"TEA01" | b"BOOT2" | b"CDW02" => {}
            b"NSR02" | b"NSR03" => udf = true,
            _ => break,
        }
    }
    Some(Volume {
        root: root?,
        joliet,
        udf,
    })
}

/// The root directory, out of the record a volume descriptor carries at byte 156.
fn root_of(sector: &[u8]) -> Option<Extent> {
    let found = Record::read(&sector[156..190])?;
    Some((found.lba, found.len))
}

/// One directory record.
struct Record<'a> {
    lba: u32,
    len: u32,
    flags: u8,
    interleaved: bool,
    mtime: Option<SystemTime>,
    name: &'a [u8],
    /// The system use area, where Rock Ridge writes.
    system: &'a [u8],
}

/// The record is a directory.
const DIRECTORY: u8 = 0x02;
/// The record is an *associated file*: a resource fork, not a file of its own.
const ASSOCIATED: u8 = 0x04;
/// The file goes on in the next record.
const MORE: u8 = 0x80;

impl Record<'_> {
    fn read(rec: &[u8]) -> Option<Record<'_>> {
        if rec.len() < 34 {
            return None;
        }
        let named = rec[32] as usize;
        let name = rec.get(33..33 + named)?;
        // The name is padded to make what follows start on an even byte.
        let system = rec.get(33 + named + (1 - named % 2)..).unwrap_or_default();
        Some(Record {
            // An extended attribute record, where there is one, is in front of the data.
            lba: le32(&rec[2..]).saturating_add(u32::from(rec[1])),
            len: le32(&rec[10..]),
            flags: rec[25],
            interleaved: rec[26] != 0 || rec[27] != 0,
            mtime: stamp(&rec[18..25]),
            name,
            system,
        })
    }
}

/// A record's date: years since 1900, then month, day, hour, minute, second, and how many
/// quarters of an hour east of Greenwich the clock that wrote them was.
fn stamp(b: &[u8]) -> Option<SystemTime> {
    let days = days_from_civil(1900 + i64::from(b[0]), u32::from(b[1]), u32::from(b[2]))?;
    let secs = days * 86_400 + i64::from(b[3]) * 3_600 + i64::from(b[4]) * 60 + i64::from(b[5])
        - i64::from(b[6] as i8) * 900;
    u64::try_from(secs)
        .ok()
        .map(|secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
}

/// The records of a directory, in order.
///
/// A record never crosses a sector: where the next one would not fit, the rest of the sector
/// is zero and the list goes on at the next. A length that makes no sense ends the list —
/// what was read before it is still a directory.
fn records(data: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        let len = data[at] as usize;
        if len == 0 {
            at = (at / SECTOR as usize + 1) * SECTOR as usize;
            continue;
        }
        let Some(rec) = data.get(at..at + len).filter(|_| len >= 34) else {
            break;
        };
        out.push(rec);
        at += len;
    }
    out
}

/// What Rock Ridge says about one record.
#[derive(Default)]
struct Rock {
    name: Vec<u8>,
    mode: Option<u32>,
    link: Option<Vec<u8>>,
    /// The last component of the link goes on in the next one.
    joining: bool,
    /// The directory this record stands for is somewhere else on the disc.
    child: Option<u32>,
    /// This record is such a directory, listed where the standard wanted it: not shown.
    relocated: bool,
}

/// Read a system use area: entries of two letters, a length and a version, and through `CE`
/// the continuation areas elsewhere on the disc.
fn rock<R: Read + Seek>(system: &[u8], sectors: &mut Sectors<R>) -> Rock {
    let mut found = Rock::default();
    let mut area = system.to_vec();
    // A name long enough to need eight continuations does not exist; a chain that goes on
    // is a loop.
    for _ in 0..8 {
        let mut next = None;
        let mut at = 0usize;
        while at + 4 <= area.len() {
            let len = area[at + 2] as usize;
            let Some(entry) = area.get(at..at + len).filter(|_| len >= 4) else {
                break;
            };
            match &entry[..2] {
                // The flags say "this is `.`" or "`..`" in bits 1 and 2: no name to take.
                b"NM" if len >= 5 && entry[4] & 0x06 == 0 => {
                    found.name.extend_from_slice(&entry[5..])
                }
                b"PX" if len >= 8 => found.mode = Some(le32(&entry[4..])),
                b"SL" if len >= 5 => link(&entry[5..], &mut found),
                b"CL" if len >= 8 => found.child = Some(le32(&entry[4..])),
                b"RE" => found.relocated = true,
                b"CE" if len >= 28 => {
                    next = Some((le32(&entry[4..]), le32(&entry[12..]), le32(&entry[20..])))
                }
                b"ST" => break,
                _ => {}
            }
            at += len;
        }
        let Some((block, offset, length)) = next else {
            break;
        };
        if length > 64 * 1024 {
            break;
        }
        let mut more = vec![0u8; length as usize];
        let from = u64::from(block) * SECTOR + u64::from(offset);
        if sectors.read_exact_at(from, &mut more).is_err() {
            break;
        }
        area = more;
    }
    found
}

/// The components of a symbolic link: each a byte of flags, a length and that many bytes.
fn link(mut components: &[u8], found: &mut Rock) {
    let target = found.link.get_or_insert_with(Vec::new);
    while components.len() >= 2 {
        let (flags, len) = (components[0], components[1] as usize);
        let Some(body) = components.get(2..2 + len) else {
            break;
        };
        if !found.joining && !target.is_empty() && !target.ends_with(b"/") {
            target.push(b'/');
        }
        match flags & 0x0e {
            0x02 => target.push(b'.'),
            0x04 => target.extend_from_slice(b".."),
            0x08 => target.push(b'/'),
            _ => target.extend_from_slice(body),
        }
        found.joining = flags & 0x01 != 0;
        components = &components[2 + len..];
    }
}

/// Does the root directory announce Rock Ridge, and how many bytes of each system use area
/// are somebody else's?
///
/// The announcement is an `SP` entry in the root's own first record, with two check bytes
/// and that count. On a CD-ROM XA disc fourteen bytes of XA come first in every area, so the
/// entry is looked for there as well.
fn rock_ridge(root: &[u8]) -> Option<usize> {
    let first = records(root).into_iter().next()?;
    let system = Record::read(first)?.system;
    [0usize, 14].into_iter().find_map(|at| {
        let entry = system.get(at..at + 7)?;
        (entry[..2] == *b"SP" && entry[4..6] == [0xbe, 0xef]).then_some(entry[6] as usize)
    })
}

/// Which of the names a disc carries are being read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Names {
    Plain,
    Joliet,
    /// Rock Ridge, with the bytes to step over in each system use area.
    Rock(usize),
}

/// A name as the standard writes it: one byte a character, read as Latin-1, with the
/// version every file carries taken off and the dot a name without an extension ends in.
fn plain_name(raw: &[u8], dir: bool) -> String {
    let name: String = raw.iter().map(|b| char::from(*b)).collect();
    if dir {
        return name;
    }
    let name = without_version(&name);
    name.strip_suffix('.').unwrap_or(name).to_string()
}

/// A Joliet name: UCS-2, big-endian, and the same version on a file.
fn joliet_name(raw: &[u8], dir: bool) -> String {
    let units = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|unit| u16::from_be_bytes(*unit));
    let name: String = char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    if dir {
        name
    } else {
        without_version(&name).to_string()
    }
}

fn without_version(name: &str) -> &str {
    match name.rsplit_once(';') {
        Some((stem, version)) if version.bytes().all(|b| b.is_ascii_digit()) => stem,
        _ => name,
    }
}

/// A name that can be one step of a path in the index, or nothing for one that cannot.
fn usable(name: String) -> Option<String> {
    if name.is_empty() || name == "." || name == ".." {
        return None;
    }
    Some(if name.contains(['/', '\\', '\0']) {
        name.replace(['/', '\\', '\0'], "_")
    } else {
        name
    })
}

/// What [`index`] found.
pub(crate) struct Index {
    pub(crate) entries: Vec<ArcEntry>,
    /// Why the listing may not be all there is to the disc, when that is so.
    pub(crate) beyond: Option<String>,
}

/// A file whose records are still coming: the extents so far.
struct Pending {
    path: String,
    lba: u32,
    size: u64,
    /// Where the next extent has to start for the file to be one run of sectors.
    next: u64,
    mtime: Option<SystemTime>,
    mode: Option<u32>,
    whole: bool,
}

/// One directory waiting to be read.
struct Folder {
    lba: u32,
    len: u32,
    /// Its path in the index, without the slash that would end it: empty for the root.
    path: String,
    depth: usize,
}

/// Read the whole of a directory, or nothing where it is not on the image.
fn directory<R: Read + Seek>(sectors: &mut Sectors<R>, lba: u32, len: u32) -> Option<Vec<u8>> {
    if len == 0 || len > DIRECTORY_MAX {
        return None;
    }
    let mut data = vec![0u8; len as usize];
    sectors
        .read_exact_at(u64::from(lba) * SECTOR, &mut data)
        .ok()?;
    Some(data)
}

/// The index of the disc image at `path`.
///
/// A file that is not a disc image answers [`ArcError::Unknown`], whatever it is called, so
/// that a table which claims the name is asked next: an `.iso` with nothing but UDF on it is
/// a disc this does not read and `7z` does.
pub(crate) fn index(
    path: &Path,
    name: &str,
    limits: &Limits,
    cancel: &CancelToken,
) -> Result<Index> {
    let unknown = || ArcError::Unknown(name.to_string());
    let mut sectors = open(path, name)?.ok_or_else(unknown)?;
    let volume = volume(&mut sectors).ok_or_else(unknown)?;
    let broken = |reason: &str| ArcError::Broken {
        path: name.to_string(),
        reason: reason.to_string(),
    };

    let primary = directory(&mut sectors, volume.root.0, volume.root.1);
    let (names, root, first) = match (primary.as_deref().and_then(rock_ridge), volume.joliet) {
        (Some(skip), _) => (Names::Rock(skip), volume.root, primary),
        (None, Some(joliet)) => (
            Names::Joliet,
            joliet,
            directory(&mut sectors, joliet.0, joliet.1),
        ),
        (None, None) => (Names::Plain, volume.root, primary),
    };
    let first = first.ok_or_else(|| broken("the root directory is not on the image"))?;

    let mut beyond: Option<String> = volume.udf.then(|| {
        "the disc also carries a UDF file system, which may hold more than the ISO 9660 \
         one listed here"
            .to_string()
    });
    let mut note = |reason: &str| {
        beyond.get_or_insert_with(|| reason.to_string());
    };

    let mut entries: Vec<ArcEntry> = Vec::new();
    let mut taken: HashSet<String> = HashSet::new();
    let mut seen: HashSet<u32> = HashSet::from([root.0]);
    let mut queue: VecDeque<(Folder, Option<Vec<u8>>)> = VecDeque::new();
    queue.push_back((
        Folder {
            lba: root.0,
            len: root.1,
            path: String::new(),
            depth: 0,
        },
        Some(first),
    ));

    while let Some((folder, data)) = queue.pop_front() {
        if cancel.is_cancelled() {
            return Err(ArcError::Cancelled);
        }
        let Some(data) = data.or_else(|| directory(&mut sectors, folder.lba, folder.len)) else {
            note("a directory of the disc is not on the image, which may be cut short");
            continue;
        };
        let mut pending: Option<Pending> = None;
        for rec in records(&data) {
            let Some(record) = Record::read(rec) else {
                continue;
            };
            // The directory itself and the one above it, which every directory lists first.
            if matches!(record.name, [0] | [1]) {
                continue;
            }
            // The rest of a file in several extents: no name of its own to read.
            if let Some(mut file) = pending.take() {
                file.whole &= u64::from(record.lba) == file.next && !record.interleaved;
                file.size += u64::from(record.len);
                file.next = u64::from(record.lba) + u64::from(record.len).div_ceil(SECTOR);
                if record.flags & MORE != 0 {
                    pending = Some(file);
                } else if file.whole {
                    entries.push(ArcEntry {
                        path: file.path,
                        size: file.size,
                        packed: Some(file.size),
                        mtime: file.mtime,
                        mode: file.mode,
                        kind: EntryKind::File,
                        link_target: None,
                        at: Some(u64::from(file.lba)),
                    });
                } else {
                    taken.remove(&file.path);
                    note("a file whose extents are scattered over the disc is left out");
                }
                continue;
            }
            if record.flags & ASSOCIATED != 0 {
                continue;
            }
            let said = match names {
                Names::Rock(skip) => Some(rock(
                    record.system.get(skip..).unwrap_or_default(),
                    &mut sectors,
                )),
                _ => None,
            };
            let said = said.unwrap_or_default();
            if said.relocated {
                continue;
            }
            let is_dir = record.flags & DIRECTORY != 0 || said.child.is_some();
            let leaf = match names {
                Names::Joliet => joliet_name(record.name, is_dir),
                _ if !said.name.is_empty() => String::from_utf8_lossy(&said.name).into_owned(),
                _ => plain_name(record.name, is_dir),
            };
            let Some(leaf) = usable(leaf) else {
                continue;
            };
            let path = format!("{}/{leaf}", folder.path);
            // Two records under one name: the first is the one the panel would show.
            if !taken.insert(path.clone()) {
                continue;
            }
            if entries.len() >= limits.entries {
                return Err(ArcError::Refused {
                    path: name.to_string(),
                    reason: format!("it holds more than {} entries, the limit", limits.entries),
                });
            }
            let mode = said.mode.map(|mode| mode & 0o7777);
            if is_dir {
                entries.push(ArcEntry {
                    path: path.clone(),
                    size: 0,
                    packed: None,
                    mtime: record.mtime,
                    mode,
                    kind: EntryKind::Dir,
                    link_target: None,
                    at: None,
                });
                // A directory Rock Ridge moved says where it went and nothing else: its
                // length is in its own first record.
                let (lba, len) = match said.child {
                    Some(lba) => {
                        let mut head = [0u8; 34];
                        let len = sectors
                            .read_exact_at(u64::from(lba) * SECTOR, &mut head)
                            .ok()
                            .and_then(|()| Record::read(&head))
                            .map_or(0, |own| own.len);
                        (lba, len)
                    }
                    None => (record.lba, record.len),
                };
                if folder.depth + 1 >= DEPTH_MAX {
                    note("the directories of the disc go deeper than is followed");
                } else if seen.insert(lba) {
                    // A directory met twice is a loop, and is listed empty the second time.
                    queue.push_back((
                        Folder {
                            lba,
                            len,
                            path,
                            depth: folder.depth + 1,
                        },
                        None,
                    ));
                }
                continue;
            }
            if record.interleaved {
                taken.remove(&path);
                note("an interleaved file is left out");
                // Its other extents, if it has any, are skipped with it.
                if record.flags & MORE != 0 {
                    pending = Some(Pending {
                        path,
                        lba: record.lba,
                        size: 0,
                        next: 0,
                        mtime: None,
                        mode: None,
                        whole: false,
                    });
                }
                continue;
            }
            if record.flags & MORE != 0 {
                pending = Some(Pending {
                    path,
                    lba: record.lba,
                    size: u64::from(record.len),
                    next: u64::from(record.lba) + u64::from(record.len).div_ceil(SECTOR),
                    mtime: record.mtime,
                    mode,
                    whole: true,
                });
                continue;
            }
            let link_target = said
                .link
                .map(|target| String::from_utf8_lossy(&target).into_owned());
            entries.push(ArcEntry {
                path,
                size: u64::from(record.len),
                packed: Some(u64::from(record.len)),
                mtime: record.mtime,
                mode,
                kind: if link_target.is_some() {
                    EntryKind::Symlink
                } else {
                    EntryKind::File
                },
                link_target,
                at: Some(u64::from(record.lba)),
            });
        }
        // A directory that ends in the middle of a file's extents: the file is not whole.
        if let Some(file) = pending {
            taken.remove(&file.path);
            note("a file whose extents are scattered over the disc is left out");
        }
    }
    Ok(Index { entries, beyond })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashMap};

    /// A disc to master: the files, and which of the ways of naming them it carries.
    #[derive(Clone, Copy, Default)]
    pub(crate) struct Disc<'a> {
        pub files: &'a [(&'a str, &'a [u8])],
        pub joliet: bool,
        pub rock: bool,
        /// The recognition sequence of UDF after the descriptors, with no UDF behind it.
        pub udf: bool,
        /// Write a file longer than this many bytes — a multiple of 2048 — in extents of it.
        pub extent: Option<usize>,
        /// Say the later extents are one sector further than they are.
        pub scatter: bool,
    }

    fn both32(n: u32) -> [u8; 8] {
        let mut out = [0u8; 8];
        out[..4].copy_from_slice(&n.to_le_bytes());
        out[4..].copy_from_slice(&n.to_be_bytes());
        out
    }

    /// One directory record: 4 November 2026, 08:21:13, an hour east of Greenwich.
    fn record(name: &[u8], lba: u32, len: u32, flags: u8, system: &[u8]) -> Vec<u8> {
        let mut r = vec![0u8; 33];
        r[2..10].copy_from_slice(&both32(lba));
        r[10..18].copy_from_slice(&both32(len));
        r[18..25].copy_from_slice(&[126, 11, 4, 8, 21, 13, 4]);
        r[25] = flags;
        r[28] = 1;
        r[31] = 1;
        r[32] = name.len() as u8;
        r.extend_from_slice(name);
        if name.len().is_multiple_of(2) {
            r.push(0);
        }
        r.extend_from_slice(system);
        if r.len() % 2 == 1 {
            r.push(0);
        }
        r[0] = r.len() as u8;
        r
    }

    /// The name the primary tree gives: capitals, digits and underscores, and a version.
    fn level_one(name: &str, dir: bool) -> Vec<u8> {
        let mut out: Vec<u8> = name
            .bytes()
            .map(|b| match b.to_ascii_uppercase() {
                b @ (b'A'..=b'Z' | b'0'..=b'9' | b'.') => b,
                _ => b'_',
            })
            .collect();
        if !dir {
            out.extend_from_slice(b";1");
        }
        out
    }

    fn ucs2(name: &str, dir: bool) -> Vec<u8> {
        let mut out: Vec<u8> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
        if !dir {
            out.extend_from_slice(&[0, b';', 0, b'1']);
        }
        out
    }

    /// Rock Ridge's `NM` and `PX` for one name.
    fn rock_entries(name: &str, mode: u32) -> Vec<u8> {
        let mut out = vec![b'N', b'M', 5 + name.len() as u8, 1, 0];
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&[b'P', b'X', 36, 1]);
        for n in [mode, 1, 0, 0] {
            out.extend_from_slice(&both32(n));
        }
        out
    }

    struct Plan<'a> {
        disc: &'a Disc<'a>,
        /// Every directory by its path, the root being the empty one.
        dirs: BTreeSet<String>,
        /// Where each directory of each tree is, and its length: `true` for Joliet's.
        placed: HashMap<(String, bool), (u32, u32)>,
        files: HashMap<String, u32>,
    }

    impl Plan<'_> {
        fn place(&self, dir: &str, joliet: bool) -> (u32, u32) {
            self.placed
                .get(&(dir.to_string(), joliet))
                .copied()
                .unwrap_or_default()
        }

        /// What is directly in a directory: the name, the path, and whether it is one.
        fn children(&self, dir: &str) -> Vec<(String, String, bool)> {
            let inside = |path: &str| -> Option<String> {
                let rest = if dir.is_empty() {
                    path
                } else {
                    path.strip_prefix(dir)?.strip_prefix('/')?
                };
                (!rest.is_empty() && !rest.contains('/')).then(|| rest.to_string())
            };
            let mut out: Vec<(String, String, bool)> = Vec::new();
            for sub in &self.dirs {
                if let Some(name) = inside(sub) {
                    out.push((name, sub.clone(), true));
                }
            }
            for (path, _) in self.disc.files {
                if let Some(name) = inside(path) {
                    out.push((name, (*path).to_string(), false));
                }
            }
            out.sort();
            out
        }

        /// The bytes of one directory, its records kept from crossing a sector.
        fn directory(&self, dir: &str, joliet: bool) -> Vec<u8> {
            let rock = self.disc.rock && !joliet;
            let own = self.place(dir, joliet);
            let above = match dir.rfind('/') {
                Some(cut) => self.place(&dir[..cut], joliet),
                None => self.place("", joliet),
            };
            let announce: &[u8] = if rock && dir.is_empty() {
                &[b'S', b'P', 7, 1, 0xbe, 0xef, 0]
            } else {
                &[]
            };
            let mut recs = vec![
                record(&[0], own.0, own.1, DIRECTORY, announce),
                record(&[1], above.0, above.1, DIRECTORY, &[]),
            ];
            for (name, path, is_dir) in self.children(dir) {
                let written = if joliet {
                    ucs2(&name, is_dir)
                } else {
                    level_one(&name, is_dir)
                };
                let system = match (rock, is_dir) {
                    (false, _) => Vec::new(),
                    (true, true) => rock_entries(&name, 0o040755),
                    (true, false) => rock_entries(&name, 0o100640),
                };
                if is_dir {
                    let at = self.place(&path, joliet);
                    recs.push(record(&written, at.0, at.1, DIRECTORY, &system));
                    continue;
                }
                let body = self
                    .disc
                    .files
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map_or(0, |(_, body)| body.len());
                let lba = self.files.get(&path).copied().unwrap_or_default();
                match self.disc.extent.filter(|extent| body > *extent) {
                    None => recs.push(record(&written, lba, body as u32, 0, &system)),
                    Some(extent) => {
                        let mut done = 0usize;
                        while done < body {
                            let part = extent.min(body - done);
                            let last = done + part == body;
                            let mut at = lba + (done as u64 / SECTOR) as u32;
                            if self.disc.scatter && done > 0 {
                                at += 1;
                            }
                            recs.push(record(
                                &written,
                                at,
                                part as u32,
                                if last { 0 } else { MORE },
                                &system,
                            ));
                            done += part;
                        }
                    }
                }
            }
            let mut out = Vec::new();
            for rec in recs {
                let room = SECTOR as usize - out.len() % SECTOR as usize;
                if rec.len() > room {
                    out.resize(out.len() + room, 0);
                }
                out.extend_from_slice(&rec);
            }
            out.resize(out.len().div_ceil(SECTOR as usize) * SECTOR as usize, 0);
            out
        }
    }

    /// Master an ISO 9660 image: the descriptors at sector 16, the directories of each tree,
    /// then the files, each on a sector of its own.
    pub(crate) fn iso(disc: &Disc) -> Vec<u8> {
        let mut dirs = BTreeSet::from([String::new()]);
        for (path, _) in disc.files {
            let mut at = *path;
            while let Some(cut) = at.rfind('/') {
                at = &at[..cut];
                dirs.insert(at.to_string());
            }
        }
        let mut plan = Plan {
            disc,
            dirs,
            placed: HashMap::new(),
            files: HashMap::new(),
        };
        let trees: &[bool] = if disc.joliet {
            &[false, true]
        } else {
            &[false]
        };
        // The descriptors: the primary, Joliet's, the terminator, and UDF's three.
        let mut next = 16 + 1 + u32::from(disc.joliet) + 1 + if disc.udf { 3 } else { 0 };
        // A record's length does not depend on what it points at, so a first pass with
        // nothing placed measures every directory.
        for &joliet in trees {
            for dir in plan.dirs.clone() {
                let sectors = (plan.directory(&dir, joliet).len() as u64 / SECTOR) as u32;
                plan.placed
                    .insert((dir, joliet), (next, sectors * SECTOR as u32));
                next += sectors;
            }
        }
        for (path, body) in disc.files {
            plan.files.insert((*path).to_string(), next);
            // One more than it needs, so a scattered extent still points inside the image.
            next += (body.len() as u64).div_ceil(SECTOR) as u32 + 1;
        }

        let mut image = vec![0u8; next as usize * SECTOR as usize];
        let mut put = |lba: u32, bytes: &[u8]| {
            let at = lba as usize * SECTOR as usize;
            image[at..at + bytes.len()].copy_from_slice(bytes);
        };
        let descriptor = |kind: u8, id: &[u8; 5], joliet: bool| {
            let mut d = vec![0u8; SECTOR as usize];
            d[0] = kind;
            d[1..6].copy_from_slice(id);
            d[6] = 1;
            if kind == 1 || kind == 2 {
                d[80..88].copy_from_slice(&both32(next));
                d[128..132].copy_from_slice(&[0, 8, 8, 0]);
                let root = plan.place("", joliet);
                d[156..190].copy_from_slice(&record(&[0], root.0, root.1, DIRECTORY, &[]));
            }
            if joliet {
                d[88..91].copy_from_slice(b"%/E");
            }
            d
        };
        let mut at = 16;
        put(at, &descriptor(1, b"CD001", false));
        if disc.joliet {
            at += 1;
            put(at, &descriptor(2, b"CD001", true));
        }
        at += 1;
        put(at, &descriptor(255, b"CD001", false));
        if disc.udf {
            for id in [b"BEA01", b"NSR02", b"TEA01"] {
                at += 1;
                put(at, &descriptor(0, id, false));
            }
        }
        for ((dir, joliet), (lba, _)) in &plan.placed {
            put(*lba, &plan.directory(dir, *joliet));
        }
        for (path, body) in disc.files {
            put(plan.files[*path], body);
        }
        image
    }

    /// The same sectors as a raw image: 2352 bytes each, with the sync, a header that says
    /// the mode and — in Mode 2 — a subheader in front of the data.
    pub(crate) fn raw(iso: &[u8], mode: u8) -> Vec<u8> {
        let mut out = Vec::new();
        for (n, data) in iso.chunks(SECTOR as usize).enumerate() {
            let start = out.len();
            out.extend_from_slice(&SYNC);
            out.extend_from_slice(&[0, 2, (n % 75) as u8, mode]);
            if mode == 2 {
                out.extend_from_slice(&[0, 0, 8, 0, 0, 0, 8, 0]);
            }
            out.extend_from_slice(data);
            // Where the error correction would be: nothing reads it.
            out.resize(start + 2352, 0xec);
        }
        out
    }

    /// Mode 2 sectors without their sync and header: 2336 bytes, the subheader first.
    pub(crate) fn headerless(iso: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for data in iso.chunks(SECTOR as usize) {
            let start = out.len();
            out.extend_from_slice(&[0, 0, 8, 0, 0, 0, 8, 0]);
            out.extend_from_slice(data);
            out.resize(start + 2336, 0xec);
        }
        out
    }

    /// How a Nero image says where its track is.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) enum Nero {
        /// Version 2, disc at once: `DAOX` and a `NER5` footer.
        DaoX,
        /// Version 1, disc at once: `DAOI` and a `NERO` footer.
        DaoI,
        /// Version 2, track at once: `ETN2`.
        Etn2,
        /// Version 1, track at once: `ETNF`.
        EtnF,
    }

    fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        out.extend_from_slice(body);
        out
    }

    /// Wrap one track as a Nero image: the track — after a lead-in of `lead` bytes — then
    /// the chunks, then the footer that says where they start.
    pub(crate) fn nrg(track: &[u8], sector: u16, kind: Nero, lead: usize) -> Vec<u8> {
        let mut out = vec![0x55u8; lead];
        out.extend_from_slice(track);
        let chunks_at = out.len() as u64;
        let (start, end) = (lead as u64, chunks_at);
        let wide = matches!(kind, Nero::DaoX | Nero::Etn2);
        let number = |n: u64| -> Vec<u8> {
            if wide {
                n.to_be_bytes().to_vec()
            } else {
                (n as u32).to_be_bytes().to_vec()
            }
        };
        // A cue sheet is always there, and nothing in it is needed.
        out.extend_from_slice(&chunk(
            if wide { b"CUEX" } else { b"CUES" },
            &[0x41, 0, 0, 0, 0, 0, 0, 0],
        ));
        match kind {
            Nero::DaoX | Nero::DaoI => {
                let mut body = Vec::new();
                // The chunk's length again, the catalogue number, the kind of disc, and
                // the first and last track.
                body.extend_from_slice(&[0u8; 4]);
                body.extend_from_slice(&[0u8; 14]);
                body.extend_from_slice(&[0, 1, 1, 1]);
                body.extend_from_slice(&[0u8; 12]);
                body.extend_from_slice(&sector.to_be_bytes());
                body.extend_from_slice(&[0, 0, 0, 1]);
                body.extend_from_slice(&number(0));
                body.extend_from_slice(&number(start));
                body.extend_from_slice(&number(end));
                out.extend_from_slice(&chunk(if wide { b"DAOX" } else { b"DAOI" }, &body));
            }
            Nero::Etn2 | Nero::EtnF => {
                let mut body = number(start);
                body.extend_from_slice(&number(end - start));
                body.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
                body.extend_from_slice(&number(0));
                out.extend_from_slice(&chunk(if wide { b"ETN2" } else { b"ETNF" }, &body));
            }
        }
        out.extend_from_slice(&chunk(b"SINF", &[0, 0, 0, 1]));
        out.extend_from_slice(&chunk(b"END!", &[]));
        if wide {
            out.extend_from_slice(b"NER5");
            out.extend_from_slice(&chunks_at.to_be_bytes());
        } else {
            out.extend_from_slice(b"NERO");
            out.extend_from_slice(&(chunks_at as u32).to_be_bytes());
        }
        out
    }

    const TREE: [(&str, &[u8]); 4] = [
        ("Read Me.txt", b"read me first\n"),
        ("docs/Guide to the disc.md", b"# the guide\n"),
        ("docs/deep/down/notes.txt", b"three directories down\n"),
        ("empty.dat", b""),
    ];

    fn listed(path: &Path) -> Result<Index> {
        index(
            path,
            &path.display().to_string(),
            &Limits::default(),
            &CancelToken::new(),
        )
    }

    fn paths(found: &Index) -> Vec<String> {
        let mut out: Vec<String> = found.entries.iter().map(|e| e.path.clone()).collect();
        out.sort();
        out
    }

    fn body(path: &Path, found: &Index, entry: &str) -> Vec<u8> {
        let e = found
            .entries
            .iter()
            .find(|e| e.path == entry)
            .unwrap_or_else(|| panic!("{entry} is listed"));
        let mut out = Vec::new();
        reader(path, "the image", e.at.unwrap(), e.size)
            .unwrap()
            .read_to_end(&mut out)
            .unwrap();
        out
    }

    fn save(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    const LONG_NAMES: [&str; 7] = [
        "/Read Me.txt",
        "/docs",
        "/docs/Guide to the disc.md",
        "/docs/deep",
        "/docs/deep/down",
        "/docs/deep/down/notes.txt",
        "/empty.dat",
    ];

    #[test]
    fn a_plain_disc_lists_the_names_the_standard_allows_without_their_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = save(
            dir.path(),
            "plain.iso",
            &iso(&Disc {
                files: &TREE,
                ..Disc::default()
            }),
        );
        let found = listed(&path).unwrap();
        assert_eq!(
            paths(&found),
            [
                "/DOCS",
                "/DOCS/DEEP",
                "/DOCS/DEEP/DOWN",
                "/DOCS/DEEP/DOWN/NOTES.TXT",
                "/DOCS/GUIDE_TO_THE_DISC.MD",
                "/EMPTY.DAT",
                "/READ_ME.TXT",
            ]
        );
        assert_eq!(found.beyond, None);
        assert_eq!(
            body(&path, &found, "/DOCS/DEEP/DOWN/NOTES.TXT"),
            b"three directories down\n"
        );
        assert_eq!(body(&path, &found, "/EMPTY.DAT"), b"");
        // 08:21:13 an hour east of Greenwich is 07:21:13 there.
        let file = found
            .entries
            .iter()
            .find(|e| e.path == "/READ_ME.TXT")
            .unwrap();
        let secs = days_from_civil(2026, 11, 4).unwrap() * 86_400 + 7 * 3_600 + 21 * 60 + 13;
        assert_eq!(
            file.mtime,
            Some(SystemTime::UNIX_EPOCH + Duration::from_secs(secs as u64))
        );
        assert_eq!(file.kind, EntryKind::File);
        assert_eq!(file.mode, None);
    }

    #[test]
    fn joliet_gives_the_long_names_and_rock_ridge_the_names_and_the_modes() {
        let dir = tempfile::tempdir().unwrap();
        for (label, joliet, rock) in [
            ("joliet", true, false),
            ("rock", false, true),
            ("both", true, true),
        ] {
            let path = save(
                dir.path(),
                &format!("{label}.iso"),
                &iso(&Disc {
                    files: &TREE,
                    joliet,
                    rock,
                    ..Disc::default()
                }),
            );
            let found = listed(&path).unwrap();
            assert_eq!(paths(&found), LONG_NAMES, "{label}");
            assert_eq!(
                body(&path, &found, "/docs/Guide to the disc.md"),
                b"# the guide\n",
                "{label}"
            );
            // Rock Ridge wins where a disc has both, because it says more.
            let mode = |path: &str| found.entries.iter().find(|e| e.path == path).unwrap().mode;
            assert_eq!(mode("/Read Me.txt"), rock.then_some(0o640), "{label}");
            assert_eq!(mode("/docs"), rock.then_some(0o755), "{label}");
        }
    }

    #[test]
    fn a_joliet_name_outside_ascii_is_read_as_it_was_written() {
        let dir = tempfile::tempdir().unwrap();
        let files: [(&str, &[u8]); 2] = [
            ("Привет мир.txt", b"hello\n"),
            ("città/perché.txt", b"why\n"),
        ];
        let path = save(
            dir.path(),
            "names.iso",
            &iso(&Disc {
                files: &files,
                joliet: true,
                ..Disc::default()
            }),
        );
        let found = listed(&path).unwrap();
        assert_eq!(
            paths(&found),
            ["/città", "/città/perché.txt", "/Привет мир.txt"]
        );
        assert_eq!(body(&path, &found, "/città/perché.txt"), b"why\n");
    }

    /// The disc of the tests above in every wrapper: the listing and the bytes are the same
    /// whatever is between one sector and the next.
    #[test]
    fn every_wrapper_of_the_same_sectors_reads_as_the_same_disc() {
        let dir = tempfile::tempdir().unwrap();
        let plain = iso(&Disc {
            files: &TREE,
            joliet: true,
            ..Disc::default()
        });
        let mode1 = raw(&plain, 1);
        let mode2 = raw(&plain, 2);
        let bare = headerless(&plain);
        // Raw sectors with their 96 bytes of subchannel after each.
        let with_sub: Vec<u8> = mode1
            .chunks(2352)
            .flat_map(|s| s.iter().copied().chain(std::iter::repeat_n(0u8, 96)))
            .collect();
        let images: Vec<(&str, Vec<u8>, Layout)> = vec![
            ("plain.iso", plain.clone(), layout(0, 2048, 0)),
            ("mode1.img", mode1.clone(), layout(0, 2352, 16)),
            ("mode2.img", mode2.clone(), layout(0, 2352, 24)),
            ("mode2.bin", bare.clone(), layout(0, 2336, 8)),
            ("sub.img", with_sub, layout(0, 2448, 16)),
            (
                "daox.nrg",
                nrg(&plain, 2048, Nero::DaoX, 150 * 2048),
                layout(150 * 2048, 2048, 0),
            ),
            (
                "daoi.nrg",
                nrg(&plain, 2048, Nero::DaoI, 150 * 2048),
                layout(150 * 2048, 2048, 0),
            ),
            (
                "daox-raw.nrg",
                nrg(&mode1, 2352, Nero::DaoX, 150 * 2352),
                layout(150 * 2352, 2352, 16),
            ),
            (
                "daoi-mode2.nrg",
                nrg(&bare, 2336, Nero::DaoI, 150 * 2336),
                layout(150 * 2336, 2336, 8),
            ),
            // Track at once: no lead-in, and no sector size said.
            (
                "etn2.nrg",
                nrg(&plain, 0, Nero::Etn2, 0),
                layout(0, 2048, 0),
            ),
            (
                "etnf.nrg",
                nrg(&mode2, 0, Nero::EtnF, 0),
                layout(0, 2352, 24),
            ),
            // A track that starts where only the chunk says: nowhere a guess would look.
            (
                "odd-daox.nrg",
                nrg(&mode2, 2352, Nero::DaoX, 4321),
                layout(4321, 2352, 24),
            ),
            (
                "odd-etnf.nrg",
                nrg(&plain, 0, Nero::EtnF, 777),
                layout(777, 2048, 0),
            ),
        ];
        for (name, bytes, want) in images {
            let path = save(dir.path(), name, &bytes);
            let mut file = File::open(&path).unwrap();
            assert_eq!(
                layout_of(&mut file, bytes.len() as u64),
                Some(want),
                "{name}"
            );
            assert!(is_disc_image(&path), "{name}");
            let found = listed(&path).unwrap();
            assert_eq!(paths(&found), LONG_NAMES, "{name}");
            for (file, want) in TREE {
                assert_eq!(body(&path, &found, &format!("/{file}")), want, "{name}");
            }
        }
    }

    fn layout(start: u64, stride: u64, data: u64) -> Layout {
        Layout {
            start,
            stride,
            data,
        }
    }

    /// The fallback: a disc-at-once image whose chunks say nothing this reads is still found
    /// behind its lead-in.
    #[test]
    fn a_nero_image_with_no_table_that_reads_is_found_behind_its_lead_in() {
        let dir = tempfile::tempdir().unwrap();
        let plain = iso(&Disc {
            files: &TREE,
            joliet: true,
            ..Disc::default()
        });
        for (label, track, stride) in [
            ("plain", plain.clone(), 2048),
            ("raw", raw(&plain, 1), 2352),
        ] {
            let mut image = nrg(&track, stride as u16, Nero::DaoX, 150 * stride);
            // The table of tracks under a name nobody knows.
            let at = image.windows(4).rposition(|w| w == b"DAOX").unwrap();
            image[at..at + 4].copy_from_slice(b"XXXX");
            let path = save(dir.path(), &format!("{label}.nrg"), &image);
            assert_eq!(paths(&listed(&path).unwrap()), LONG_NAMES, "{label}");
            // And with no footer at all.
            image.truncate(image.len() - 12);
            let path = save(dir.path(), &format!("{label}-cut.nrg"), &image);
            assert_eq!(paths(&listed(&path).unwrap()), LONG_NAMES, "{label}");
        }
    }

    #[test]
    fn a_big_file_is_read_across_many_sectors_of_a_raw_image() {
        let dir = tempfile::tempdir().unwrap();
        let big: Vec<u8> = (0..300_000u32).map(|n| (n % 251) as u8).collect();
        let files: [(&str, &[u8]); 2] = [("big.bin", &big), ("after.txt", b"after\n")];
        let plain = iso(&Disc {
            files: &files,
            joliet: true,
            ..Disc::default()
        });
        for (name, bytes) in [
            ("big.iso", plain.clone()),
            ("big.img", raw(&plain, 2)),
            (
                "big.nrg",
                nrg(&raw(&plain, 1), 2352, Nero::DaoX, 150 * 2352),
            ),
        ] {
            let path = save(dir.path(), name, &bytes);
            let found = listed(&path).unwrap();
            assert!(body(&path, &found, "/big.bin") == big, "{name}");
            assert_eq!(body(&path, &found, "/after.txt"), b"after\n", "{name}");
        }
    }

    #[test]
    fn a_file_in_several_extents_is_one_file_when_they_follow_one_another() {
        let dir = tempfile::tempdir().unwrap();
        let big: Vec<u8> = (0..9_000u32).map(|n| (n % 241) as u8).collect();
        let files: [(&str, &[u8]); 2] = [("big.bin", &big), ("small.txt", b"small\n")];
        let disc = Disc {
            files: &files,
            rock: true,
            extent: Some(4096),
            ..Disc::default()
        };
        let path = save(dir.path(), "extents.iso", &iso(&disc));
        let found = listed(&path).unwrap();
        assert_eq!(paths(&found), ["/big.bin", "/small.txt"]);
        assert_eq!(found.beyond, None);
        assert!(body(&path, &found, "/big.bin") == big);

        // Scattered, it is left out and the index says why; the rest is still there.
        let path = save(
            dir.path(),
            "scattered.iso",
            &iso(&Disc {
                scatter: true,
                ..disc
            }),
        );
        let found = listed(&path).unwrap();
        assert_eq!(paths(&found), ["/small.txt"]);
        assert!(found.beyond.as_deref().unwrap().contains("extents"));
        assert_eq!(body(&path, &found, "/small.txt"), b"small\n");
    }

    #[test]
    fn a_disc_that_also_carries_udf_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let path = save(
            dir.path(),
            "bridge.iso",
            &iso(&Disc {
                files: &TREE,
                joliet: true,
                udf: true,
                ..Disc::default()
            }),
        );
        let found = listed(&path).unwrap();
        assert_eq!(paths(&found), LONG_NAMES);
        assert!(found.beyond.as_deref().unwrap().contains("UDF"));
    }

    /// Rock Ridge's other entries, written by hand into a disc the builder made: a name too
    /// long for one entry, continued in an area elsewhere, and a symbolic link.
    #[test]
    fn a_rock_ridge_name_goes_on_in_a_continuation_area_and_a_link_says_where_it_points() {
        let dir = tempfile::tempdir().unwrap();
        let files: [(&str, &[u8]); 1] = [("a", b"the file\n")];
        let mut image = iso(&Disc {
            files: &files,
            ..Disc::default()
        });
        // The root is the sector after the terminator; the file's record is its third.
        let root = 18 * SECTOR as usize;
        let file_lba = le32(&image[root + 68 + 2..]);
        let spare = image.len() / SECTOR as usize;
        image.resize(image.len() + SECTOR as usize, 0);

        // `NM` with the "continues" flag, then `CE` to byte 100 of the spare sector.
        let mut first = vec![b'N', b'M', 5 + 5, 1, 1];
        first.extend_from_slice(b"long ");
        first.extend_from_slice(&[b'C', b'E', 28, 1]);
        for n in [spare as u32, 100, 5 + 4] {
            first.extend_from_slice(&both32(n));
        }
        let mut rest = vec![b'N', b'M', 5 + 4, 1, 0];
        rest.extend_from_slice(b"name");
        // And a link: `/`, `usr`, `..`, `li` + `b`.
        let mut link = vec![b'S', b'L', 0, 1, 0];
        link.extend_from_slice(&[
            8, 0, 0, 3, b'u', b's', b'r', 4, 0, 1, 2, b'l', b'i', 0, 1, b'b',
        ]);
        link[2] = link.len() as u8;

        let mut recs = record(
            &[0],
            18,
            SECTOR as u32,
            DIRECTORY,
            &[b'S', b'P', 7, 1, 0xbe, 0xef, 0],
        );
        recs.extend_from_slice(&record(&[1], 18, SECTOR as u32, DIRECTORY, &[]));
        recs.extend_from_slice(&record(b"A.;1", file_lba, 9, 0, &first));
        recs.extend_from_slice(&record(b"B.;1", file_lba, 0, 0, &{
            let mut system = vec![b'N', b'M', 5 + 4, 1, 0];
            system.extend_from_slice(b"link");
            system.extend_from_slice(&link);
            system
        }));
        image[root..root + SECTOR as usize].fill(0);
        image[root..root + recs.len()].copy_from_slice(&recs);
        let at = spare * SECTOR as usize + 100;
        image[at..at + rest.len()].copy_from_slice(&rest);

        let path = save(dir.path(), "rock.iso", &image);
        let found = listed(&path).unwrap();
        assert_eq!(paths(&found), ["/link", "/long name"]);
        assert_eq!(body(&path, &found, "/long name"), b"the file\n");
        let link = found.entries.iter().find(|e| e.path == "/link").unwrap();
        assert_eq!(link.kind, EntryKind::Symlink);
        assert_eq!(link.link_target.as_deref(), Some("/usr/../lib"));
    }

    /// An `.img` is whatever was copied off a device. The ones that are not a compact disc
    /// are not claimed, quietly: no layout, no index, and the answer that lets something
    /// else have the file.
    #[test]
    fn an_image_of_something_else_is_not_claimed() {
        let dir = tempfile::tempdir().unwrap();
        // A FAT12 floppy's boot sector, and the rest of the disk empty.
        let mut floppy = vec![0u8; 1_474_560];
        floppy[..3].copy_from_slice(&[0xeb, 0x3c, 0x90]);
        floppy[3..11].copy_from_slice(b"MSDOS5.0");
        floppy[54..62].copy_from_slice(b"FAT12   ");
        floppy[510..512].copy_from_slice(&[0x55, 0xaa]);
        // Audio: raw sectors with no sync, no header and no file system.
        let audio: Vec<u8> = (0..40 * 2352u32).map(|n| (n % 253) as u8).collect();
        // A file system's descriptor that is not ISO 9660's: UDF alone.
        let mut udf_only = vec![0u8; 40 * 2048];
        udf_only[16 * 2048 + 1..16 * 2048 + 6].copy_from_slice(b"BEA01");
        udf_only[17 * 2048 + 1..17 * 2048 + 6].copy_from_slice(b"NSR03");
        for (name, bytes) in [
            ("floppy.img", floppy),
            ("audio.img", audio.clone()),
            ("audio.nrg", nrg(&audio, 2352, Nero::DaoX, 150 * 2352)),
            ("udf.iso", udf_only),
            ("empty.img", Vec::new()),
            ("short.img", vec![0u8; 100]),
            (
                "footer.nrg",
                b"NER5\xff\xff\xff\xff\xff\xff\xff\xff".to_vec(),
            ),
        ] {
            let path = save(dir.path(), name, &bytes);
            assert!(!is_disc_image(&path), "{name}");
            assert!(matches!(listed(&path), Err(ArcError::Unknown(_))), "{name}");
        }
        assert!(!is_disc_image(&dir.path().join("not-there.img")));
        assert!(could_be_image("DISC.IMG") && could_be_image("track01.bin"));
        assert!(!could_be_image("disc.iso") && !could_be_image("notes.txt"));
    }

    /// A directory that lists itself, and one that lists its parent, are each read once.
    #[test]
    fn a_directory_that_points_back_at_itself_is_not_followed_round() {
        let dir = tempfile::tempdir().unwrap();
        let files: [(&str, &[u8]); 1] = [("in/file.txt", b"x")];
        let mut image = iso(&Disc {
            files: &files,
            ..Disc::default()
        });
        // The root's third record is the folder `IN`: point it back at the root.
        let root = 18 * SECTOR as usize;
        image[root + 68 + 2..root + 68 + 6].copy_from_slice(&18u32.to_le_bytes());
        let path = save(dir.path(), "loop.iso", &image);
        assert_eq!(paths(&listed(&path).unwrap()), ["/IN"]);
    }

    /// Cut anywhere and damaged anywhere, an image lists what it can or says why not, and
    /// what it lists is read or refused. Nothing here may panic, loop or allocate the earth.
    #[test]
    fn a_cut_or_damaged_image_never_panics() {
        let dir = tempfile::tempdir().unwrap();
        let big: Vec<u8> = (0..5_000u32).map(|n| (n % 239) as u8).collect();
        let files: [(&str, &[u8]); 3] = [
            ("docs/deep/notes.txt", b"notes\n"),
            ("big.bin", &big),
            ("Read Me.txt", b"read me\n"),
        ];
        let plain = iso(&Disc {
            files: &files,
            joliet: true,
            rock: true,
            udf: true,
            extent: Some(2048),
            ..Disc::default()
        });
        let wrapped: Vec<(&str, Vec<u8>)> = vec![
            ("plain", plain.clone()),
            ("raw", raw(&plain, 2)),
            ("daox", nrg(&plain, 2048, Nero::DaoX, 150 * 2048)),
            ("etnf", nrg(&raw(&plain, 1), 0, Nero::EtnF, 0)),
        ];
        let limits = Limits {
            entries: 1_000,
            ..Limits::default()
        };
        let try_it = |bytes: &[u8]| {
            let path = save(dir.path(), "damaged.img", bytes);
            let _ = is_disc_image(&path);
            let Ok(found) = index(&path, "damaged", &limits, &CancelToken::new()) else {
                return;
            };
            for e in found.entries.iter().filter(|e| e.kind != EntryKind::Dir) {
                // A damaged length can claim gigabytes: what matters is that reading ends.
                if let Ok(mut bytes) = reader(&path, "damaged", e.at.unwrap(), e.size.min(1 << 20))
                {
                    let _ = io::copy(&mut bytes, &mut io::sink());
                }
            }
        };
        for (label, image) in &wrapped {
            // Cut short: at every sector, and in the middle of each.
            let stride = if *label == "plain" || *label == "daox" {
                2048
            } else {
                2352
            };
            let mut cut = 0;
            while cut < image.len() {
                try_it(&image[..cut]);
                try_it(&image[..(cut + 17).min(image.len())]);
                cut += stride * 3;
            }
            // And a few bytes short of whole, where a Nero image keeps its footer.
            for less in 1..14 {
                try_it(&image[..image.len() - less]);
            }
        }
        // Damaged: every byte of the descriptors and the directories turned over in turn,
        // which is where the numbers a reader follows are.
        let mut seed = 0x2545_f491u32;
        let from = 16 * SECTOR as usize;
        let to = plain.len().min(30 * SECTOR as usize);
        for at in (from..to).filter(|at| plain[*at] != 0) {
            let mut image = plain.clone();
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image[at] = (seed >> 24) as u8;
            try_it(&image);
            image[at] = 0xff;
            try_it(&image);
        }
        // A Nero table of tracks that points anywhere at all.
        let nero = nrg(&plain, 2048, Nero::DaoX, 0);
        let table = nero.windows(4).rposition(|w| w == b"DAOX").unwrap();
        for at in table..nero.len() {
            let mut image = nero.clone();
            image[at] ^= 0xff;
            try_it(&image);
        }
    }

    #[test]
    fn a_disc_with_more_entries_than_the_limit_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let names: Vec<String> = (0..120).map(|n| format!("file-{n:03}.txt")).collect();
        let files: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b"x"[..])).collect();
        let path = save(
            dir.path(),
            "many.iso",
            &iso(&Disc {
                files: &files,
                joliet: true,
                ..Disc::default()
            }),
        );
        // A directory of 120 names runs over several sectors, and all of them are read.
        assert_eq!(listed(&path).unwrap().entries.len(), 120);
        let limits = Limits {
            entries: 100,
            ..Limits::default()
        };
        assert!(matches!(
            index(&path, "many", &limits, &CancelToken::new()),
            Err(ArcError::Refused { .. })
        ));
    }
}
