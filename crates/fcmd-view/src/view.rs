use fcmd_core::{CancelToken, VPath};
use unicode_width::UnicodeWidthChar;

use crate::decode::{detect, looks_binary, Codepage};
use crate::disasm::{self, Arch, Binary, DisasmError, Format};
use crate::nav::{next_line_start, prev_line_start, read_line, snap_to_line};
use crate::search::{find, Match, Pattern, SearchError, SearchMode};
use crate::source::Source;
use crate::structure::{self, Structure};
use crate::{il, jvm};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Text,
    /// Raw bytes as characters, fixed width: for files where decoding lies.
    Dump,
    Hex,
    /// Machine code as instructions.
    Disasm,
    /// Markdown with the marks taken off and the space they held put to use: headings
    /// ruled, lists bulleted, tables drawn. `F2` goes back to the source.
    Markdown,
    /// A tabular file as a table: a heading that stays put, columns, a row at a time
    /// (SPEC 05 §1.11). `F2` goes back to the source, which is sometimes what one came for.
    Table,
    /// A picture, drawn in half blocks (SPEC 05 §1.14). A `.png` opens this way by itself,
    /// and `F4` walks on to the dump and the hex for the times one came for the bytes.
    Image,
}

impl Mode {
    /// The letter the status line shows, as FAR does.
    pub fn letter(self) -> char {
        match self {
            Mode::Text => 't',
            Mode::Dump => 'd',
            Mode::Hex => 'h',
            Mode::Disasm => 'a',
            Mode::Markdown => 'm',
            Mode::Table => 'b',
            Mode::Image => 'i',
        }
    }

    /// The mode a letter names, for the state file: `t` is text, `h` is hex (SPEC 05 §1.12).
    ///
    /// A letter nobody knows is no mode at all rather than a guess, because a file remembered
    /// in a mode this build does not have should open the way a new file does.
    pub fn from_letter(letter: char) -> Option<Mode> {
        match letter {
            't' => Some(Mode::Text),
            'd' => Some(Mode::Dump),
            'h' => Some(Mode::Hex),
            'a' => Some(Mode::Disasm),
            'm' => Some(Mode::Markdown),
            'i' => Some(Mode::Image),
            'b' => Some(Mode::Table),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Text => "text",
            Mode::Dump => "dump",
            Mode::Hex => "hex",
            Mode::Disasm => "disasm",
            Mode::Markdown => "markdown",
            Mode::Image => "image",
            Mode::Table => "table",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrap {
    Off,
    Char,
    Word,
}

impl Wrap {
    /// The wrap a word names, as the state file and the settings spell it.
    pub fn parse(text: &str) -> Option<Wrap> {
        match text.trim() {
            "off" => Some(Wrap::Off),
            "char" => Some(Wrap::Char),
            "word" => Some(Wrap::Word),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Wrap::Off => "no wrap",
            Wrap::Char => "wrap",
            Wrap::Word => "word wrap",
        }
    }

    /// The one word the settings and the state file use, which is not what the status line
    /// says: a frame reads `word wrap` and a file reads `word`.
    pub fn word(self) -> &'static str {
        match self {
            Wrap::Off => "off",
            Wrap::Char => "char",
            Wrap::Word => "word",
        }
    }
}

/// What `start_disasm` did: rows of instructions, or a generated listing shown as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Started {
    Instructions,
    Derived(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Text,
    Hex,
    Dump,
    /// A disassembled instruction.
    Code,
    /// A heading inside the disassembly: a symbol, a section, the file summary.
    Label,
}

/// One rendered row, ready for the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Offset in the file this row starts at.
    pub offset: u64,
    pub text: String,
    /// Character ranges to highlight (search hits), as `(start, len)` in characters.
    pub hits: Vec<(usize, usize)>,
    pub kind: RowKind,
    /// How the row is to be coloured, where the row was rendered rather than read: Markdown
    /// mode fills this, and every other mode leaves it empty and is coloured by its kind.
    pub spans: Vec<crate::markdown::Span>,
}

/// The cell of a dBase table that a command which edits would act on.
#[cfg(feature = "dbf")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbfHere {
    /// Which record of the file, whatever the view is sorted or filtered to.
    pub record: usize,
    /// Which field, or `None` on the column of the deletion flag.
    pub field: Option<usize>,
    pub deleted: bool,
    /// What the record shows, field by field: what is offered to be typed over.
    pub cells: Vec<String>,
}

/// What asking for the marked rows alone did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkedOnly {
    /// The view is the marked rows, this many of them.
    On(usize),
    /// Every row again.
    Off,
    /// Nothing is marked, so there is nothing to keep the view to.
    NoneMarked,
    /// More records than a sorted or filtered view will walk: nothing changed.
    TooMany,
}

/// What asking for the whole of a memo did.
#[cfg(feature = "dbf")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoShown {
    /// The viewer now shows the memo's text; [`Viewer::memo_back`] is the way back.
    Shown,
    /// The cell under the cursor is not a memo of text.
    NotMemo,
    /// A memo field with nothing to show: empty, or its file is not beside the table.
    Nothing,
}

/// The table a memo was opened from, kept whole while the viewer shows the memo's text:
/// the file, and where in it the reader was.
struct Parked {
    source: Box<dyn Source>,
    mode: Mode,
    base_mode: Mode,
    codepage: Codepage,
    codepage_label: Option<String>,
    top: u64,
    col: usize,
    table_row: usize,
    table_cursor: usize,
    structure: Option<Option<Structure>>,
}

/// The file under an office document that is being shown as its text: the viewer's source
/// is the text while it is, and this is the way back to the bytes.
struct Under {
    source: Box<dyn Source>,
    base_mode: Mode,
    codepage: Codepage,
    codepage_label: Option<String>,
}

/// What the status line needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub name: String,
    pub mode: Mode,
    pub wrap: Wrap,
    /// What the code page is called: the name the user gave it where there is one, and the
    /// program's own otherwise, which is why it is owned rather than borrowed.
    pub codepage: String,
    pub offset: u64,
    pub len: u64,
    pub percent: u16,
    pub follow: bool,
    pub search: Option<String>,
    pub bookmarks: Vec<usize>,
    /// What this file is, when we recognised a compiled format.
    pub binary: Option<String>,
    /// Set when we are looking at generated text (a decompiler's output, a bytecode listing).
    pub derived: Option<String>,
    /// In table mode: what it was read as, the delimiter that was guessed, the shape of the
    /// table and what was left out (SPEC 05 §1.11).
    pub table: Option<String>,
}

/// Tabs expand to the next multiple of this unless the configuration says otherwise. Eight is
/// what a terminal, `cat` and FAR all use, so a file whose author lined something up with tabs
/// looks here as it looks everywhere else.
pub const TAB_WIDTH: usize = 8;

/// The widths a hex dump is drawn at: blocks of eight, which is the group the dump itself
/// puts a gap between. The arrows in hex mode step through these (SPEC 05 §2).
pub const HEX_STEPS: [usize; 8] = [8, 16, 24, 32, 40, 48, 56, 64];

/// The largest file the Markdown view will render. Rendering needs the whole document, so
/// this is the one place the viewer reads more than a screenful — four megabytes is a very
/// long README and a very short log.
pub const MARKDOWN_LIMIT: u64 = 4 * 1024 * 1024;

/// The largest office document whose text is laid out (SPEC 05 §1.16). The file, that is: a
/// report is mostly its pictures, which are never read, so this is generous. What is
/// actually read out of it has limits of its own — [`crate::document::XML_LIMIT`] for the
/// XML and the Markdown limit above for the text that comes of it.
pub const DOCUMENT_LIMIT: u64 = 256 * 1024 * 1024;

/// The largest playlist laid out as a list (SPEC 05 §1.17). The list is rendered as a
/// document is, whole, and what it is rendered from has to stay under [`MARKDOWN_LIMIT`]
/// with a line of its own added to every entry; a megabyte is ten thousand songs.
pub const PLAYLIST_LIMIT: u64 = 1024 * 1024;

/// The largest file table mode will read whole (SPEC 05 §1.11).
///
/// Larger than the Markdown limit, because a table is data and a README is prose: a 16 MB CSV
/// is an ordinary export, while a 16 MB Markdown file is somebody's mistake. Above this the
/// file opens as text, which is the viewer's usual promise — a window at a time, whatever the
/// size.
pub const TABLE_LIMIT: u64 = 16 * 1024 * 1024;

/// How large a picture file is read (SPEC 05 §1.14). A picture is decoded whole — there is
/// no first screenful of a PNG — so the limit is on the file rather than on what is drawn.
/// A quarter of a gigabyte is a photograph with room to spare and a RAW scan without.
pub const PICTURE_LIMIT: u64 = 256 * 1024 * 1024;

/// How much of an encoded file is decoded in one go (SPEC 05 §1.13).
///
/// The whole file at once, because base64 and its kin are only meaningful whole: a window
/// into the middle of one would decode to bytes offset by whatever the window cut through.
/// Thirty-two mebibytes of payload is twenty-four of bytes, which is a certificate, a key, an
/// attachment or a `data:` URI with room to spare, and a file larger than that is not one
/// somebody is reading by eye — `Files → Decode` is the way to those.
pub const BASE64_LIMIT: u64 = 32 * 1024 * 1024;
/// The largest binary form turned into text; a form is a few hundred kilobytes at most.
const DFM_LIMIT: u64 = 16 * 1024 * 1024;

/// What `Alt+B` made of a file, for the status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedView {
    pub format: fcmd_core::codec::Format,
    /// How many bytes came out.
    pub bytes: usize,
    /// The name they go by: the one the file carried, or its own without the extension.
    pub name: String,
    /// How many more files the same one holds, which the viewer does not show.
    pub others: usize,
    /// Whether the format carried a checksum, which then matched.
    pub checked: bool,
}

/// How far above the window the viewer reads to know what the first row starts inside: a
/// block comment opened up there still colours the rows on screen. A megabyte covers the
/// biggest picture a form carries as text and is read in a moment.
const SYNTAX_LOOKBACK: u64 = 1024 * 1024;

/// A film in the viewer: what it is and which of its frames is on screen (SPEC 05 §1.15).
#[derive(Debug, Clone, PartialEq)]
pub struct FilmState {
    pub film: crate::media::Film,
    /// The moment of the frame on screen, in seconds.
    pub at: f64,
    /// The moment last asked for. It runs ahead of `at` while a frame is being fetched, so
    /// three quick steps are three tenths and not one.
    pub want: f64,
    /// Is it playing? Frames then arrive on their own until the film ends or `Space` stops it.
    pub playing: bool,
}

/// A number no other picture in this process has. One counter for every viewer, so the quick
/// view's picture and the viewer's can share a cache of what was encoded for the screen.
fn next_picture_serial() -> u64 {
    static NEXT: portable_atomic::AtomicU64 = portable_atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The film in a file on this disk, read from its container. For a worker: it reads as much
/// of the file as the container's index takes, which is megabytes on a long film.
pub fn film_in(path: &std::path::Path) -> Option<crate::media::Film> {
    let mut source = crate::source::FileSource::open(path).ok()?;
    let head = source.read_vec(0, 64).ok()?;
    let len = source.len();
    crate::media::film(&mut SourceBytes(&mut source), &head, len)
}

pub struct Viewer {
    source: Box<dyn Source>,
    pub path: VPath,
    pub mode: Mode,
    /// What `F4` toggles back to from hex.
    pub base_mode: Mode,
    pub wrap: Wrap,
    pub codepage: Codepage,
    /// What to call the code page, when the user has given it a name of its own. The viewer
    /// does not read the configuration, so the name is handed to it with the page.
    pub codepage_label: Option<String>,
    /// Offset of the first visible row (always a line start in text mode).
    pub top: u64,
    /// Which wrapped segment of that line is on the first row.
    pub top_sub: usize,
    /// Horizontal scroll, in characters (text mode without wrap only).
    pub col: usize,
    pub bytes_per_row: usize,
    pub follow: bool,
    /// The length the last follow step saw: the view only moves when the file has grown, so
    /// scrolling back while following is not undone every second.
    follow_len: u64,
    pub bookmarks: [Option<u64>; 10],
    /// Is the key bar drawn below the content? FAR's `Ctrl+B`.
    ///
    /// This and the two below are the chrome the reader is allowed to take away one piece at a
    /// time, to give a long line or a wide hex dump the whole window. The viewer only keeps the
    /// answer — it draws nothing itself, and a caller that has not asked about these fields
    /// behaves exactly as it did before they existed. The defaults are therefore what the
    /// screen shows today: a key bar and a status line, and no scrollbar, which the viewer has
    /// never had.
    pub show_key_bar: bool,
    /// Is the status line drawn? FAR's `Ctrl+Shift+B`.
    pub show_status_line: bool,
    /// Is the scrollbar drawn? FAR's `Ctrl+S`.
    pub show_scrollbar: bool,
    /// What a tab expands to, in columns. Eight unless the configuration says otherwise.
    pub tab_width: usize,
    /// The decoded picture, once it has been asked for: `None` = not looked yet,
    /// `Some(Err(…))` = looked and it is not one, or is one this cannot read (SPEC 05 §1.14).
    picture: Option<Result<std::sync::Arc<crate::picture::Picture>, String>>,
    /// Which picture that is, out of every one this process has held: a new number for each
    /// decode and each frame, so what was encoded for the screen from one picture is never
    /// drawn for another (SPEC 05 §1.14a).
    picture_serial: u64,
    /// Do the first bytes look like a container that could hold a film (SPEC 05 §1.15)?
    may_be_film: bool,
    /// The number of the last frame asked for. An answer carrying an older number is for a
    /// position the reader has already left, and is dropped.
    film_ask: u64,
    /// The film whose frame is on screen, once one has arrived.
    pub film: Option<FilmState>,
    /// Where the film is as a file on this disk, for the program that reads its frames: the
    /// path shown may be on a server, and this is the copy that was fetched.
    pub film_file: Option<std::path::PathBuf>,
    /// The first bytes say this is sound — MP3, FLAC, Ogg, WAVE, AIFF, an MPEG-4 audio file —
    /// which a program on the machine can play (SPEC 05 §1.15).
    may_be_sound: bool,
    /// Where that sound is as a file on this disk, for the player; set by whoever opened the
    /// viewer, the way [`Viewer::film_file`] is.
    pub sound_file: Option<std::path::PathBuf>,
    /// How large a picture file this viewer will decode. [`PICTURE_LIMIT`] for the one `F3`
    /// opens, where the reader asked for this file and will wait for it; much smaller for the
    /// quick view, where the cursor walks a directory of photographs and every step would
    /// otherwise be a decode on the drawing thread.
    picture_limit: u64,
    /// Structure of the compiled file, once we have looked.
    pub binary: Option<Binary>,
    /// Is the structure pane open (SPEC 05 §1.8)?
    pub show_structure: bool,
    /// The decoded shape of the file: `None` = not looked yet, `Some(None)` = looked and it is
    /// not a format the pane knows, which is the common case.
    structure: Option<Option<Structure>>,
    /// What each visible disassembly row can follow: (row offset, target).
    pub disasm_targets: Vec<(u64, disasm::Target)>,
    /// Offsets we followed a branch from, so there is a way back (SPEC 05 §1.9).
    pub branch_stack: Vec<u64>,
    /// The rendered Markdown and the width it was rendered at. Unlike every other mode this
    /// one needs the whole document — a table's columns cannot be laid out from the part of
    /// it that is on screen — so it is rendered once and kept, and rendered again when the
    /// window changes width. That is also why it is limited to files under
    /// [`MARKDOWN_LIMIT`]: a reader of a 40 GB log gets the viewer's usual promise, and a
    /// reader of a README gets its columns lined up.
    markdown: Option<(usize, Vec<crate::markdown::Line>)>,
    /// The office document whose text is on screen (SPEC 05 §1.16), when one is: the file
    /// itself, put aside while the viewer reads the text made from it.
    document: Option<Under>,
    /// The folder a playlist's relative paths start from, when the playlist is a file on
    /// this disk; set by whoever opened the viewer, the way [`Viewer::film_file`] is.
    /// Without it no entry is looked for, and none is marked as missing.
    pub playlist_dir: Option<std::path::PathBuf>,
    /// The playlist on screen as a list: how many entries, and how many of its local
    /// files are not there.
    playlist: Option<(usize, usize)>,
    /// The rendered line the last search in a document's text stopped on, as the pair that
    /// names it; the search goes on from the line after.
    rendered_match: Option<(u64, usize)>,
    /// The parsed table, in table mode. Like the rendered Markdown above it needs the whole
    /// file — a column's width cannot be known from the part of it that is on screen — so it
    /// is parsed once and kept, and the mode is only offered for files under
    /// [`TABLE_LIMIT`].
    table: Option<crate::table::Table>,
    /// The memo file beside a dBase table, when there is one and it could be opened: a
    /// `.dbt` or an `.fpt`, which is where the text of a memo field actually lives. The
    /// caller opens it and hands it over, because what a path means — on disk, inside an
    /// archive, on a server — is not something the viewer decides.
    memo: Option<Box<dyn Source>>,
    /// Which row of the table is on the first row of the screen. The table's own position:
    /// `top` carries the byte offset of that record, for the search and the bookmarks.
    pub table_row: usize,
    /// The row the cursor is on, counted in the view's rows like `table_row`: what `Ins` and
    /// `Shift` with an arrow mark, and what `Ctrl+C` copies when nothing is marked.
    pub table_cursor: usize,
    /// How many rows of records the window last had room for, so that moving the cursor
    /// knows when the window has to follow it.
    table_page: usize,
    /// The records marked for copying, by record number, so a sort or a filter does not
    /// move a mark onto another record.
    table_marked: std::collections::BTreeSet<usize>,
    /// Whether the first line of delimited text is the heading, when the reader has said so
    /// (`Ctrl+H`); `None` while it is guessed.
    table_header: Option<bool>,
    /// The sheet of a workbook table mode shows, and the names of them all (`Ctrl+PgDn`).
    sheet: usize,
    sheet_names: Vec<String>,
    /// Which page of the sheet's rows is the table, from zero (issue #113): a sheet is read
    /// [`crate::document::SHEET_ROWS`] rows at a time, and moving past either end of the
    /// page reads the next one or the one before.
    sheet_page: usize,
    /// What the page read said about the rest: rows after it, the height the sheet gives
    /// itself, columns or XML left out, and how many rows of the sheet the page holds.
    sheet_more: bool,
    sheet_total: Option<usize>,
    sheet_cut: bool,
    sheet_page_rows: usize,
    /// The heading of the sheet's first page, put over every page after it, so that the
    /// columns keep their names however far down the sheet one goes.
    sheet_heading: Option<Vec<String>>,
    /// Why the workbook on screen could not be read as a table, so that the reader is told
    /// rather than shown the bytes of its zip without a word.
    sheet_error: Option<crate::document::DocumentError>,
    /// The table under a memo that is being read whole, to go back to.
    parked: Option<Parked>,
    /// The code page a dBase table that names none was told it is in. Kept here and not
    /// in the table, which is read again after every write that moves its records.
    #[cfg(feature = "dbf")]
    dbf_page: Option<crate::dbf::Page>,
    /// Cursor and scroll inside the pane, and whether the keys go to it.
    pub struct_cursor: usize,
    struct_top: usize,
    pub struct_focus: bool,
    /// Name of the producer when the content is generated (`javap`, `IL`, `wasm2wat`, …).
    pub derived: Option<String>,
    /// When what is shown was decoded out of the file (`Alt+B`): the name the decoded bytes
    /// go by, which is what `Shift+F2` offers to save them as.
    decoded: Option<String>,
    /// Where the last colouring scan stopped and what it was inside there: the offset of the
    /// first row then on screen, the syntax and the code page it was read with. Scrolling
    /// down a line carries on from here instead of reading the whole stretch above again.
    syntax_memo: Option<(u64, &'static str, Codepage, fcmd_syntax::State)>,
    /// Set when the file was too large to parse and we are sweeping raw bytes; carries the
    /// limit, for the status line.
    raw_disasm: Option<u64>,
    /// Offsets the disassembly scrolled down through, so scrolling up is exact instead of
    /// heuristic: backward decoding of a variable-length instruction set can only guess.
    disasm_trail: Vec<u64>,
    pattern: Option<Pattern>,
    query: Option<String>,
    pub last_match: Option<Match>,
    /// Offsets the user came from, for "undo position".
    history: Vec<(u64, usize)>,
}

/// The structure reader asks for bytes at an offset; the viewer already has something that
/// does exactly that, whatever the file is sitting on.
struct SourceBytes<'a>(&'a mut dyn Source);

impl structure::Bytes for SourceBytes<'_> {
    fn at(&mut self, offset: u64, len: usize) -> Vec<u8> {
        self.0.read_vec(offset, len).unwrap_or_default()
    }

    fn len(&mut self) -> u64 {
        self.0.len()
    }
}

impl std::fmt::Debug for Viewer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Viewer")
            .field("path", &self.path)
            .field("mode", &self.mode)
            .field("wrap", &self.wrap)
            .field("codepage", &self.codepage)
            .field("top", &self.top)
            .field("query", &self.query)
            .finish_non_exhaustive()
    }
}

impl Viewer {
    /// Open a source: the codepage is detected from the first bytes, and a file that looks
    /// binary opens in dump mode instead of pretending to be text.
    pub fn new(mut source: Box<dyn Source>, path: VPath) -> Self {
        let head = source.read_vec(0, 4096).unwrap_or_default();
        let codepage = detect(&head);
        let binary = looks_binary(&head);
        // A picture opens as the picture (SPEC 05 §1.14): that is what somebody pressing
        // `F3` on a `.png` came for. `F4` walks on to the dump and the hex for the times
        // they came for the bytes instead, and `base_mode` is the dump because that is what
        // this file is underneath.
        let picture = crate::picture::is_picture(&head);
        let base_mode = if binary { Mode::Dump } else { Mode::Text };
        let mode = if picture { Mode::Image } else { base_mode };
        let form = crate::dfm::is_binary_form(&head);
        let mut viewer = Viewer {
            source,
            path,
            mode,
            base_mode,
            wrap: Wrap::Off,
            codepage,
            codepage_label: None,
            top: 0,
            top_sub: 0,
            col: 0,
            bytes_per_row: 16,
            follow: false,
            follow_len: 0,
            bookmarks: [None; 10],
            show_key_bar: true,
            show_status_line: true,
            show_scrollbar: false,
            tab_width: TAB_WIDTH,
            picture: None,
            picture_serial: 0,
            may_be_film: crate::media::may_be_film(&head),
            film_ask: 0,
            film: None,
            may_be_sound: crate::media::may_be_sound(&head),
            film_file: None,
            sound_file: None,
            picture_limit: PICTURE_LIMIT,
            binary: None,
            show_structure: false,
            structure: None,
            disasm_targets: Vec::new(),
            branch_stack: Vec::new(),
            markdown: None,
            document: None,
            playlist_dir: None,
            playlist: None,
            rendered_match: None,
            table: None,
            memo: None,
            table_row: 0,
            table_cursor: 0,
            table_page: 20,
            table_marked: Default::default(),
            table_header: None,
            sheet: 0,
            sheet_names: Vec::new(),
            sheet_page: 0,
            sheet_more: false,
            sheet_total: None,
            sheet_cut: false,
            sheet_page_rows: 0,
            sheet_heading: None,
            sheet_error: None,
            parked: None,
            #[cfg(feature = "dbf")]
            dbf_page: None,
            struct_cursor: 0,
            struct_top: 0,
            struct_focus: false,
            derived: None,
            decoded: None,
            syntax_memo: None,
            raw_disasm: None,
            disasm_trail: Vec::new(),
            pattern: None,
            query: None,
            last_match: None,
            history: Vec::new(),
        };
        // A Delphi form saved in binary opens as the text Delphi shows for it: that is what
        // somebody pressing `F3` on a `.dfm` came to read. `F4` goes back to the bytes.
        if form {
            viewer.as_form_text();
        }
        viewer
    }

    /// A binary Delphi form (`TPF0`) shown as its text. Returns false when the file is not one,
    /// or cannot be read whole, and leaves the viewer as it was.
    pub fn as_form_text(&mut self) -> bool {
        if self.derived.is_some() || self.source.len() > DFM_LIMIT {
            return false;
        }
        let len = self.source.len() as usize;
        let Ok(bytes) = self.source.read_vec(0, len) else {
            return false;
        };
        match crate::dfm::to_text(&bytes) {
            Ok(text) => {
                self.show_derived("form", text);
                true
            }
            Err(_) => false,
        }
    }

    /// A form inside a program, at its file offset: shown as its text, as if it were its own
    /// `.dfm`. False when the bytes there are not a form.
    pub fn form_at(&mut self, offset: u64) -> bool {
        let len = self.source.len();
        if offset >= len {
            return false;
        }
        let want = (len - offset).min(DFM_LIMIT) as usize;
        let Ok(bytes) = self.source.read_vec(offset, want) else {
            return false;
        };
        match crate::dfm::to_text(&bytes) {
            Ok(text) => {
                self.show_derived("form", text);
                true
            }
            Err(_) => false,
        }
    }

    /// Hand the viewer the memo file beside a dBase table — the `.dbt` or `.fpt` whose
    /// blocks its memo fields point at. Without it a memo cell says `memo:42`, which is the
    /// block number and all there is to say; with it the cell says what is in the block.
    pub fn attach_memo(&mut self, memo: Box<dyn Source>) {
        self.memo = Some(memo);
    }

    pub fn len(&mut self) -> u64 {
        self.source.len()
    }

    pub fn is_empty(&mut self) -> bool {
        self.source.len() == 0
    }

    /// `Enter` in the disassembly: the branch on the top row, if it has one. The viewer has no
    /// cursor of its own in this mode, so the row at the top is the one being read.
    pub fn follow_branch(&mut self) -> Option<u64> {
        let from = self.top;
        let target = self
            .disasm_targets
            .iter()
            .find(|(offset, _)| *offset == from)
            .and_then(|(_, t)| t.offset)?;
        self.branch_stack.push(from);
        self.jump(target);
        Some(target)
    }

    /// `Backspace`: back where the last branch was followed from.
    pub fn unfollow_branch(&mut self) -> bool {
        match self.branch_stack.pop() {
            Some(offset) => {
                self.jump(offset);
                true
            }
            None => false,
        }
    }

    /// What the top row can follow, for the status line and the key bar.
    pub fn branch_target(&self) -> Option<&disasm::Target> {
        self.disasm_targets
            .iter()
            .find(|(offset, _)| *offset == self.top)
            .map(|(_, t)| t)
    }

    // ── chrome ─────────────────────────────────────────────────────────────────────────────

    /// `Ctrl+B`: show or hide the key bar. Returns the state it left, which is what the caller
    /// has to redraw for.
    pub fn toggle_key_bar(&mut self) -> bool {
        self.show_key_bar = !self.show_key_bar;
        self.show_key_bar
    }

    /// `Ctrl+Shift+B`: show or hide the status line.
    pub fn toggle_status_line(&mut self) -> bool {
        self.show_status_line = !self.show_status_line;
        self.show_status_line
    }

    /// `Ctrl+S`: show or hide the scrollbar.
    pub fn toggle_scrollbar(&mut self) -> bool {
        self.show_scrollbar = !self.show_scrollbar;
        self.show_scrollbar
    }

    // ── structure pane (SPEC 05 §1.8) ──────────────────────────────────────────────────────

    /// What this file is, decoded. Read once, lazily: a file that is not an executable costs
    /// one 4 KiB read to find out.
    pub fn structure(&mut self) -> Option<&Structure> {
        if self.structure.is_none() {
            let decoded = structure::read(&mut SourceBytes(self.source.as_mut()));
            self.structure = Some(decoded);
        }
        self.structure.as_ref().and_then(|s| s.as_ref())
    }

    /// `F11`: open or close the pane. Returns false when there is nothing to show, so the
    /// caller can say so instead of opening an empty frame.
    pub fn toggle_structure(&mut self) -> bool {
        if self.show_structure {
            self.show_structure = false;
            self.struct_focus = false;
            return true;
        }
        if self.structure().is_none() {
            return false;
        }
        self.show_structure = true;
        self.struct_focus = true;
        true
    }

    /// `Tab`: move the keys between the content and the pane.
    pub fn toggle_struct_focus(&mut self) {
        if self.show_structure {
            self.struct_focus = !self.struct_focus;
        }
    }

    /// The pane's visible rows, with the cursor's index among them.
    pub fn structure_rows(&mut self, height: u16) -> (Vec<structure::Row>, usize) {
        let top = self.struct_top;
        let cursor = self.struct_cursor;
        let Some(s) = self.structure() else {
            return (Vec::new(), 0);
        };
        let rows: Vec<structure::Row> = s
            .rows
            .iter()
            .skip(top)
            .take(height as usize)
            .cloned()
            .collect();
        (rows, cursor.saturating_sub(top))
    }

    pub fn structure_len(&mut self) -> usize {
        self.structure().map(|s| s.rows.len()).unwrap_or(0)
    }

    /// Move the pane's cursor, keeping it on screen. Group headings are skipped on the way,
    /// because they are labels, not destinations.
    pub fn structure_move(&mut self, delta: isize, height: u16) {
        let len = self.structure_len();
        if len == 0 {
            return;
        }
        let last = len - 1;
        let mut at = self.struct_cursor.min(last) as isize + delta;
        at = at.clamp(0, last as isize);
        self.struct_cursor = at as usize;
        let height = height.max(1) as usize;
        if self.struct_cursor < self.struct_top {
            self.struct_top = self.struct_cursor;
        } else if self.struct_cursor >= self.struct_top + height {
            self.struct_top = self.struct_cursor + 1 - height;
        }
    }

    pub fn structure_home(&mut self) {
        self.struct_cursor = 0;
        self.struct_top = 0;
    }

    pub fn structure_end(&mut self, height: u16) {
        let len = self.structure_len();
        self.struct_cursor = len.saturating_sub(1);
        self.struct_top = len.saturating_sub(height.max(1) as usize);
    }

    /// `Enter` in the pane: where the row points, if anywhere.
    pub fn structure_target(&mut self) -> Option<u64> {
        let at = self.struct_cursor;
        self.structure()?.rows.get(at)?.offset
    }

    /// `Enter` on a row of the structure pane that names a text — an image model's prompt
    /// graph, its workflow, its settings: the whole of it, JSON laid out, as a view derived
    /// from the file (`F4` goes back to the bytes). False when the row is not one of those,
    /// or the text is no longer where it was.
    pub fn structure_text(&mut self) -> bool {
        let at = self.struct_cursor;
        let Some(row) = self.structure().and_then(|s| s.rows.get(at)).cloned() else {
            return false;
        };
        // The cover of a song: the picture itself, drawn as a picture file is.
        if row.label == "cover" {
            if let Some(offset) = row.offset {
                return self.show_cover(offset);
            }
        }
        if row.kind != crate::structure::RowKind::Text {
            return false;
        }
        let Some(offset) = row.offset else {
            return false;
        };
        let Some(text) = self.text_at(offset) else {
            return false;
        };
        self.show_derived("metadata", crate::aigen::readable(&text));
        true
    }

    /// Show the picture an MP3 or a FLAC carries in the frame or block at `offset`, as the
    /// viewer shows a picture file. `false` when it is not one the decoder reads, and the
    /// viewer is left as it was.
    fn show_cover(&mut self, offset: u64) -> bool {
        let Ok(head) = self.source.read_vec(0, 10) else {
            return false;
        };
        let len = self.source.len();
        let want = (len.saturating_sub(offset)).min(self.picture_limit) as usize;
        let Ok(block) = self.source.read_vec(offset, want) else {
            return false;
        };
        let Some(bytes) = crate::tags::picture_at(&head, &block) else {
            return false;
        };
        match crate::picture::read(&bytes) {
            Ok(picture) => {
                self.picture = Some(Ok(std::sync::Arc::new(picture)));
                self.picture_serial = next_picture_serial();
                // The mode only: `F2` goes back to the bytes, and the base the `F4` wheel
                // turns on stays the one a sound file has.
                self.mode = Mode::Image;
                self.col = 0;
                true
            }
            Err(_) => false,
        }
    }

    /// The text at `offset`: a PNG text chunk when one starts there, otherwise an EXIF value.
    fn text_at(&mut self, offset: u64) -> Option<String> {
        // An ID3v2 frame — the lyrics of an MP3 — read by the tag's own rules.
        let tag = self.source.read_vec(0, 10).ok()?;
        if tag.starts_with(b"ID3") {
            let frame = self.source.read_vec(offset, 10).ok()?;
            if matches!(frame.get(..4), Some(b"USLT") | Some(b"COMM")) {
                let major = tag[3];
                let size = if major == 4 {
                    frame[4..8]
                        .iter()
                        .fold(0usize, |n, &b| (n << 7) | usize::from(b & 0x7F))
                } else {
                    u32::from_be_bytes(frame[4..8].try_into().ok()?) as usize
                };
                if size > crate::aigen::TEXT_LIMIT {
                    return None;
                }
                let whole = self.source.read_vec(offset, 10 + size).ok()?;
                return crate::tags::id3_frame_text(major, &whole);
            }
        }
        let head = self.source.read_vec(offset, 8).ok()?;
        if let Some(kind) = head
            .get(4..8)
            .filter(|k| matches!(*k, b"tEXt" | b"zTXt" | b"iTXt"))
        {
            let size = u32::from_be_bytes(head[..4].try_into().ok()?) as usize;
            if size > crate::aigen::TEXT_LIMIT {
                return None;
            }
            let kind = kind.to_vec();
            let body = self.source.read_vec(offset + 8, size).ok()?;
            return crate::aigen::chunk_text(&kind, &body).map(|(_, v)| v);
        }
        let len = self.source.len();
        let want = (len.saturating_sub(offset) as usize).min(crate::aigen::TEXT_LIMIT);
        let bytes = self.source.read_vec(offset, want).ok()?;
        let key = if bytes.starts_with(b"UNICODE\0") || bytes.starts_with(b"ASCII\0\0\0") {
            "UserComment"
        } else {
            "text"
        };
        Some(crate::aigen::exif_value(key, &bytes))
    }

    /// One line of identity for the pane's title.
    pub fn structure_summary(&mut self) -> Option<String> {
        self.structure().map(|s| s.summary.clone())
    }

    // ── modes ──────────────────────────────────────────────────────────────────────────────

    /// `F2`: in text mode toggle wrapping; in dump mode switch to text; in hex go to the base.
    pub fn toggle_wrap(&mut self) {
        match self.mode {
            Mode::Text => {
                self.wrap = match self.wrap {
                    Wrap::Off => Wrap::Char,
                    Wrap::Char => Wrap::Word,
                    Wrap::Word => Wrap::Off,
                };
                if self.wrap != Wrap::Off {
                    self.col = 0;
                }
            }
            // From a rendered document, a picture or a dump, `F2` is the way to the source.
            Mode::Dump | Mode::Markdown | Mode::Table | Mode::Image => self.set_mode(Mode::Text),
            // From hex or disassembly, F2 goes back to whatever text/dump mode we came from.
            Mode::Hex | Mode::Disasm => {
                let base = self.base_mode;
                self.set_mode(base);
            }
        }
    }

    /// `F4`: hex and back.
    pub fn toggle_hex(&mut self) {
        if self.mode == Mode::Hex {
            let base = self.base_mode;
            self.set_mode(base);
        } else {
            self.set_mode(Mode::Hex);
        }
    }

    pub fn set_mode(&mut self, mut mode: Mode) {
        // Any other way of reading a document is a way of reading the file, so the file
        // comes back first. Its "text" is whatever it opened as before it was laid out,
        // which for a zip is the dump: the key that shows a README's source shows this
        // one's too, and its source is bytes.
        if mode != Mode::Markdown {
            if let Some(base) = self.leave_document() {
                if mode == Mode::Text {
                    mode = base;
                }
            }
        } else if self.document.is_none() && Self::lays_out(&self.path.display_name()) {
            // The laid-out mode of a document is its text or nothing: a file remembered
            // in this mode, or opened after another that was in it, is asked for here
            // without anybody having made the text, and Markdown laid out over the bytes
            // of a zip is noise. One that cannot be read stays as it is.
            let _ = self.as_document();
            return;
        }
        if mode != Mode::Hex {
            self.base_mode = mode;
        }
        self.mode = mode;
        self.col = 0;
        // Keep the position: snap to what the new mode can show.
        let top = self.top;
        self.goto(top);
    }

    /// Read the file's structure (format, architecture, sections, symbols) if we have not yet.
    ///
    /// Files above [`disasm::MAX_PARSE`] are parsed from their first bytes only, and the result
    /// says so, rather than pulling a gigabyte into memory.
    pub fn analyze(&mut self) -> Result<&Binary, DisasmError> {
        if self.binary.is_none() {
            let len = self.source.len();
            let cap = disasm::MAX_PARSE as u64;
            if len > cap {
                return Err(DisasmError::TooLarge {
                    limit: cap / (1024 * 1024),
                });
            }
            let bytes = self
                .source
                .read_vec(0, len as usize)
                .map_err(|e| DisasmError::Parse(e.to_string()))?;
            self.binary = Some(disasm::analyze(&bytes, true)?);
        }
        Ok(self.binary.as_ref().expect("just analysed"))
    }

    /// Switch to disassembly, jumping to the code section the first time.
    ///
    /// Bytecode formats produce a listing instead of instruction rows, because that is how
    /// they are read: a `.class` file becomes a `javap`-style listing and a managed PE an IL
    /// listing, both in process. A file too large to parse structurally is still
    /// disassembled, as a raw sweep from where the cursor already is, using the host
    /// architecture; the status line says so.
    pub fn start_disasm(&mut self) -> Result<Started, DisasmError> {
        // It is the file that is disassembled, never the text made from it.
        self.leave_document();
        match self.format() {
            Format::JavaClass => {
                let bytes = self.whole_file()?;
                let text = jvm::listing(&bytes).map_err(|e| DisasmError::Parse(e.to_string()))?;
                self.show_derived("bytecode", text);
                return Ok(Started::Derived("bytecode"));
            }
            // A module is bytecode, so a raw sweep with the host architecture would be
            // nonsense rather than a fallback: it is printed as its text format instead, in
            // process. A `[[decompile]]` rule (`wasm2wat`) is still there for wabt's spelling.
            Format::Wasm => {
                let bytes = self.whole_file()?;
                let text = crate::wasm::listing(&bytes).map_err(DisasmError::Parse)?;
                self.show_derived("WAT", text);
                return Ok(Started::Derived("WAT"));
            }
            // An executable over the parse limit is not read whole to ask whether it is .NET:
            // it is swept as native code, as any other binary that size is.
            Format::Pe => match self.whole_file() {
                Ok(bytes) if il::is_managed(&bytes) => {
                    let text =
                        il::listing(&bytes).map_err(|e| DisasmError::Parse(e.to_string()))?;
                    self.show_derived("IL", text);
                    return Ok(Started::Derived("IL"));
                }
                Ok(_) | Err(DisasmError::TooLarge { .. }) => {}
                Err(other) => return Err(other),
            },
            _ => {}
        }
        self.start_native_disasm().map(|()| Started::Instructions)
    }

    /// The whole file, for the parsers that need it. Bounded by the parse limit.
    fn whole_file(&mut self) -> Result<Vec<u8>, DisasmError> {
        let len = self.source.len();
        if len > disasm::MAX_PARSE as u64 {
            return Err(DisasmError::TooLarge {
                limit: disasm::MAX_PARSE as u64 / (1024 * 1024),
            });
        }
        self.source
            .read_vec(0, len as usize)
            .map_err(|e| DisasmError::Parse(e.to_string()))
    }

    fn start_native_disasm(&mut self) -> Result<(), DisasmError> {
        let start = match self.analyze() {
            Ok(binary) => {
                if !binary.arch.disassemblable() {
                    return Err(DisasmError::NoDisassembler(binary.arch.as_str()));
                }
                binary
                    .offset_for_va(binary.entry)
                    .or_else(|| binary.text_section().and_then(|s| s.file_offset))
            }
            Err(DisasmError::TooLarge { limit }) => {
                // Too big to parse structurally: sweep the bytes. There is no architecture to
                // read, so the host's is used, or x86-64 where the host has no decoder.
                self.raw_disasm = Some(limit);
                None
            }
            Err(other) => return Err(other),
        };
        self.mode = Mode::Disasm;
        self.col = 0;
        if let Some(offset) = start {
            self.jump(offset);
        }
        Ok(())
    }

    /// Point the viewer at generated text — WebAssembly's text format, or a decompiler's
    /// output — keeping the original path in the title.
    pub fn show_derived(&mut self, producer: &str, text: String) {
        self.show_derived_bytes(producer, text.into_bytes())
    }

    /// The same, where what came out is bytes rather than text: base64 decodes to whatever
    /// somebody encoded, and that is usually not something to read as letters.
    pub fn show_derived_bytes(&mut self, producer: &str, bytes: Vec<u8>) {
        self.source = Box::new(crate::source::BytesSource::new(bytes));
        self.derived = Some(producer.to_string());
        // Whatever was on screen is replaced, a document's text included.
        self.document = None;
        self.markdown = None;
        self.decoded = None;
        self.codepage = Codepage::Utf8;
        self.mode = Mode::Text;
        self.base_mode = Mode::Text;
        self.binary = None;
        self.history.clear();
        self.disasm_trail.clear();
        self.top = 0;
        self.top_sub = 0;
        self.col = 0;
        self.clear_search();
    }

    /// What this file is, for the decompile command to decide what to do.
    pub fn format(&mut self) -> disasm::Format {
        let head = self.source.read_vec(0, 64).unwrap_or_default();
        disasm::probe(&head)
    }

    pub fn next_codepage(&mut self) {
        self.codepage = self.codepage.next();
        self.recoded();
    }

    /// `F8`: the next code page among the ones the user has marked (SPEC 05 §1.12).
    pub fn next_codepage_in(&mut self, among: &[Codepage]) {
        self.codepage = self.codepage.next_in(among);
        self.recoded();
    }

    pub fn set_codepage(&mut self, codepage: Codepage) {
        self.codepage = codepage;
        self.codepage_label = None;
        self.recoded();
    }

    /// The same, with the name the user gave this page: the status line says what the list
    /// said, or the two would disagree about the same thing.
    pub fn set_codepage_named(&mut self, codepage: Codepage, label: String) {
        self.codepage = codepage;
        self.codepage_label = Some(label).filter(|l| l != codepage.name());
        self.recoded();
    }

    /// The code page changed: what was decoded with the old one is decoded again. The plain
    /// text is decoded as it is drawn, so it follows by itself; the Markdown layout and a
    /// CSV's table are kept between frames and would go on showing the old letters. A dBase
    /// table reads its fields in its own page, a record at a time, and is left alone.
    fn recoded(&mut self) {
        self.markdown = None;
        if !crate::table::dbase_name(&self.path.display_name()) {
            self.table = None;
        }
    }

    /// Widen or narrow the dump by one step, within what the window can draw.
    ///
    /// **The steps are blocks of eight** — 8, 16, 24, 32, 40, 48, 56, 64 — because eight
    /// bytes is the group a hex dump already draws a gap between, so every step adds one
    /// whole group and the columns stay where the eye expects them. They used to be the
    /// powers of two, which doubled: 16 to 32 to 64 is three widths on a wide screen where
    /// there is room for eight.
    ///
    /// They are steps rather than a free number because [`Self::hex_fit`] draws the widest
    /// step that fits: a setting the window cannot hold would mean one press doing nothing,
    /// the next doing the work of two, and the ones past the widest that fits counting up
    /// invisibly — so coming back would take as many presses as had been wasted. One press,
    /// one step one can see, and the widest step is the widest the window can hold rather
    /// than a number stored for a window nobody has.
    pub fn set_bytes_per_row(&mut self, delta: i32, width: u16) {
        let fits = |bpr: usize| width == 0 || hex_row_width(bpr) <= width;
        let next = match delta.signum() {
            // The next step above what we have, and the next below it: written this way
            // rather than as an index so that a width from anywhere — an old session, a
            // narrow window — still steps to a neighbour rather than jumping.
            1 => HEX_STEPS
                .iter()
                .copied()
                .find(|&step| step > self.bytes_per_row && fits(step))
                .unwrap_or(self.bytes_per_row),
            -1 => HEX_STEPS
                .iter()
                .rev()
                .copied()
                .find(|&step| step < self.bytes_per_row)
                .unwrap_or(HEX_STEPS[0]),
            _ => self.bytes_per_row,
        };
        // A window too narrow even for where we are still draws what it can (`hex_fit`),
        // and the setting follows it down rather than hanging above it.
        let next = if fits(next) {
            next
        } else {
            HEX_STEPS
                .iter()
                .rev()
                .copied()
                .find(|&step| fits(step))
                .unwrap_or(HEX_STEPS[0])
        };
        self.bytes_per_row = next;
        let top = self.top;
        self.goto(top);
    }

    /// The bytes per row that actually fit in `width`: never more than the setting, and a
    /// whole number of the eight-byte groups the dump draws gaps between, so an offset
    /// aligned to the setting stays aligned to what we draw. A narrow window drops a group
    /// instead of cutting the printable gutter in half, which is the one part of a hex dump a
    /// reader scans.
    ///
    /// Four is the floor and the one width that is not a block of eight: a window too narrow
    /// for eight bytes — under forty-five columns — still has to draw something, and half a
    /// group is better than half a row.
    pub fn hex_fit(&self, width: u16) -> usize {
        let mut bpr = 4;
        for candidate in std::iter::once(4).chain(HEX_STEPS) {
            if candidate > self.bytes_per_row {
                break;
            }
            if hex_row_width(candidate) <= width {
                bpr = candidate;
            }
        }
        bpr
    }

    /// Columns a hex row needs: the offset, two spaces, the pairs with a gap every eight,
    /// and the printable gutter between its bars.
    pub fn hex_row_cols(&self, width: u16) -> u16 {
        hex_row_width(self.hex_fit(width))
    }

    // ── position ───────────────────────────────────────────────────────────────────────────

    pub fn goto(&mut self, offset: u64) {
        self.disasm_trail.clear();
        let len = self.source.len();
        let offset = offset.min(len);
        self.top = match self.mode {
            Mode::Text => snap_to_line(&mut *self.source, offset),
            Mode::Hex => offset - (offset % self.bytes_per_row as u64),
            Mode::Dump | Mode::Disasm | Mode::Markdown => offset,
            // A picture has no inside to go to: it is one screenful whatever the offset.
            Mode::Image => 0,
            // The position of a table is which row is at the top, and an offset names the
            // record that holds it: anything else would put half a row on the first line.
            Mode::Table => {
                self.table_row = self.table_at(offset);
                offset
            }
        };
        self.top_sub = 0;
    }

    /// Move the view by whole bytes, *without* snapping to the row width.
    ///
    /// A hex dump starts each row on a multiple of the row width, which is what keeps the
    /// offsets round and the columns in line. A structure inside a file does not care about
    /// that: a record that begins at an odd offset is read diagonally, one byte further along
    /// on every row. Nudging the whole dump by a byte puts it back in line, and that is all
    /// this does — the alignment of the rows to each other is kept, only their alignment to
    /// the start of the file changes.
    pub fn shift(&mut self, delta: i64) {
        let len = self.source.len() as i64;
        let next = (self.top as i64).saturating_add(delta).clamp(0, len);
        self.top = next as u64;
        self.top_sub = 0;
        self.disasm_trail.clear();
    }

    /// `Ctrl` and an arrow in a table: the next column boundary, in the direction asked for.
    ///
    /// A table has a unit for sideways that text has not — the column — so the big step is
    /// one of those rather than a number of characters nobody chose. At the ends it stops.
    pub fn scroll_h_column(&mut self, forward: bool) {
        if self.mode != Mode::Table {
            // Everywhere else the big step is what it always was: a screenful of characters.
            self.scroll_h(if forward { 20 } else { -20 });
            return;
        }
        self.parse_table();
        let Some(table) = &self.table else {
            return;
        };
        let starts = table.column_starts();
        let at = self.col;
        let next = if forward {
            starts.iter().copied().find(|start| *start > at)
        } else {
            starts.iter().rev().copied().find(|start| *start < at)
        };
        self.col = next.unwrap_or(if forward { at } else { 0 });
    }

    /// How many rows the table shows — after a filter, the ones it left.
    pub fn table_rows(&mut self) -> usize {
        if self.mode != Mode::Table {
            return 0;
        }
        self.parse_table();
        self.table.as_ref().map(|t| t.len()).unwrap_or(0)
    }

    /// Was the file longer than the table mode reads whole? Then the rows are its start, and
    /// anything said about all of them has to say so.
    pub fn table_cut(&mut self) -> bool {
        if self.mode != Mode::Table {
            return false;
        }
        self.parse_table();
        self.table.as_ref().is_some_and(|t| t.cut)
    }

    /// What the table's rows are filtered on, where they are.
    pub fn table_filter(&mut self) -> Option<&str> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        self.table.as_ref()?.filtered_on()
    }

    /// What a column is called, for a message that names the one just sorted by.
    pub fn table_column_name(&mut self, col: usize) -> Option<String> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        self.table.as_ref()?.columns.get(col).cloned()
    }

    /// Which column of the table the view is on: the one the horizontal scroll has reached,
    /// which is the column `Ctrl` and an arrow walks to and the one `Ctrl+F3` sorts by.
    pub fn table_column(&mut self) -> Option<usize> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let table = self.table.as_ref()?;
        let starts = table.column_starts();
        let at = self.col;
        Some(
            starts
                .iter()
                .rposition(|start| *start <= at)
                .unwrap_or_default(),
        )
    }

    /// `Ctrl+F3`: sort the table by the column the view is on, and say what that did
    /// (SPEC 05 §1.11). The cursor goes back to the first row, because the row it was on is
    /// somewhere else now and following it would be following a number, not a record.
    pub fn sort_table(&mut self) -> Option<(usize, crate::table::Sorted)> {
        let col = self.table_column()?;
        let (table, source, memo) = (&mut self.table, &mut self.source, &mut self.memo);
        let table = table.as_mut()?;
        let did = table.cycle_sort(&mut **source, memo.as_deref_mut(), col);
        if did != crate::table::Sorted::TooMany {
            self.table_row = 0;
            self.table_cursor = 0;
            self.top = self.table.as_ref().map(|t| t.offset(0)).unwrap_or(0);
        }
        Some((col, did))
    }

    /// `Ctrl+F7`: keep only the rows that hold `needle`, or all of them again when it is
    /// empty. `None` for a file that is not open as a table, `Some(false)` for a table with
    /// more records than a filter will walk.
    pub fn filter_table(&mut self, needle: &str) -> Option<bool> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let (table, source, memo) = (&mut self.table, &mut self.source, &mut self.memo);
        let table = table.as_mut()?;
        let did = table.set_filter(&mut **source, memo.as_deref_mut(), needle);
        if did {
            self.table_row = 0;
            self.table_cursor = 0;
            self.top = self.table.as_ref().map(|t| t.offset(0)).unwrap_or(0);
        }
        Some(did)
    }

    /// Remember where we are, then jump: `Ctrl+Z` in the viewer comes back here.
    pub fn jump(&mut self, offset: u64) {
        self.history.push((self.top, self.top_sub));
        self.goto(offset);
    }

    pub fn undo_jump(&mut self) -> bool {
        match self.history.pop() {
            Some((top, sub)) => {
                self.top = top;
                self.top_sub = sub;
                true
            }
            None => false,
        }
    }

    pub fn to_start(&mut self) {
        self.history.push((self.top, self.top_sub));
        // The start of a sheet is its first page.
        #[cfg(feature = "sheets")]
        if self.mode == Mode::Table && self.sheet_page > 0 {
            self.sheet_turn(0, Some(0));
        }
        self.top = 0;
        self.top_sub = 0;
        self.col = 0;
        // A table's position is which row is at the top, and nothing else moves it: leaving
        // that where it was is what made `Home` look as if it had done nothing.
        self.table_row = 0;
        self.table_cursor = 0;
    }

    /// The last screenful, so `End` shows the end of the file rather than an empty screen.
    pub fn to_end(&mut self, width: u16, height: u16) {
        self.history.push((self.top, self.top_sub));
        // A table counts in rows, so the last screenful is the last rows — worked out from
        // the record count rather than from an offset, which in a table means nothing.
        if self.mode == Mode::Table {
            self.parse_table();
            // The end of a sheet is its last page: where the sheet says it ends, or found by
            // reading on a page at a time when it does not say.
            #[cfg(feature = "sheets")]
            if self.sheet_more {
                match self.sheet_total {
                    Some(total) if total > 0 => {
                        self.sheet_turn((total - 1) / crate::document::SHEET_ROWS, None);
                    }
                    _ => {}
                }
                while self.sheet_more {
                    self.sheet_turn(self.sheet_page + 1, None);
                }
            }
            let rows = self.table.as_ref().map(|t| t.len()).unwrap_or(0);
            // Two of the window's rows are the heading and its rule.
            let body = (height as usize).saturating_sub(2).max(1);
            self.table_row = rows.saturating_sub(body);
            self.table_cursor = rows.saturating_sub(1);
            self.top = self
                .table
                .as_ref()
                .map(|t| t.offset(self.table_row))
                .unwrap_or(0);
            return;
        }
        let len = self.source.len();
        self.goto(len);
        self.scroll(-(height as i64), width, height);
    }

    /// Which line of the file is at the top, counting from 0: the newlines before it. Read in
    /// pieces, so a long file costs time and not memory.
    pub fn line_at_top(&mut self) -> usize {
        let mut lines = 0;
        let mut at = 0u64;
        while at < self.top {
            let want = (self.top - at).min(1 << 20) as usize;
            let Ok(piece) = self.source.read_vec(at, want) else {
                break;
            };
            if piece.is_empty() {
                break;
            }
            lines += memchr::memchr_iter(b'\n', &piece).count();
            at += piece.len() as u64;
        }
        lines
    }

    /// Put line `n` (from 0) at the top; past the end, the end.
    pub fn goto_line(&mut self, n: usize) {
        if n == 0 {
            self.goto(0);
            return;
        }
        let len = self.source.len();
        let mut seen = 0;
        let mut at = 0u64;
        while seen < n && at < len {
            let Ok(piece) = self.source.read_vec(at, (len - at).min(1 << 20) as usize) else {
                return;
            };
            if piece.is_empty() {
                break;
            }
            for nl in memchr::memchr_iter(b'\n', &piece) {
                seen += 1;
                if seen == n {
                    self.goto(at + nl as u64 + 1);
                    return;
                }
            }
            at += piece.len() as u64;
        }
    }

    pub fn goto_percent(&mut self, percent: u16) {
        let len = self.source.len();
        let offset = len * percent.min(100) as u64 / 100;
        self.jump(offset);
    }

    /// Move the window sideways, in display columns.
    ///
    /// Text without wrapping and a table both have something wider than the window to scroll
    /// — a long line in the one, a row of columns in the other — and a table stops where its
    /// last column ends rather than scrolling into empty space, because there is nothing out
    /// there and a reader who has lost the table has to scroll all the way back.
    pub fn scroll_h(&mut self, delta: i64) {
        match self.mode {
            Mode::Text if self.wrap == Wrap::Off => {
                self.col = (self.col as i64 + delta).max(0) as usize;
            }
            Mode::Table => {
                self.parse_table();
                let widest = self.table.as_ref().map(|t| t.total_width()).unwrap_or(0);
                let at = (self.col as i64 + delta).max(0) as usize;
                self.col = at.min(widest.saturating_sub(1));
            }
            _ => {}
        }
    }

    pub fn set_bookmark(&mut self, slot: usize) -> bool {
        if slot < self.bookmarks.len() {
            self.bookmarks[slot] = Some(self.top);
            true
        } else {
            false
        }
    }

    pub fn goto_bookmark(&mut self, slot: usize) -> bool {
        match self.bookmarks.get(slot).copied().flatten() {
            Some(offset) => {
                self.jump(offset);
                true
            }
            None => false,
        }
    }

    /// Scroll by `delta` display rows (negative is up).
    pub fn scroll(&mut self, delta: i64, width: u16, height: u16) {
        if delta == 0 {
            return;
        }
        match self.mode {
            Mode::Text => self.scroll_text(delta, width, height),
            Mode::Disasm => self.scroll_disasm(delta),
            Mode::Hex => {
                let bpr = self.hex_fit(width) as u64;
                let step = bpr as i64 * delta;
                self.top = clamp_offset(self.top, step, self.source.len());
                self.top -= self.top % bpr;
            }
            Mode::Dump => {
                let step = width.max(1) as i64 * delta;
                self.top = clamp_offset(self.top, step, self.source.len());
            }
            Mode::Markdown => self.scroll_markdown(delta, width),
            Mode::Table => self.scroll_table(delta),
            // A picture is scaled to the window, so there is nothing below the window to
            // scroll to. The keys are not broken, there is simply nowhere to go.
            Mode::Image => {}
        }
    }

    /// Scrolling a rendered document is scrolling its rendered lines, and the `(offset, sub)`
    /// pair of the line we land on is the position — the same pair wrapped text already uses,
    /// so `Ctrl+Z`, the bookmarks and the search all keep working without knowing about this.
    fn scroll_markdown(&mut self, delta: i64, width: u16) {
        self.render_markdown(width as usize);
        let Some((_, lines)) = &self.markdown else {
            return;
        };
        if lines.is_empty() {
            return;
        }
        let at = Self::markdown_index(lines, self.top, self.top_sub) as i64;
        let last = lines.len() as i64 - 1;
        let next = (at + delta).clamp(0, last) as usize;
        self.top = lines[next].source;
        self.top_sub = lines[next].sub;
    }

    /// Which rendered line `(top, sub)` names.
    ///
    /// Scrolling sets the pair from a line, so it is found exactly. A search or a bookmark
    /// sets it from an offset in the file, which may be the middle of a paragraph or of a
    /// table — then the block that offset belongs to is shown from its first line, because
    /// half a table is not a reading position.
    fn markdown_index(lines: &[crate::markdown::Line], top: u64, sub: usize) -> usize {
        let Some(at) = lines.iter().position(|l| (l.source, l.sub) >= (top, sub)) else {
            return lines.len();
        };
        if at == 0 || lines[at].source == top {
            return at;
        }
        let block = lines[at - 1].source;
        lines
            .iter()
            .position(|l| l.source == block)
            .unwrap_or(at - 1)
    }

    /// Render the document if it is not rendered at this width already.
    fn render_markdown(&mut self, width: usize) {
        if self.markdown.as_ref().is_some_and(|(at, _)| *at == width) {
            return;
        }
        let len = self.source.len().min(MARKDOWN_LIMIT) as usize;
        let bytes = self.source.read_vec(0, len).unwrap_or_default();
        let text = self.codepage.decode(&bytes);
        self.markdown = Some((width, crate::markdown::render(&text, width)));
    }

    /// Parse the table, if it has not been parsed already. Unlike the Markdown render this
    /// does not depend on the width: the columns are as wide as what is in them, and the
    /// window moves over the table rather than the table being laid out again for it.
    fn parse_table(&mut self) {
        if self.table.is_some() {
            return;
        }
        let whole = self.source.len();
        let name = self.path.display_name();
        // A dBase table says in its first bytes where its records are and how long they are,
        // so there is nothing to read here but the header: the rows are fetched a window at
        // a time, however large the file is.
        if crate::table::dbase_name(&name) {
            let head = self.source.read_vec(0, 64 * 1024).unwrap_or_default();
            if let Some(table) = crate::table::Table::dbase(&head, whole) {
                self.table = Some(table);
                #[cfg(feature = "dbf")]
                self.apply_dbf_page();
                return;
            }
        }
        // A workbook is a zip read where its parts are, like a document; one that cannot be
        // read is a table of nothing, which `as_table` refuses.
        #[cfg(feature = "sheets")]
        if crate::document::is_sheet(&name) {
            let read = crate::document::sheet(
                &mut SourceBytes(self.source.as_mut()),
                self.sheet,
                self.sheet_page,
            );
            self.sheet_error = None;
            let table = match read {
                Ok(sheet) => {
                    self.sheet = sheet.index;
                    self.sheet_names = sheet.names;
                    self.sheet_more = sheet.more;
                    self.sheet_total = sheet.total;
                    self.sheet_cut = sheet.cut;
                    self.sheet_page_rows = sheet.rows.len();
                    let mut rows = sheet.rows;
                    // The first page decides the heading, as a CSV's first line does; the
                    // pages after it are all data, under that heading if there was one.
                    let header = if sheet.page == 0 {
                        self.table_header
                    } else if let Some(heading) = self.sheet_heading.clone() {
                        rows.insert(0, heading);
                        Some(true)
                    } else {
                        Some(false)
                    };
                    let first = (sheet.page == 0).then(|| rows.first().cloned()).flatten();
                    let mut table = crate::table::Table::grid(sheet.format, rows, header);
                    if sheet.page == 0 {
                        self.sheet_heading = first.filter(|_| table.headed);
                    }
                    // Whatever is said about "all the rows" has to know these are a page.
                    table.cut = sheet.cut || sheet.more || sheet.page > 0;
                    table
                }
                Err(e) => {
                    self.sheet_names.clear();
                    self.sheet_error = Some(e);
                    crate::table::Table::grid("XLSX", Vec::new(), Some(true))
                }
            };
            self.table = Some(table);
            return;
        }
        let len = whole.min(TABLE_LIMIT) as usize;
        let bytes = self.source.read_vec(0, len).unwrap_or_default();
        let text = self.codepage.decode(&bytes);
        let header = self.table_header;
        let mut table = crate::table::Table::of_with(&name, &text, header)
            .unwrap_or_else(|| crate::table::Table::separated_with(&text, None, header));
        table.cut = whole > TABLE_LIMIT;
        self.table = Some(table);
    }

    /// The table on screen, parsing it if this is the first look. `None` outside table mode.
    pub fn table(&mut self) -> Option<&crate::table::Table> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        self.table.as_ref()
    }

    /// Which row of the table a byte offset falls in: the last record that starts at or
    /// before it, because an offset in the middle of a record is still that record.
    fn table_at(&mut self, offset: u64) -> usize {
        self.parse_table();
        let Some(table) = &self.table else {
            return 0;
        };
        table.row_at(offset)
    }

    /// Moving in a table moves the cursor, a row at a time or a page, and the window follows
    /// it when it would leave the screen; `top` follows the window so that a search, a
    /// bookmark and `Ctrl+Z` keep meaning what they mean everywhere else.
    fn scroll_table(&mut self, delta: i64) {
        self.parse_table();
        let Some(table) = &self.table else {
            return;
        };
        if table.is_empty() {
            return;
        }
        let last = table.len() as i64 - 1;
        let page = self.table_page.max(1);
        let wanted = self.table_cursor as i64 + delta;
        // Past the end of a page of a sheet: the next page, or the one before, with the
        // cursor as far into it as it went past.
        #[cfg(feature = "sheets")]
        if wanted > last && self.sheet_more {
            self.sheet_turn(self.sheet_page + 1, Some((wanted - last - 1) as usize));
            return;
        }
        #[cfg(feature = "sheets")]
        if wanted < 0 && self.sheet_page > 0 {
            let back = (-wanted - 1) as usize;
            self.sheet_turn(self.sheet_page - 1, None);
            let len = self.table.as_ref().map(|t| t.len()).unwrap_or(0);
            let cursor = len.saturating_sub(1 + back);
            self.table_cursor = cursor;
            self.table_row = (cursor + 1).saturating_sub(page);
            self.top = self
                .table
                .as_ref()
                .map(|t| t.offset(self.table_row))
                .unwrap_or(0);
            return;
        }
        let cursor = wanted.clamp(0, last) as usize;
        self.table_cursor = cursor;
        if cursor < self.table_row {
            self.table_row = cursor;
        } else if cursor >= self.table_row + page {
            self.table_row = cursor + 1 - page;
        }
        self.top = table.offset(self.table_row);
    }

    /// Read page `page` of the sheet on screen in place of this one, the cursor on row `at`
    /// of it and that row at the top. Marks, a sort and a filter are of the page they were
    /// made on, and go with it.
    #[cfg(feature = "sheets")]
    fn sheet_turn(&mut self, page: usize, at: Option<usize>) {
        self.sheet_page = page;
        self.table = None;
        self.table_marked.clear();
        self.parse_table();
        let len = self.table.as_ref().map(|t| t.len()).unwrap_or(0);
        let cursor = at.unwrap_or(0).min(len.saturating_sub(1));
        self.table_cursor = cursor;
        self.table_row = cursor;
        self.top = self.table.as_ref().map(|t| t.offset(cursor)).unwrap_or(0);
    }

    /// `Ins`, `Shift+↑` and `Shift+↓` in a table: mark the row under the cursor, or take the
    /// mark off it, and move on by `step` — the way the same keys select files in a panel.
    /// `None` outside a table; otherwise how many rows are marked now.
    pub fn table_mark(&mut self, step: i64) -> Option<usize> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let rec = self.table.as_ref()?.record_of(self.table_cursor)?;
        if !self.table_marked.remove(&rec) {
            self.table_marked.insert(rec);
        }
        if step != 0 {
            self.scroll_table(step);
        }
        Some(self.table_marked.len())
    }

    /// For the screen: is row `i` of the window (the heading and its rule are rows 0 and 1)
    /// the cursor's, and is it marked?
    pub fn table_row_state(&self, i: usize) -> (bool, bool) {
        let Some(table) = self.table.as_ref().filter(|_| self.mode == Mode::Table) else {
            return (false, false);
        };
        let Some(row) = i.checked_sub(2).map(|r| r + self.table_row) else {
            return (false, false);
        };
        if row >= table.len() {
            return (false, false);
        }
        let marked = table
            .record_of(row)
            .is_some_and(|rec| self.table_marked.contains(&rec));
        (row == self.table_cursor, marked)
    }

    /// `Ctrl+C` in a table: the marked rows, or the cursor's when none is marked, as text a
    /// spreadsheet takes — one line per row, the cells separated by tabs, the heading first
    /// when the table has one. A cell holding a tab, a newline or a quote is quoted, so the
    /// paste comes apart into the same cells. `None` outside a table; otherwise the text and
    /// how many rows are in it.
    pub fn table_copy(&mut self) -> Option<(String, usize)> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let (table, source, memo) = (&self.table, &mut self.source, &mut self.memo);
        let table = table.as_ref()?;
        let rows: Vec<usize> = if self.table_marked.is_empty() {
            (self.table_cursor < table.len())
                .then_some(self.table_cursor)
                .into_iter()
                .collect()
        } else {
            // In the order the view shows them, which after a sort is the order one sees.
            (0..table.len())
                .filter(|r| {
                    table
                        .record_of(*r)
                        .is_some_and(|rec| self.table_marked.contains(&rec))
                })
                .collect()
        };
        let quote = |cell: &str| -> String {
            if cell.contains(['\t', '\n', '\r', '"']) {
                format!("\"{}\"", cell.replace('"', "\"\""))
            } else {
                cell.to_string()
            }
        };
        let mut out = String::new();
        if table.headed {
            let head: Vec<String> = table.columns.iter().map(|c| quote(c)).collect();
            out.push_str(&head.join("\t"));
            out.push('\n');
        }
        for &row in &rows {
            let cells = table.cells(&mut **source, memo.as_deref_mut(), row);
            let cells: Vec<String> = cells.iter().map(|c| quote(c)).collect();
            out.push_str(&cells.join("\t"));
            out.push('\n');
        }
        Some((out, rows.len()))
    }

    /// The records a command over "the marked rows, or all of them" acts on, by their number
    /// in the file and in the order the view shows them: the marked rows the view is
    /// showing, or every row of the view when none is marked. `None` outside a table.
    pub fn table_chosen(&mut self) -> Option<Vec<usize>> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let table = self.table.as_ref()?;
        let marked = &self.table_marked;
        Some(
            (0..table.len())
                .filter_map(|row| table.record_of(row))
                .filter(|rec| marked.is_empty() || marked.contains(rec))
                .collect(),
        )
    }

    /// How many rows are marked.
    pub fn table_marked_count(&self) -> usize {
        self.table_marked.len()
    }

    /// Show the marked rows only, or every row again: a view over the records like the
    /// filter, which it works together with. The marks are taken as they stand; marking
    /// goes on working inside the view, and a row unmarked there leaves it at the next
    /// asking. `None` outside a table.
    pub fn table_only_marked(&mut self) -> Option<MarkedOnly> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let on = self.table.as_ref()?.only_marked();
        if !on && self.table_marked.is_empty() {
            return Some(MarkedOnly::NoneMarked);
        }
        let only = (!on).then(|| self.table_marked.clone());
        let (table, source, memo) = (&mut self.table, &mut self.source, &mut self.memo);
        let table = table.as_mut()?;
        if !table.set_only(&mut **source, memo.as_deref_mut(), only) {
            return Some(MarkedOnly::TooMany);
        }
        let rows = table.len();
        self.table_row = 0;
        self.table_cursor = 0;
        self.top = self.table.as_ref().map(|t| t.offset(0)).unwrap_or(0);
        Some(if on {
            MarkedOnly::Off
        } else {
            MarkedOnly::On(rows)
        })
    }

    /// The sum of every numeric column of the dBase table on screen, over the marked rows
    /// or every row of the view, and how many rows that was. `None` for anything that is
    /// not a dBase table; `Err` with the count when there are more rows than a walk of the
    /// records is allowed to read on the drawing thread.
    #[cfg(feature = "dbf")]
    pub fn dbf_sums(&mut self) -> Option<Result<(Vec<crate::dbf::ColumnSum>, usize), usize>> {
        self.dbf()?;
        let records = self.table_chosen()?;
        if records.len() > crate::table::MAX_VIEW {
            return Some(Err(records.len()));
        }
        let (table, source) = (&self.table, &mut self.source);
        let sums = table.as_ref()?.sums(&mut **source, &records)?;
        Some(Ok((sums, records.len())))
    }

    /// Show the whole text of the memo cell under the cursor in place of the table: a view
    /// derived from the file, as a decompiler's listing is, with the table kept underneath
    /// for [`Self::memo_back`]. A cell has one line of a memo and forty columns of that.
    #[cfg(feature = "dbf")]
    pub fn dbf_memo(&mut self) -> Option<MemoShown> {
        let here = self.dbf_here()?;
        let dbf = self.dbf()?.clone();
        let Some(field) = here.field.filter(|f| dbf.is_memo(*f)) else {
            return Some(MemoShown::NotMemo);
        };
        let record = self
            .source
            .read_vec(dbf.offset(here.record), dbf.record_len)
            .unwrap_or_default();
        let text = self
            .memo
            .as_deref_mut()
            .and_then(|memo| dbf.memo_whole(&record, field, memo));
        let Some(text) = text else {
            return Some(MemoShown::Nothing);
        };
        let name = dbf.field(field).map(|f| f.name).unwrap_or_default();
        let empty: Box<dyn Source> = Box::new(crate::source::BytesSource::new(Vec::new()));
        self.parked = Some(Parked {
            source: std::mem::replace(&mut self.source, empty),
            mode: self.mode,
            base_mode: self.base_mode,
            codepage: self.codepage,
            codepage_label: self.codepage_label.take(),
            top: self.top,
            col: self.col,
            table_row: self.table_row,
            table_cursor: self.table_cursor,
            structure: self.structure.take(),
        });
        self.show_structure = false;
        self.struct_focus = false;
        // A memo is written with the line ends of the system that wrote it.
        self.show_derived(
            &format!("memo {name}, record {}", here.record + 1),
            text.replace("\r\n", "\n").replace('\r', "\n"),
        );
        Some(MemoShown::Shown)
    }

    /// Is the viewer showing a memo read whole, with its table underneath?
    pub fn in_memo(&self) -> bool {
        self.parked.is_some()
    }

    /// Back from a memo to the table it was opened from, on the row it was opened from.
    /// `false` when no memo is open.
    pub fn memo_back(&mut self) -> bool {
        let Some(parked) = self.parked.take() else {
            return false;
        };
        self.source = parked.source;
        self.derived = None;
        self.mode = parked.mode;
        self.base_mode = parked.base_mode;
        self.codepage = parked.codepage;
        self.codepage_label = parked.codepage_label;
        self.top = parked.top;
        self.top_sub = 0;
        self.col = parked.col;
        self.table_row = parked.table_row;
        self.table_cursor = parked.table_cursor;
        self.structure = parked.structure;
        self.show_structure = false;
        self.struct_focus = false;
        self.clear_search();
        true
    }

    /// The code page the dBase table on screen was told it is in, if it was.
    #[cfg(feature = "dbf")]
    pub fn dbf_page(&self) -> Option<crate::dbf::Page> {
        self.dbf_page
    }

    /// Tell the dBase table on screen which code page its text is in, or take the telling
    /// back (`None`). `false` when there is no such table, or its header names a page
    /// itself — in which case nothing is kept either.
    #[cfg(feature = "dbf")]
    pub fn dbf_set_page(&mut self, page: Option<crate::dbf::Page>) -> bool {
        if !self.dbf().is_some_and(|dbf| !dbf.names_its_page()) {
            return false;
        }
        self.dbf_page = page;
        self.apply_dbf_page();
        // A sort or a filter was worked out from the text as it read before.
        let (table, source, memo) = (&mut self.table, &mut self.source, &mut self.memo);
        if let Some(table) = table.as_mut() {
            if table.sorted_by().is_some() || table.filtered_on().is_some() {
                let needle = table.filtered_on().unwrap_or_default().to_string();
                table.set_filter(&mut **source, memo.as_deref_mut(), &needle);
            }
        }
        true
    }

    /// The page this table was said to be in before the viewer was opened on it: taken up
    /// when the table is first read, and dropped then if its header names one after all.
    #[cfg(feature = "dbf")]
    pub fn dbf_prefer_page(&mut self, page: Option<crate::dbf::Page>) {
        self.dbf_page = page;
        // Whoever opened the viewer may have had the table read already.
        if self.table.is_some() {
            self.apply_dbf_page();
        }
    }

    /// Put the chosen page on the table that has just been read.
    #[cfg(feature = "dbf")]
    fn apply_dbf_page(&mut self) {
        if let Some(crate::table::Records::Dbf(dbf)) = self.table.as_mut().map(|t| &mut t.records) {
            if !dbf.set_page(self.dbf_page) {
                self.dbf_page = None;
            }
        }
    }

    /// The header of the dBase table on screen. `None` outside table mode and for a table
    /// that is not one: the commands that write a table ask this first.
    #[cfg(feature = "dbf")]
    pub fn dbf(&mut self) -> Option<&crate::dbf::Dbf> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        match &self.table.as_ref()?.records {
            crate::table::Records::Dbf(dbf) => Some(dbf),
            crate::table::Records::Read(_) => None,
        }
    }

    /// The cell a command that edits would act on: the record under the row cursor and the
    /// column the view is on — the same column `Ctrl+F3` sorts by. `None` for a table with
    /// no rows, or one that is not a dBase table.
    #[cfg(feature = "dbf")]
    pub fn dbf_here(&mut self) -> Option<DbfHere> {
        self.dbf()?;
        let column = self.table_column()?;
        let (table, source, memo) = (&self.table, &mut self.source, &mut self.memo);
        let table = table.as_ref()?;
        let record = table.record_of(self.table_cursor)?;
        let cells = table.cells(&mut **source, memo.as_deref_mut(), self.table_cursor);
        Some(DbfHere {
            record,
            // The first column is the deletion flag, which is no field of the table.
            field: column.checked_sub(1),
            deleted: cells.first().is_some_and(|c| c == "*"),
            // Without the deletion flag's own cell, so that cell `n` is field `n`.
            cells: cells.into_iter().skip(1).collect(),
        })
    }

    /// Let go of the file, for the moment `Pack` renames a new table over it: on Windows a
    /// file somebody holds open is not always one that can be replaced. Nothing is read
    /// until [`Self::dbf_reload`] hands a source back.
    #[cfg(feature = "dbf")]
    pub fn dbf_release(&mut self) {
        self.source = Box::new(crate::source::BytesSource::new(Vec::new()));
    }

    /// Read the table again after a write that changed how many records it has — a record
    /// appended, a `Pack` — from `source`, which is the file opened afresh: after a `Pack`
    /// the old handle is on a file that is no longer the table.
    ///
    /// The sort, the filter and the marks go: they were an index over records that have
    /// moved. The cursor goes to `record`, or stays as near where it was as the table allows.
    #[cfg(feature = "dbf")]
    pub fn dbf_reload(&mut self, source: Box<dyn Source>, record: Option<usize>) {
        // A memo that was being read is of the table as it was.
        self.memo_back();
        self.source = source;
        self.table = None;
        self.table_marked.clear();
        self.parse_table();
        let rows = self.table.as_ref().map(|t| t.len()).unwrap_or(0);
        let cursor = record
            .unwrap_or(self.table_cursor)
            .min(rows.saturating_sub(1));
        self.table_cursor = cursor;
        // The window follows the cursor here; everywhere else it is the other way round.
        let page = self.table_page.max(1);
        if cursor < self.table_row {
            self.table_row = cursor;
        } else if cursor >= self.table_row + page {
            self.table_row = cursor + 1 - page;
        }
        self.table_row = self.table_row.min(rows.saturating_sub(1));
        self.top = self
            .table
            .as_ref()
            .map(|t| t.offset(self.table_row))
            .unwrap_or(0);
    }

    /// `Ctrl+PgDn` and `Ctrl+PgUp` in a workbook: the next sheet or the one before, round
    /// at the ends. `None` when what is on screen is not a workbook of more than one sheet;
    /// otherwise the sheet's number from one, how many there are, and its name.
    pub fn table_sheet(&mut self, forward: bool) -> Option<(usize, usize, String)> {
        if self.mode != Mode::Table || !crate::document::is_sheet(&self.path.display_name()) {
            return None;
        }
        self.parse_table();
        let count = self.sheet_names.len();
        if count < 2 {
            return None;
        }
        self.sheet = if forward {
            (self.sheet + 1) % count
        } else {
            (self.sheet + count - 1) % count
        };
        // Each sheet is a table of its own, its heading guessed afresh.
        self.table = None;
        self.table_header = None;
        self.sheet_page = 0;
        self.sheet_heading = None;
        self.table_marked.clear();
        self.table_row = 0;
        self.table_cursor = 0;
        self.col = 0;
        self.parse_table();
        self.top = 0;
        let name = self
            .sheet_names
            .get(self.sheet)
            .cloned()
            .unwrap_or_default();
        Some((self.sheet + 1, count, name))
    }

    /// `Ctrl+H` in a table of delimited text: the first line is the heading, or it is data —
    /// the other way round from what was guessed. `None` where there is nothing to decide (not
    /// a table, or a format that names its fields); otherwise whether there is a heading now.
    pub fn table_toggle_header(&mut self) -> Option<bool> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let table = self.table.as_ref()?;
        if !table.guessed_heading() {
            return None;
        }
        let headed = !table.headed;
        self.table_header = Some(headed);
        self.table = None;
        // The heading is the first page's first row: deciding it is done there.
        self.sheet_page = 0;
        self.sheet_heading = None;
        self.table_marked.clear();
        self.table_row = 0;
        self.table_cursor = 0;
        self.parse_table();
        self.top = self.table.as_ref().map(|t| t.offset(0)).unwrap_or(0);
        Some(headed)
    }

    /// The rows of a table: the heading and its rule first, and they stay there — a table
    /// whose heading scrolled away with the data would be a wall of numbers again — then as
    /// many records as the window has room for.
    fn rows_table(&mut self, width: u16, height: u16) -> Vec<Row> {
        self.parse_table();
        // The cursor stays on the screen whatever moved the window — a search, `Alt+F8`, a
        // sort — so it is put back inside it here, where the window's height is known.
        let page = (height as usize).saturating_sub(2).max(1);
        self.table_page = page;
        let rows = self.table.as_ref().map(|t| t.len()).unwrap_or(0);
        let last_on_screen = (self.table_row + page).min(rows).saturating_sub(1);
        self.table_cursor = self
            .table_cursor
            .clamp(self.table_row, last_on_screen.max(self.table_row));
        let (col, from) = (self.col, self.table_row);
        let pattern = self.pattern.is_some();
        // Two fields, borrowed apart: the table says what to draw and the source is where a
        // windowed table's records come from.
        let (table, source, memo) = (&self.table, &mut self.source, &mut self.memo);
        let Some(table) = table else {
            return Vec::new();
        };
        let width = width as usize;
        let mut out = Vec::with_capacity(height as usize);
        let first = table.offset(0);
        out.push(Row {
            offset: first,
            text: table.header(col, width),
            hits: Vec::new(),
            kind: RowKind::Label,
            spans: Vec::new(),
        });
        if height >= 2 {
            out.push(Row {
                offset: first,
                text: table.rule(col, width),
                hits: Vec::new(),
                kind: RowKind::Label,
                spans: Vec::new(),
            });
        }
        for at in from..table.len() {
            if out.len() >= height as usize {
                break;
            }
            out.push(Row {
                offset: table.offset(at),
                text: table.line(&mut **source, memo.as_deref_mut(), at, col, width),
                hits: Vec::new(),
                kind: RowKind::Text,
                spans: Vec::new(),
            });
        }
        // As in a rendered document, a search here finds what is on the screen: somebody
        // looking for a value means the cell, not the commas behind it.
        if pattern {
            for row in &mut out {
                row.hits = self.hits_in_text(&row.text);
            }
        }
        out
    }

    /// Is this a file table mode *opens* by itself? Its name has to say so and it has to be
    /// small enough to parse whole.
    ///
    /// This is about the first screen, and about the mode cycle: `Shift+F3` is less fussy
    /// (see [`Self::as_table`]), because a file whose name says nothing can still be a table
    /// and the reader can see that it is.
    pub fn reads_table(&mut self) -> bool {
        let name = self.path.display_name();
        if !crate::table::Table::reads(&name) || self.derived.is_some() {
            return false;
        }
        // The size limit is about reading a file whole, which a dBase table is not: it is
        // read a window at a time however large it is. Nor is a workbook, which is read a
        // page of rows at a time (issue #113).
        crate::table::dbase_name(&name)
            || crate::document::is_sheet(&name)
            || self.source.len() <= TABLE_LIMIT
    }

    /// Show the file as a table. `false` when there is no table in it, so the caller can say
    /// why rather than leaving the key looking broken.
    ///
    /// The name is not the test. Tab-separated data in a `.txt` is as common as in a `.tsv`,
    /// and a log with a column layout has no extension that says so: what decides is whether
    /// the file *reads* as a table — two columns or more, with the delimiter guessed the
    /// usual way. The same key goes back to the source, so a wrong guess costs one keystroke.
    pub fn as_table(&mut self) -> bool {
        if self.derived.is_some() || self.source.len() > TABLE_LIMIT && !self.reads_table() {
            return false;
        }
        // Columns need text to be in. A file whose first bytes are not text at all is not a
        // table however many times a delimiter happens to turn up in it — unless its name
        // says what it is, which is how a `.dbf` gets past here.
        if !self.reads_table() {
            let head = self.source.read_vec(0, 8 * 1024).unwrap_or_default();
            if crate::decode::looks_binary(&head) {
                return false;
            }
        }
        self.parse_table();
        let columns = self.table.as_ref().map(|t| t.columns.len()).unwrap_or(0);
        // A workbook that could not be read, or whose sheet is empty, is not drawn as a
        // table of nothing.
        if columns == 0 && crate::document::is_sheet(&self.path.display_name()) {
            self.table = None;
            return false;
        }
        if columns < 2 && !self.reads_table() {
            // Nothing in it comes apart into columns: a file of prose is not a table, and
            // drawing it as one would be a worse answer than saying so.
            self.table = None;
            return false;
        }
        self.set_mode(Mode::Table);
        self.table_row = 0;
        self.table_cursor = 0;
        self.col = 0;
        true
    }

    /// Why the last workbook table mode tried could not be read: what `as_table` saying
    /// no for a `.xlsx` or an `.ods` means, which the caller says out loud.
    pub fn sheet_error(&self) -> Option<crate::document::DocumentError> {
        self.sheet_error
    }

    /// What the status line says about the table: the format, the delimiter that was guessed,
    /// how many rows there are, and what was left out. `None` outside table mode.
    pub fn table_note(&mut self) -> Option<String> {
        if self.mode != Mode::Table {
            return None;
        }
        self.parse_table();
        let table = self.table.as_ref()?;
        let mut note = table.format.to_string();
        if let Some(delimiter) = table.delimiter {
            let shown = match delimiter {
                '\t' => "tab".to_string(),
                c => c.to_string(),
            };
            note.push_str(&format!(" `{shown}`"));
        }
        note.push_str(&format!(" · {} × {}", table.len(), table.fields()));
        // A page of a sheet says which rows of it these are.
        let paged = self.sheet_page > 0 || self.sheet_more;
        if paged {
            let first = self.sheet_page * crate::document::SHEET_ROWS + 1;
            let end = first + self.sheet_page_rows.saturating_sub(1);
            note.push_str(&format!(" · rows {first}–{end}"));
            match self.sheet_total {
                Some(total) => note.push_str(&format!(" of {total}")),
                None if self.sheet_more => note.push_str(" of more"),
                None => {}
            }
        }
        if self.sheet_names.len() > 1 {
            let name = self
                .sheet_names
                .get(self.sheet)
                .cloned()
                .unwrap_or_default();
            note.push_str(&format!(
                " · sheet {}/{} {name}",
                self.sheet + 1,
                self.sheet_names.len()
            ));
        }
        if !table.headed {
            note.push_str(" · no heading");
        }
        if !self.table_marked.is_empty() {
            note.push_str(&format!(" · {} marked", self.table_marked.len()));
        }
        // What the view is doing to the records, which a reader has to be able to see: a
        // table sorted by a column one cannot see sorted is a table one mistrusts.
        if let Some((col, reverse)) = table.sorted_by() {
            let name = table
                .columns
                .get(col)
                .cloned()
                .unwrap_or_else(|| format!("#{}", col + 1));
            let arrow = if reverse { '↓' } else { '↑' };
            note.push_str(&format!(" · {arrow}{name}"));
        }
        if let Some(needle) = table.filtered_on() {
            note.push_str(&format!(" · /{needle}"));
        }
        if table.only_marked() {
            note.push_str(" · marked only");
        }
        // The page a table was told it is in, which its header does not say and a reader
        // of accented names has to be able to see.
        #[cfg(feature = "dbf")]
        if let (Some(page), crate::table::Records::Dbf(_)) = (self.dbf_page, &table.records) {
            note.push_str(&format!(" · {}", page.name()));
        }
        if table.skipped > 0 {
            note.push_str(&format!(" · {} skipped", table.skipped));
        }
        // A page of a sheet is not cut, it is a page; what a sheet leaves out says so.
        if table.cut && (!paged || self.sheet_cut) {
            note.push_str(" · cut");
        }
        Some(note)
    }

    /// Is this a file the Markdown view can show? Its name has to say Markdown and it has to
    /// be small enough to render whole.
    pub fn renders_markdown(&mut self) -> bool {
        let name = self.path.display_name().to_ascii_lowercase();
        let markdown = name.ends_with(".md")
            || name.ends_with(".markdown")
            || name.ends_with(".mdown")
            || name.ends_with(".mkd");
        markdown && self.source.len() <= MARKDOWN_LIMIT && self.derived.is_none()
    }

    // ── office documents (SPEC 05 §1.16) ───────────────────────────────────────────────────

    /// Is this a file whose text the document view can show? Its name has to say so, and it
    /// has to be the file itself rather than something already made from one.
    pub fn renders_document(&mut self) -> bool {
        Self::lays_out(&self.path.display_name())
            && self.derived.is_none()
            && self.document.is_none()
            && self.parked.is_none()
            && self.source.len() <= DOCUMENT_LIMIT
    }

    /// Is this the name of a file that is shown as a text made from it: an office
    /// document, or a playlist (SPEC 05 §1.17)?
    fn lays_out(name: &str) -> bool {
        crate::document::is_document(name)
            || crate::playlist::is_playlist(name)
            || Self::is_shortcut(name)
    }

    /// A Windows shortcut, which the compact build leaves out (SPEC 05 §1.19).
    fn is_shortcut(name: &str) -> bool {
        #[cfg(feature = "shortcuts")]
        {
            crate::shortcut::is_shortcut(name)
        }
        #[cfg(not(feature = "shortcuts"))]
        {
            let _ = name;
            false
        }
    }

    /// A shortcut as the Markdown of what it says. `None` when its bytes are not one, so it
    /// stays the bytes it is.
    #[cfg(feature = "shortcuts")]
    fn shortcut_text(&mut self) -> Option<String> {
        let bytes = self
            .source
            .read_vec(0, crate::shortcut::LIMIT)
            .unwrap_or_default();
        crate::shortcut::parse(&bytes).map(|link| crate::shortcut::to_markdown(&link))
    }

    #[cfg(not(feature = "shortcuts"))]
    fn shortcut_text(&mut self) -> Option<String> {
        None
    }

    /// Everything the viewer is reading, as text in its code page, when that is at most
    /// `limit` bytes; `None` for anything longer. For what wants the whole of a short file
    /// at once — the QR code of it (SPEC 05 §1.18) — where the viewer itself never does.
    pub fn text_within(&mut self, limit: u64) -> Option<String> {
        if self.source.len() > limit {
            return None;
        }
        let bytes = self.source.read_vec(0, limit as usize).ok()?;
        let bom = match crate::decode::sniff_bom(&bytes) {
            Some((page, len)) if page == self.codepage => len,
            _ => 0,
        };
        Some(self.codepage.decode(&bytes[bom..]))
    }

    /// The playlist on screen as a list: its entries, and how many of its local files are
    /// not there. `None` when what is on screen is not that.
    pub fn playlist_counts(&self) -> Option<(usize, usize)> {
        self.playlist
    }

    /// A playlist as the Markdown of its list, counted on the way. `None` when it has no
    /// entry: an empty playlist, or a file that is one by name alone, stays the text it is.
    fn playlist_text(
        &mut self,
        name: &str,
    ) -> Option<Result<String, crate::document::DocumentError>> {
        if self.source.len() > PLAYLIST_LIMIT {
            return Some(Err(crate::document::DocumentError::TooLarge));
        }
        let bytes = self
            .source
            .read_vec(0, PLAYLIST_LIMIT as usize)
            .unwrap_or_default();
        let text = if crate::playlist::is_utf8(name) {
            Codepage::Utf8.decode(&bytes)
        } else {
            self.codepage.decode(&bytes)
        };
        let list = crate::playlist::parse(name, &text);
        if list.entries.is_empty() {
            return None;
        }
        let (markdown, missing) = crate::playlist::to_markdown(&list, self.playlist_dir.as_deref());
        self.playlist = Some((list.entries.len(), missing));
        Some(Ok(markdown))
    }

    /// Is a document's text what is on screen?
    pub fn in_document(&self) -> bool {
        self.document.is_some()
    }

    /// Show an office document as its text: headings, paragraphs, lists and tables, laid
    /// out the way Markdown is, because Markdown is what it is turned into on the way.
    ///
    /// `None` when the file is not one by its name; `Some(Err(_))` when it is and cannot be
    /// shown, so the caller can say why and the file stays as it was.
    pub fn as_document(&mut self) -> Option<Result<(), crate::document::DocumentError>> {
        if !self.renders_document() {
            return None;
        }
        // What the structure pane says is read from the file, and the file is about to be
        // put aside: read it now, while it is there to read.
        self.structure();
        let name = self.path.display_name();
        // A playlist is laid out by the same means: its list is Markdown made from it, the
        // file is put aside, and every way back to the file is the one a document has.
        let playlist = crate::playlist::is_playlist(&name);
        let shortcut = Self::is_shortcut(&name);
        let text = if shortcut {
            self.shortcut_text()?
        } else if playlist {
            match self.playlist_text(&name)? {
                Ok(text) => text,
                Err(e) => return Some(Err(e)),
            }
        } else {
            match crate::document::to_markdown(&mut SourceBytes(self.source.as_mut())) {
                Ok(text) => text,
                Err(e) => return Some(Err(e)),
            }
        };
        let text: Box<dyn Source> = Box::new(crate::source::BytesSource::new(text.into_bytes()));
        self.document = Some(Under {
            source: std::mem::replace(&mut self.source, text),
            base_mode: self.base_mode,
            codepage: self.codepage,
            codepage_label: self.codepage_label.take(),
        });
        self.derived = Some(
            if playlist {
                "playlist"
            } else if shortcut {
                "shortcut"
            } else {
                "document text"
            }
            .to_string(),
        );
        self.codepage = Codepage::Utf8;
        self.mode = Mode::Markdown;
        self.base_mode = Mode::Markdown;
        self.moved_to_another_source();
        Some(Ok(()))
    }

    /// Back from a document's text to the file. Returns the mode the file opened in.
    fn leave_document(&mut self) -> Option<Mode> {
        let under = self.document.take()?;
        self.source = under.source;
        self.derived = None;
        self.playlist = None;
        self.codepage = under.codepage;
        self.codepage_label = under.codepage_label;
        self.base_mode = under.base_mode;
        self.moved_to_another_source();
        Some(under.base_mode)
    }

    /// Everything that named a place in the bytes the viewer was reading names nothing in
    /// the ones it reads now.
    fn moved_to_another_source(&mut self) {
        self.markdown = None;
        self.syntax_memo = None;
        self.history.clear();
        self.disasm_trail.clear();
        self.top = 0;
        self.top_sub = 0;
        self.col = 0;
        self.last_match = None;
        self.rendered_match = None;
    }

    /// The next line of a document's text that the query is on.
    ///
    /// A document is searched as it is shown, a rendered line at a time: the text the
    /// viewer holds for it is Markdown nobody wrote, with a backslash before every full
    /// stop, and a search for `3.5` in that would find nothing that is on the screen.
    fn step_rendered(&mut self, pattern: &Pattern, backwards: bool) -> bool {
        let width = self.markdown.as_ref().map(|(w, _)| *w).unwrap_or(80);
        self.render_markdown(width);
        let Some((_, lines)) = &self.markdown else {
            return false;
        };
        let here = Self::markdown_index(lines, self.top, self.top_sub);
        let last = self
            .rendered_match
            .and_then(|pair| lines.iter().position(|l| (l.source, l.sub) == pair));
        let hit = |l: &crate::markdown::Line| !pattern.matches_in(l.text.as_bytes()).is_empty();
        let found = if backwards {
            let end = last.unwrap_or(here).min(lines.len());
            lines[..end].iter().rposition(hit)
        } else {
            let start = last.map(|i| i + 1).unwrap_or(here);
            lines
                .iter()
                .enumerate()
                .skip(start)
                .find(|(_, l)| hit(l))
                .map(|(i, _)| i)
        };
        let Some(found) = found else {
            return false;
        };
        let (source, sub) = (lines[found].source, lines[found].sub);
        self.history.push((self.top, self.top_sub));
        self.top = source;
        self.top_sub = sub;
        self.rendered_match = Some((source, sub));
        self.last_match = Some(Match {
            offset: source,
            len: 0,
        });
        true
    }

    // ── pictures (SPEC 05 §1.14) ───────────────────────────────────────────────────────────

    /// Decode the picture, once, and keep the answer — the good one and the bad one alike.
    ///
    /// A file is read whole here, which is the one place the viewer does that for something
    /// it did not generate: a picture has no "first screenful", and the limit on how large
    /// one may be is [`crate::picture::MAX_PIXELS`] rather than a count of rows.
    fn decode_picture(&mut self) -> &Result<std::sync::Arc<crate::picture::Picture>, String> {
        if self.picture.is_none() {
            let decoded = self.decode_picture_now().map(std::sync::Arc::new);
            self.picture = Some(decoded);
            self.picture_serial = next_picture_serial();
        }
        self.picture.as_ref().expect("just filled in")
    }

    fn decode_picture_now(&mut self) -> Result<crate::picture::Picture, String> {
        // The first bytes before the whole file: this is asked on every turn of the `F4`
        // wheel, and reading a two-gigabyte log into memory to find out it is not a PNG
        // would be the end of the viewer's one promise.
        let head = self.source.read_vec(0, 64).unwrap_or_default();
        if !crate::picture::is_picture(&head) {
            return Err("not a picture".into());
        }
        let len = self.source.len();
        if len > self.picture_limit {
            return Err(format!(
                "{} is more picture file than this reads",
                fcmd_core::format_size(len)
            ));
        }
        match self.source.read_vec(0, len as usize) {
            Ok(bytes) => crate::picture::read(&bytes),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Cap how large a picture this viewer decodes, and forget what it decoded before.
    ///
    /// The quick view sets this: it draws whatever the cursor is standing on, and a decode
    /// runs on the thread that is drawing, so a directory of photographs would make every
    /// arrow key feel stuck. `F3` keeps the whole limit, because there the reader asked for
    /// this file and this file only.
    pub fn limit_pictures(&mut self, bytes: u64) {
        self.picture_limit = bytes;
        self.picture = None;
        if self.mode == Mode::Image && self.decode_picture().is_err() {
            self.mode = self.base_mode;
        }
    }

    /// What the picture is, for the status line: `PNG 1920×1080`, or why it cannot be drawn.
    pub fn picture_note(&mut self) -> Result<String, String> {
        match self.decode_picture() {
            Ok(picture) => Ok(format!(
                "{} {}×{}",
                picture.format, picture.width, picture.height
            )),
            Err(why) => Err(why.clone()),
        }
    }

    /// The picture as cells to paint, scaled into a window of `cols × rows` and composited
    /// over the colour the window is drawn in.
    ///
    /// Empty when the file is not a picture, which is the drawing the caller then does:
    /// nothing, with the reason on the status line.
    pub fn picture_cells(
        &mut self,
        cols: u16,
        rows: u16,
        bg: [u8; 3],
    ) -> Vec<Vec<crate::picture::Cell>> {
        match self.decode_picture() {
            Ok(picture) => picture.cells(cols, rows, bg),
            Err(_) => Vec::new(),
        }
    }

    /// Show the file as a picture. `false` when it is not one, so the key says why rather
    /// than leaving the window blank.
    pub fn as_picture(&mut self) -> bool {
        if self.decode_picture().is_err() {
            return false;
        }
        self.set_mode(Mode::Image);
        true
    }

    /// The picture itself and its number, for whoever encodes it for the screen on another
    /// thread: shared, never copied, because a photograph is two hundred megabytes of it.
    pub fn picture_shared(&mut self) -> Option<(u64, std::sync::Arc<crate::picture::Picture>)> {
        let picture = self.decode_picture().as_ref().ok()?.clone();
        Some((self.picture_serial, picture))
    }

    // ── films (SPEC 05 §1.15) ──────────────────────────────────────────────────────────────

    /// Could this file be a film? Decided on the first bytes when it was opened; a view
    /// derived from something else — a decompiler's output, a decoded base64 — never is.
    pub fn may_be_film(&self) -> bool {
        self.may_be_film && self.derived.is_none()
    }

    /// Is this, by its first bytes, a sound a player could play?
    pub fn may_be_sound(&self) -> bool {
        self.may_be_sound && self.derived.is_none()
    }

    /// How long the sound runs, in seconds, as the structure pane worked it out: the
    /// *length* row of an MP3 or a FLAC, the *duration* of a WAVE or an MPEG-4 file. `None`
    /// when the file does not say.
    pub fn sound_length(&mut self) -> Option<f64> {
        let rows = &self.structure()?.rows;
        rows.iter()
            .filter(|r| r.label == "length" || r.label == "duration")
            .find_map(|r| crate::media::seconds_of(&r.value))
            .filter(|s| *s > 0.0)
    }

    /// A new number for a frame about to be asked for, which outdates every earlier one.
    pub fn film_ask(&mut self) -> u64 {
        self.film_ask = next_picture_serial();
        self.film_ask
    }

    /// The number of the last frame asked for.
    pub fn film_asked(&self) -> u64 {
        self.film_ask
    }

    /// The film stopped playing by itself — it ended, or the program playing it did. `false`
    /// when that is news of a play that was already replaced by something else.
    pub fn film_stopped(&mut self, ask: u64) -> bool {
        match &mut self.film {
            Some(state) if ask == self.film_ask && state.playing => {
                state.playing = false;
                state.want = state.at;
                true
            }
            _ => false,
        }
    }

    /// Show a frame of the film: the answer to the ask numbered `ask`, at `at` seconds.
    ///
    /// `false` when the answer is to a question that has been replaced since, and nothing
    /// changes. The first frame turns the viewer to the picture, the way a `.png` opens as
    /// one; later frames leave the mode alone, because a reader who went on to the bytes
    /// with `F4` while a frame was on its way meant to.
    pub fn show_frame(
        &mut self,
        ask: u64,
        film: crate::media::Film,
        at: f64,
        picture: crate::picture::Picture,
    ) -> bool {
        if ask != self.film_ask {
            return false;
        }
        self.picture = Some(Ok(std::sync::Arc::new(picture)));
        self.picture_serial = next_picture_serial();
        match &mut self.film {
            Some(state) => {
                state.film = film;
                state.at = at;
                // A frame that arrives while the film plays is one of many under the same
                // number; a still frame is the answer, and the wait is over.
                if !state.playing {
                    state.want = at;
                }
            }
            None => {
                self.film = Some(FilmState {
                    film,
                    at,
                    want: at,
                    playing: false,
                });
                self.set_mode(Mode::Image);
            }
        }
        true
    }

    /// Step through the film by tenths of its length: where to ask the next frame, and the
    /// number to ask it under. `None` when there is no film on screen to step through.
    pub fn film_step(&mut self, tenths: i32) -> Option<(f64, u64)> {
        let state = self.film.as_mut()?;
        state.want = state.film.step(state.want, tenths);
        state.playing = false;
        let want = state.want;
        Some((want, self.film_ask()))
    }

    /// Go to the first frame or to the last one worth asking for.
    pub fn film_end(&mut self, last: bool) -> Option<(f64, u64)> {
        let state = self.film.as_mut()?;
        state.want = if last { state.film.last() } else { 0.0 };
        state.playing = false;
        let want = state.want;
        Some((want, self.film_ask()))
    }

    /// Start or stop playing. The number returned is the one the frames will arrive under
    /// when it starts, and the one that outdates them when it stops; the position is where
    /// playing starts from, which is the frame on screen.
    pub fn film_play(&mut self, play: bool) -> Option<(f64, u64)> {
        let state = self.film.as_mut()?;
        state.playing = play;
        // Played to the end: the next play starts the film again rather than showing its
        // last frame for ever.
        if play && state.film.seconds > 0.0 && state.at >= state.film.last() {
            state.at = 0.0;
        }
        state.want = state.at;
        let at = state.at;
        Some((at, self.film_ask()))
    }

    /// The film's line for the status: where the frame is, how long the film runs, and what
    /// it is encoded as — `00:12 / 02:00  H.264/AVC 1920×1080`.
    pub fn film_note(&self) -> Option<String> {
        let state = self.film.as_ref()?;
        let film = &state.film;
        let mut out = crate::media::Film::clock(state.at);
        if film.seconds > 0.0 {
            out.push_str(&format!(" / {}", crate::media::Film::clock(film.seconds)));
        }
        out.push_str(&format!("  {} {}×{}", film.codec, film.width, film.height));
        Some(out)
    }

    /// Is this a file `Alt+B` can decode, and as what (SPEC 05 §1.13)?
    ///
    /// Small enough to decode in one go, not already a derived view of something else, and
    /// one of the formats the file command reads — told by what is in it, as there. A file
    /// that is only *mostly* an encoding is not one: decoding half of it would be bytes
    /// nobody wrote.
    pub fn reads_encoded(&mut self) -> Option<fcmd_core::codec::Format> {
        if self.derived.is_some() || self.source.len() > BASE64_LIMIT {
            return None;
        }
        let len = self.source.len() as usize;
        let bytes = self.source.read_vec(0, len).ok()?;
        fcmd_core::codec::detect(Some(&self.encoded_name()), &bytes)
    }

    /// The name of what is on screen, as the decoder is to take it: the file's own, or —
    /// when it is itself something decoded, a base64 inside a UU — the name that came out.
    fn encoded_name(&self) -> String {
        match &self.decoded {
            Some(name) => name.clone(),
            None => self
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        }
    }

    /// Decode the file and show what came out, keeping the original path in the title.
    ///
    /// Every format `Files → Decode` reads, found the same way: by what is in the file. One
    /// that nothing recognises is tried as base64 all the same, so that the refusal can say
    /// where it stops being base64 — which is what one wants to know about a token with a
    /// stray character in it.
    ///
    /// The bytes decide how they are shown: text when they read as text, the hex pane when
    /// they do not — which is the common case, because what people write down like this is
    /// usually something that is not text in the first place. `F4` and the mode wheel go
    /// back to the file as it is written, and `Shift+F2` saves what came out.
    pub fn as_decoded(&mut self) -> Result<DecodedView, fcmd_core::codec::Error> {
        use fcmd_core::codec::{self, Format, Input};
        if self.source.len() > BASE64_LIMIT {
            return Err(codec::Error::Malformed {
                format: Format::Base64,
                why: "the file is too large to decode here; Files → Decode writes it out".into(),
            });
        }
        let len = self.source.len() as usize;
        let bytes = self
            .source
            .read_vec(0, len)
            .map_err(|_| codec::Error::Base64(codec::base64::Error::Empty))?;
        let name = self.encoded_name();
        let mut files = match codec::detect(Some(&name), &bytes) {
            Some(_) => codec::decode_files(&[Input {
                name: &name,
                bytes: &bytes,
            }])?,
            None => vec![codec::Decoded {
                name: codec::carried_name(&name),
                bytes: codec::base64::decode(&bytes)?,
                format: Format::Base64,
                parts: 1,
                checked: false,
            }],
        };
        // A file that holds several shows the first: the viewer is one file at a time, and
        // the file command is the one that writes them all out.
        let others = files.len() - 1;
        let first = files.remove(0);
        let shown = DecodedView {
            format: first.format,
            bytes: first.bytes.len(),
            name: first.name.clone(),
            others,
            checked: first.checked,
        };
        let binary = crate::decode::looks_binary(&first.bytes[..first.bytes.len().min(8 * 1024)]);
        self.show_derived_bytes(first.format.id(), first.bytes);
        self.decoded = Some(first.name);
        if binary {
            self.set_mode(Mode::Hex);
            self.base_mode = Mode::Dump;
        }
        Ok(shown)
    }

    /// What `Alt+B` decoded, when that is what is on screen: the name it goes by and its
    /// bytes, for `Shift+F2` to write.
    pub fn decoded(&mut self) -> Option<(String, Vec<u8>)> {
        let name = self.decoded.clone()?;
        let len = self.source.len() as usize;
        let bytes = self.source.read_vec(0, len).ok()?;
        Some((name, bytes))
    }

    /// Is what is on screen something `Alt+B` decoded?
    pub fn shows_decoded(&self) -> bool {
        self.decoded.is_some()
    }

    /// The name what was decoded goes by, when that is what is on screen.
    pub fn decoded_name(&self) -> Option<&str> {
        self.decoded.as_deref()
    }

    /// Show the file rendered, if it is one we can render. `false` when it is not, so the
    /// caller can say why rather than leaving the key looking broken.
    pub fn as_markdown(&mut self) -> bool {
        if !self.renders_markdown() {
            return false;
        }
        self.set_mode(Mode::Markdown);
        true
    }

    fn scroll_text(&mut self, delta: i64, width: u16, height: u16) {
        let mut remaining = delta.abs();
        let down = delta > 0;
        let len = self.source.len();

        while remaining > 0 {
            if down {
                let segments = self.segment_count(self.top, width);
                if self.top_sub + 1 < segments {
                    self.top_sub += 1;
                } else {
                    match next_line_start(&mut *self.source, self.top) {
                        Some(next) => {
                            self.top = next;
                            self.top_sub = 0;
                        }
                        None => break,
                    }
                }
            } else if self.top_sub > 0 {
                self.top_sub -= 1;
            } else {
                match prev_line_start(&mut *self.source, self.top) {
                    Some(prev) => {
                        self.top = prev;
                        self.top_sub = self.segment_count(prev, width).saturating_sub(1);
                    }
                    None => break,
                }
            }
            remaining -= 1;
        }

        // Never scroll past the end: keep at least one row of content on screen.
        if self.top >= len && len > 0 {
            self.goto(len);
            let _ = height;
        }
    }

    /// Instructions have no fixed length, so scrolling decodes: forwards by one instruction,
    /// backwards by re-decoding a lead-in window (see `disasm::previous_instruction`).
    fn scroll_disasm(&mut self, delta: i64) {
        let arch = self.disasm_arch();
        let len = self.source.len();
        let mut remaining = delta.abs();
        while remaining > 0 {
            if delta > 0 {
                let window = self.source.read_vec(self.top, 32).unwrap_or_default();
                let step = disasm::disassemble(&window, self.top, self.top, arch, 1)
                    .ok()
                    .and_then(|lines| lines.first().map(|l| l.bytes.len() as u64))
                    .unwrap_or(1)
                    .max(1);
                if self.top + step >= len {
                    break;
                }
                self.disasm_trail.push(self.top);
                if self.disasm_trail.len() > 8192 {
                    self.disasm_trail.remove(0);
                }
                self.top += step;
            } else {
                if self.top == 0 {
                    break;
                }
                // Exact when we came down this way; a decoded guess when we did not.
                match self.disasm_trail.pop() {
                    Some(previous) if previous < self.top => self.top = previous,
                    _ => {
                        let lead = self.top.min(32);
                        let window = self
                            .source
                            .read_vec(self.top - lead, lead as usize)
                            .unwrap_or_default();
                        let previous = disasm::previous_instruction(&window, self.top, arch);
                        self.top = if previous >= self.top {
                            self.top.saturating_sub(1)
                        } else {
                            previous
                        };
                    }
                }
            }
            remaining -= 1;
        }
    }

    fn segment_count(&mut self, line_start: u64, width: u16) -> usize {
        if self.wrap == Wrap::Off {
            return 1;
        }
        let (bytes, _) = read_line(&mut *self.source, line_start);
        let text = expand_tabs(&self.codepage.decode(&bytes), self.tab_width);
        wrap_segments(&text, width.max(1) as usize, self.wrap)
            .len()
            .max(1)
    }

    // ── rendering ──────────────────────────────────────────────────────────────────────────

    /// The rows to put on screen, at most `height` of them.
    pub fn rows(&mut self, width: u16, height: u16) -> Vec<Row> {
        match self.mode {
            Mode::Text => self.rows_text(width, height),
            Mode::Hex => self.rows_hex(width, height),
            Mode::Dump => self.rows_dump(width, height),
            Mode::Disasm => self.rows_disasm(width, height),
            Mode::Markdown => self.rows_markdown(width, height),
            Mode::Table => self.rows_table(width, height),
            // A picture is not rows of text. The caller asks for [`Viewer::picture_cells`]
            // instead and paints them; this keeps the window blank rather than putting the
            // bytes of a PNG on the screen underneath it.
            Mode::Image => Vec::new(),
        }
    }

    fn rows_markdown(&mut self, width: u16, height: u16) -> Vec<Row> {
        self.render_markdown(width as usize);
        let (top, sub) = (self.top, self.top_sub);
        let pattern = self.pattern.is_some();
        let Some((_, lines)) = &self.markdown else {
            return Vec::new();
        };
        let start = Self::markdown_index(lines, top, sub);
        let mut out = Vec::with_capacity(height as usize);
        for line in lines.iter().skip(start).take(height as usize) {
            out.push(Row {
                offset: line.source,
                text: line.text.clone(),
                hits: Vec::new(),
                kind: RowKind::Text,
                spans: line.spans.clone(),
            });
        }
        // A search in a rendered document searches what is on screen, not the marks behind
        // it: somebody looking for `size` in a table means the word in the cell, and the
        // offsets of the source line it came from would land on the pipes.
        if pattern {
            for row in &mut out {
                row.hits = self.hits_in_text(&row.text);
            }
        }
        out
    }

    /// The architecture to decode with: the file's, or the host's for a raw sweep.
    /// Which instruction set the bytes are decoded with: the file's own when we could read a
    /// container, otherwise the host's — and when the host has no decoder (an ARM Mac, say)
    /// x86-64, which the status line calls an assumption rather than a fact.
    fn disasm_arch(&self) -> Arch {
        if let Some(binary) = &self.binary {
            return binary.arch;
        }
        let host = disasm::host_arch();
        if host.disassemblable() {
            host
        } else {
            Arch::X86_64
        }
    }

    fn rows_disasm(&mut self, width: u16, height: u16) -> Vec<Row> {
        let arch = self.disasm_arch();
        // 15 bytes is the longest x86 instruction, so this window always covers the screen.
        let window_len = height as usize * 16 + 32;
        let window = self
            .source
            .read_vec(self.top, window_len)
            .unwrap_or_default();
        if window.is_empty() {
            return Vec::new();
        }
        let base_va = self
            .binary
            .as_ref()
            .map(|b| b.va_for_offset(self.top))
            .unwrap_or(self.top);
        let mut lines = disasm::disassemble(&window, self.top, base_va, arch, height as usize)
            .unwrap_or_default();

        // Where each branch points, in file offsets, so `Enter` can follow one. The section
        // map comes from whichever reader has it: the disassembler's own parse, or the
        // structure pane's, which works on files too large for the first.
        if let Some(binary) = self.binary.as_ref() {
            binary.resolve_targets(&mut lines);
        } else if let Some(structure) = self.structure.as_ref().and_then(|s| s.as_ref()) {
            let map: Vec<structure::Mapping> = structure.maps.clone();
            disasm::resolve_targets(&mut lines, |va| {
                map.iter().find_map(|m| {
                    (va >= m.address && va < m.address.saturating_add(m.size))
                        .then(|| m.offset + (va - m.address))
                })
            });
        }
        // Remember what each row can follow, for `Enter` (SPEC 05 §1.9).
        self.disasm_targets = lines
            .iter()
            .filter_map(|l| l.target.as_ref().map(|t| (l.offset, *t)))
            .collect();

        let mut out = Vec::with_capacity(lines.len());
        for line in lines {
            if out.len() >= height as usize {
                break;
            }
            // A symbol that starts exactly here gets a heading of its own.
            if let Some(symbol) = self
                .binary
                .as_ref()
                .and_then(|b| b.functions.iter().find(|f| f.address == line.address))
            {
                if out.len() + 1 < height as usize {
                    out.push(Row {
                        offset: line.offset,
                        // Clipped like the instruction rows: a mangled Rust or C++ name runs
                        // to a couple of hundred characters, and a heading that overflowed
                        // the pane would push the frame off the screen.
                        text: truncate_to(
                            &format!("{:016X} <{}>:", line.address, symbol.name),
                            width as usize,
                        ),
                        hits: Vec::new(),
                        kind: RowKind::Label,
                        spans: Vec::new(),
                    });
                }
            }
            let hex: String = line
                .bytes
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" ");
            // A branch to a symbol reads as the symbol, which is the whole difference between
            // reading bytes and reading a program.
            let binary = self.binary.as_ref();
            let structure = self.structure.as_ref().and_then(|s| s.as_ref());
            let body = line.annotated(|va| {
                binary
                    .and_then(|b| b.symbol_at(va))
                    .or_else(|| structure.and_then(|s| s.symbol_at(va)))
            });
            let text = format!("{:016X}  {:<23}  {}", line.address, hex, body);
            out.push(Row {
                offset: line.offset,
                text: truncate_to(&text, width as usize),
                hits: Vec::new(),
                kind: if line.invalid {
                    RowKind::Dump
                } else {
                    RowKind::Code
                },
                spans: Vec::new(),
            });
        }
        out
    }

    /// What the first row on screen starts inside, for the colouring: a block comment opened
    /// above the window — a form's `{ … }` of binary data, a `/* … */` licence — goes on
    /// colouring the rows under it after it has scrolled off.
    ///
    /// The lines above are read back at most [`SYNTAX_LOOKBACK`] bytes, so a two-gigabyte log
    /// still opens at once; a comment opened further up than that is not seen, which is the
    /// same answer the viewer gave before for every comment. Moving down carries on from where
    /// the last scan stopped, so scrolling a long file line by line reads each line once.
    pub fn syntax_state_at_top(&mut self, syntax: &fcmd_syntax::Syntax) -> fcmd_syntax::State {
        let top = self.top;
        if self.mode != Mode::Text || top == 0 {
            return fcmd_syntax::State::default();
        }
        let (mut from, mut state) = match self.syntax_memo {
            Some((at, name, cp, state))
                if name == syntax.name
                    && cp == self.codepage
                    && at <= top
                    && top - at <= SYNTAX_LOOKBACK =>
            {
                (at, state)
            }
            _ => {
                let start = top.saturating_sub(SYNTAX_LOOKBACK);
                // Half a line is no line to scan: start at the first whole one.
                let start = if start == 0 {
                    0
                } else {
                    crate::nav::read_line(&mut *self.source, start - 1).1
                };
                (start.min(top), fcmd_syntax::State::default())
            }
        };
        while from < top {
            let (bytes, next) = read_line(&mut *self.source, from);
            if next <= from {
                break;
            }
            let text = self.codepage.decode(&bytes);
            state = syntax.line(&text, state).1;
            from = next;
        }
        self.syntax_memo = Some((top, syntax.name, self.codepage, state));
        state
    }

    /// The block guides of the rows on screen, one entry per row, with the columns already
    /// shifted for the horizontal scroll: `None` where they are not drawn — a syntax without
    /// blocks, a mode that is not text, or wrapped lines, where a row is not a line.
    ///
    /// The lines above the window are read back as far as [`crate::guides::LOOKBACK`], so a block
    /// opened up there still has its line down the screen.
    pub fn block_guides(
        &mut self,
        syntax: &fcmd_syntax::Syntax,
        height: u16,
    ) -> Option<Vec<crate::guides::Guides>> {
        if self.mode != Mode::Text || self.wrap != Wrap::Off || !crate::guides::applies(syntax) {
            return None;
        }
        let top = self.top;
        let len = self.source.len();
        let start = top.saturating_sub(crate::guides::LOOKBACK);
        let mut at = if start == 0 {
            0
        } else {
            crate::nav::read_line(&mut *self.source, start - 1).1
        };
        let mut lines = Vec::new();
        let mut from = 0;
        while at < len {
            if at >= top && from == 0 && !lines.is_empty() {
                from = lines.len();
            }
            if at >= top && lines.len() - from >= height as usize {
                break;
            }
            let (bytes, next) = read_line(&mut *self.source, at);
            lines.push(expand_tabs(&self.codepage.decode(&bytes), self.tab_width));
            if next <= at {
                break;
            }
            at = next;
        }
        let col = self.col;
        let shift = |cols: Vec<usize>| -> Vec<usize> {
            cols.into_iter()
                .filter(|c| *c >= col)
                .map(|c| c - col)
                .collect()
        };
        Some(
            crate::guides::guides(syntax, &lines, from)
                .into_iter()
                .map(|g| crate::guides::Guides {
                    through: shift(g.through),
                    ends: shift(g.ends),
                })
                .collect(),
        )
    }

    fn rows_text(&mut self, width: u16, height: u16) -> Vec<Row> {
        let width = width.max(1) as usize;
        let len = self.source.len();
        if len == 0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(height as usize);
        let mut offset = self.top;
        let mut skip = self.top_sub;

        while out.len() < height as usize {
            if offset > len || (offset == len && offset != 0) {
                break;
            }
            let (bytes, next) = read_line(&mut *self.source, offset);
            let decoded = expand_tabs(&self.codepage.decode(&bytes), self.tab_width);
            let hits = self.hits_for(&bytes, &decoded);

            if self.wrap == Wrap::Off {
                let text: String = decoded.chars().skip(self.col).take(width).collect();
                let shifted = shift_hits(&hits, self.col, width);
                out.push(Row {
                    offset,
                    text,
                    hits: shifted,
                    kind: RowKind::Text,
                    spans: Vec::new(),
                });
            } else {
                let segments = wrap_segments(&decoded, width, self.wrap);
                let mut char_base = 0usize;
                for (i, segment) in segments.iter().enumerate() {
                    let chars = segment.chars().count();
                    if i >= skip && out.len() < height as usize {
                        out.push(Row {
                            offset,
                            text: segment.clone(),
                            hits: shift_hits(&hits, char_base, chars),
                            kind: RowKind::Text,
                            spans: Vec::new(),
                        });
                    }
                    char_base += chars;
                }
                skip = 0;
            }

            if next <= offset {
                break;
            }
            offset = next;
            if offset >= len {
                break;
            }
        }
        out
    }

    fn rows_hex(&mut self, width: u16, height: u16) -> Vec<Row> {
        let bpr = self.hex_fit(width);
        let len = self.source.len();
        let mut out = Vec::with_capacity(height as usize);
        let mut offset = self.top;
        while out.len() < height as usize && offset < len {
            let bytes = self.source.read_vec(offset, bpr).unwrap_or_default();
            if bytes.is_empty() {
                break;
            }
            let mut hex = String::with_capacity(bpr * 3);
            for i in 0..bpr {
                match bytes.get(i) {
                    Some(b) => hex.push_str(&format!("{b:02X} ")),
                    None => hex.push_str("   "),
                }
                if i % 8 == 7 {
                    hex.push(' ');
                }
            }
            let printable: String = bytes
                .iter()
                .map(|b| match b {
                    0x20..=0x7e => *b as char,
                    _ => '.',
                })
                .collect();
            let hits = self.byte_hits(&bytes, |from, to| hex_cols(from, to, bpr));
            out.push(Row {
                offset,
                text: format!("{offset:08X}  {hex}|{printable}|"),
                hits,
                kind: RowKind::Hex,
                spans: Vec::new(),
            });
            offset += bytes.len() as u64;
        }
        out
    }

    fn rows_dump(&mut self, width: u16, height: u16) -> Vec<Row> {
        let per_row = width.max(1) as usize;
        let len = self.source.len();
        let mut out = Vec::with_capacity(height as usize);
        let mut offset = self.top;
        while out.len() < height as usize && offset < len {
            let bytes = self.source.read_vec(offset, per_row).unwrap_or_default();
            if bytes.is_empty() {
                break;
            }
            let text: String = self
                .codepage
                .decode(&bytes)
                .chars()
                .map(|c| {
                    if c == '\n' || c == '\r' || c == '\t' || c.is_control() {
                        '.'
                    } else {
                        c
                    }
                })
                .collect();
            let hits = self.byte_hits(&bytes, |from, to| self.dump_cols(&bytes, from, to));
            out.push(Row {
                offset,
                text,
                hits,
                kind: RowKind::Dump,
                spans: Vec::new(),
            });
            offset += bytes.len() as u64;
        }
        out
    }

    /// Every match inside a row of raw bytes (dump, hex), each turned into the columns it
    /// takes by `cols`, which gets the match's first byte and the byte after it.
    fn byte_hits(
        &self,
        bytes: &[u8],
        cols: impl Fn(usize, usize) -> Vec<(usize, usize)>,
    ) -> Vec<(usize, usize)> {
        let Some(pattern) = &self.pattern else {
            return Vec::new();
        };
        pattern
            .matches_in(bytes)
            .into_iter()
            .flat_map(|m| {
                let from = m.offset as usize;
                cols(from, (from + m.len).min(bytes.len()))
            })
            .collect()
    }

    /// The columns of bytes `from..to` of a dump row, in the characters they decode to.
    fn dump_cols(&self, bytes: &[u8], from: usize, to: usize) -> Vec<(usize, usize)> {
        let start = self.codepage.decode(&bytes[..from]).chars().count();
        let end = self.codepage.decode(&bytes[..to]).chars().count();
        if end > start {
            vec![(start, end - start)]
        } else {
            Vec::new()
        }
    }

    /// Where the match the last search landed on is drawn in `row`, for dump and hex, whose
    /// rows show bytes rather than characters: the columns, or `None` in any other mode
    /// (there the screen finds it among the hits by the row's offset). `width` is the one
    /// the rows were made for.
    pub fn landed_cols(&mut self, row: &Row, width: u16) -> Option<Vec<(usize, usize)>> {
        let m = self.last_match?;
        let per_row = match self.mode {
            Mode::Hex => self.hex_fit(width),
            Mode::Dump => width.max(1) as usize,
            _ => return None,
        };
        let (start, end) = (row.offset, row.offset + per_row as u64);
        let (m_start, m_end) = (m.offset, m.offset + m.len as u64);
        if m_end <= start || m_start >= end {
            return Some(Vec::new());
        }
        let from = (m_start.max(start) - start) as usize;
        let to = (m_end.min(end) - start) as usize;
        Some(match self.mode {
            Mode::Hex => hex_cols(from, to, per_row),
            _ => {
                let bytes = self
                    .source
                    .read_vec(row.offset, per_row)
                    .unwrap_or_default();
                let to = to.min(bytes.len());
                self.dump_cols(&bytes, from.min(to), to)
            }
        })
    }

    /// Search hits inside one line, as character ranges in the decoded text.
    fn hits_for(&self, bytes: &[u8], decoded: &str) -> Vec<(usize, usize)> {
        let Some(pattern) = &self.pattern else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for m in pattern.matches_in(bytes) {
            let start_bytes = m.offset as usize;
            let end_bytes = (start_bytes + m.len).min(bytes.len());
            let start = self.codepage.decode(&bytes[..start_bytes]).chars().count();
            let end = self.codepage.decode(&bytes[..end_bytes]).chars().count();
            // Tab expansion shifts the columns; recompute against the expanded text.
            let start = expand_shift(decoded, bytes, start, self.tab_width);
            let end = expand_shift(decoded, bytes, end, self.tab_width);
            if end > start {
                out.push((start, end - start));
            }
        }
        out
    }

    /// Where the query matches a string we rendered ourselves, in characters.
    fn hits_in_text(&self, text: &str) -> Vec<(usize, usize)> {
        let Some(pattern) = &self.pattern else {
            return Vec::new();
        };
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        for m in pattern.matches_in(bytes) {
            let from = m.offset as usize;
            let to = (from + m.len).min(bytes.len());
            if !text.is_char_boundary(from) || !text.is_char_boundary(to) {
                continue;
            }
            let start = text[..from].chars().count();
            let end = text[..to].chars().count();
            if end > start {
                out.push((start, end - start));
            }
        }
        out
    }

    // ── search ─────────────────────────────────────────────────────────────────────────────

    /// Compile a query and jump to the first match from the top of the screen.
    pub fn search(
        &mut self,
        query: &str,
        mode: SearchMode,
        case_insensitive: bool,
        backwards: bool,
        cancel: &CancelToken,
    ) -> Result<bool, SearchError> {
        self.search_with(query, mode, case_insensitive, false, backwards, cancel)
    }

    /// The same, with whole words as the dialog offers them.
    pub fn search_with(
        &mut self,
        query: &str,
        mode: SearchMode,
        case_insensitive: bool,
        whole_words: bool,
        backwards: bool,
        cancel: &CancelToken,
    ) -> Result<bool, SearchError> {
        let pattern =
            crate::search::compile_with(query, mode, case_insensitive, whole_words, self.codepage)?;
        self.pattern = Some(pattern);
        self.query = Some(query.to_string());
        Ok(self.step(backwards, cancel))
    }

    /// Search the *instructions* rather than the bytes (SPEC 05 §2.7's other half, and what
    /// `docs/02-features.md` §5b calls searching by instruction pattern).
    ///
    /// In disassembly mode this is the only search that means anything: nobody looking for a
    /// `call` wants the four letters of it to appear in the file. The query matches the text
    /// the disassembler prints — `call`, `jmp 0x401000`, `mov eax` — case-insensitively,
    /// with `*` standing for anything, so `mov *, eax` finds every move into that register.
    ///
    /// It walks instruction by instruction from where it is, decoding a window at a time,
    /// because an instruction stream has no index to jump about in.
    pub fn search_instructions(
        &mut self,
        query: &str,
        backwards: bool,
        cancel: &CancelToken,
    ) -> bool {
        let needle = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return false;
        }
        self.query = Some(query.to_string());
        self.pattern = None;
        let arch = self.disasm_arch();
        if !arch.disassemblable() {
            return false;
        }
        let len = self.len();
        let from = match (self.last_match, backwards) {
            (Some(m), false) => m.offset + 1,
            (Some(m), true) => m.offset.saturating_sub(1),
            (None, _) => self.top,
        };

        // A window at a time, forwards from here or backwards to the start.
        const WINDOW: usize = 64 * 1024;
        let mut at = if backwards {
            from.saturating_sub(WINDOW as u64)
        } else {
            from
        };
        loop {
            if cancel.is_cancelled() {
                return false;
            }
            let window = self.source.read_vec(at, WINDOW).unwrap_or_default();
            if window.is_empty() {
                return false;
            }
            let base = self
                .binary
                .as_ref()
                .map(|b| b.va_for_offset(at))
                .unwrap_or(at);
            // No limit: every instruction in the window is a candidate.
            let lines =
                disasm::disassemble(&window, at, base, arch, usize::MAX).unwrap_or_default();
            let hit = if backwards {
                lines
                    .iter()
                    .rev()
                    .find(|l| l.offset < from && matches(&l.text, &needle))
            } else {
                lines
                    .iter()
                    .find(|l| l.offset >= from && matches(&l.text, &needle))
            };
            if let Some(line) = hit {
                self.last_match = Some(Match {
                    offset: line.offset,
                    len: line.bytes.len(),
                });
                self.jump(line.offset);
                return true;
            }
            if backwards {
                if at == 0 {
                    return false;
                }
                at = at.saturating_sub(WINDOW as u64);
            } else {
                // Overlap by the longest instruction, so one straddling the edge is still
                // found — and never read past the end.
                at += WINDOW as u64 - 16;
                if at >= len {
                    return false;
                }
            }
        }
    }

    /// `Shift+F7` / `Alt+F7`: the same query again. In disassembly mode that means the next
    /// instruction matching the pattern, because that is what the search was.
    pub fn find_again(&mut self, backwards: bool, cancel: &CancelToken) -> bool {
        if self.pattern.is_none() {
            return match (self.mode, self.query.clone()) {
                (Mode::Disasm, Some(query)) => self.search_instructions(&query, backwards, cancel),
                _ => false,
            };
        }
        self.step(backwards, cancel)
    }

    /// The search that went off the end, made again from the other end of the file: from
    /// its start forwards, or from its end backwards. Where it was reading stays as it was
    /// when there is still nothing to find.
    pub fn find_from_edge(&mut self, backwards: bool, cancel: &CancelToken) -> bool {
        let kept = (self.top, self.top_sub, self.last_match, self.rendered_match);
        self.last_match = None;
        self.rendered_match = None;
        self.top_sub = 0;
        self.top = 0;
        if backwards {
            // Past the last row: a rendered document counts its rows, not its bytes.
            self.top = match self.mode {
                Mode::Markdown => u64::MAX,
                _ => self.source.len(),
            };
        }
        let found = self.find_again(backwards, cancel);
        if !found {
            (self.top, self.top_sub, self.last_match, self.rendered_match) = kept;
        }
        found
    }

    fn step(&mut self, backwards: bool, cancel: &CancelToken) -> bool {
        let Some(pattern) = self.pattern.clone() else {
            return false;
        };
        // Rendered text is searched as it is shown, a Markdown file as much as a document:
        // the rows are laid-out lines, and an offset in the source is not one of them.
        if self.mode == Mode::Markdown {
            return self.step_rendered(&pattern, backwards);
        }
        let from = match (self.last_match, backwards) {
            (Some(m), false) => m.offset + 1,
            (Some(m), true) => m.offset,
            (None, false) => self.top,
            (None, true) => self.top,
        };
        match find(&mut *self.source, &pattern, from, backwards, cancel) {
            Some(m) => {
                self.last_match = Some(m);
                self.jump(m.offset);
                true
            }
            None => false,
        }
    }

    pub fn clear_search(&mut self) {
        self.pattern = None;
        self.query = None;
        self.last_match = None;
        self.rendered_match = None;
    }

    pub fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    // ── follow ─────────────────────────────────────────────────────────────────────────────

    pub fn toggle_follow(&mut self) {
        self.follow = !self.follow;
        // Turning it on goes to the end at the next step, whatever the length is now.
        self.follow_len = 0;
    }

    /// Called on a timer: if the file grew and we are following, show the new end. A file
    /// that has not grown leaves the view where the reader put it.
    pub fn follow_tick(&mut self, width: u16, height: u16) -> bool {
        if !self.follow {
            return false;
        }
        let len = self.source.len();
        if len == self.follow_len && len != 0 {
            return false;
        }
        self.follow_len = len;
        let last = self.top;
        self.to_end(width, height);
        self.history.pop(); // following is not a jump the user wants to undo
        self.top != last
    }

    // ── status ─────────────────────────────────────────────────────────────────────────────

    pub fn status(&mut self) -> Status {
        let table = self.table_note();
        let len = self.source.len();
        let offset = self.top;
        let percent = match len {
            0 => 100,
            len => ((offset.min(len) * 100) / len) as u16,
        };
        Status {
            name: self.path.display_name(),
            mode: self.mode,
            wrap: self.wrap,
            codepage: self
                .codepage_label
                .clone()
                .unwrap_or_else(|| self.codepage.name().to_string()),
            offset,
            len,
            percent,
            follow: self.follow,
            search: self.query.clone(),
            bookmarks: self
                .bookmarks
                .iter()
                .enumerate()
                .filter_map(|(i, b)| b.map(|_| i))
                .collect(),
            binary: match (&self.binary, self.raw_disasm) {
                (Some(binary), _) => Some(disasm::summary(binary)),
                (None, Some(limit)) => Some(format!(
                    "raw {}{} sweep (over the {limit} MiB parse limit)",
                    self.disasm_arch().as_str(),
                    if disasm::host_arch().disassemblable() {
                        ""
                    } else {
                        " (assumed)"
                    }
                )),
                _ => None,
            },
            derived: self.derived.clone(),
            table,
        }
    }
}

fn clamp_offset(current: u64, delta: i64, len: u64) -> u64 {
    if delta >= 0 {
        current.saturating_add(delta as u64).min(len)
    } else {
        current.saturating_sub((-delta) as u64)
    }
}

/// Columns one hex row occupies for `bpr` bytes.
/// The columns bytes `from..to` of a hex row take: each byte's two digits, and the run of
/// them in the printable column, laid out as `rows_hex` writes the row.
fn hex_cols(from: usize, to: usize, bpr: usize) -> Vec<(usize, usize)> {
    // `00000000  ` before the digits; a byte is `XX `, with one more space after each eight.
    let digit = |i: usize| 10 + i * 3 + i / 8;
    let printable = 10 + bpr * 3 + bpr / 8 + 1;
    let mut out: Vec<(usize, usize)> = (from..to).map(|i| (digit(i), 2)).collect();
    if to > from {
        out.push((printable + from, to - from));
    }
    out
}

fn hex_row_width(bpr: usize) -> u16 {
    // `00000000  ` + `XX ` each + a space every eight + `|` + the printables + `|`.
    (8 + 2 + bpr * 3 + bpr / 8 + 1 + bpr + 1) as u16
}

/// Cut a string to `cols` display columns without the ellipsis a user would mistake for data.
fn truncate_to(text: &str, cols: usize) -> String {
    let mut out = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if used + w > cols {
            break;
        }
        out.push(ch);
        used += w;
    }
    out
}

/// Expand tabs to the next tab stop, so columns line up as the file's author intended.
pub fn expand_tabs(text: &str, tab_width: usize) -> String {
    let tab_width = tab_width.max(1);
    if !text.contains('\t') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 8);
    let mut column = 0usize;
    for ch in text.chars() {
        if ch == '\t' {
            let spaces = tab_width - (column % tab_width);
            out.extend(std::iter::repeat_n(' ', spaces));
            column += spaces;
        } else {
            out.push(ch);
            column += ch.width().unwrap_or(0);
        }
    }
    out
}

/// Split a line into segments of at most `width` display columns.
pub fn wrap_segments(text: &str, width: usize, wrap: Wrap) -> Vec<String> {
    if wrap == Wrap::Off || width == 0 {
        return vec![text.to_string()];
    }
    let mut segments = Vec::new();
    let mut current = String::new();
    let mut columns = 0usize;
    let mut last_space: Option<usize> = None;

    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if columns + w > width && !current.is_empty() {
            if wrap == Wrap::Word {
                if let Some(space) = last_space {
                    // Break at the last space instead of mid-word.
                    let (head, tail) = current.split_at(space);
                    let tail = tail.trim_start().to_string();
                    segments.push(head.trim_end().to_string());
                    current = tail;
                    columns = current.chars().filter_map(|c| c.width()).sum();
                    last_space = None;
                } else {
                    segments.push(std::mem::take(&mut current));
                    columns = 0;
                }
            } else {
                segments.push(std::mem::take(&mut current));
                columns = 0;
            }
        }
        if ch == ' ' {
            last_space = Some(current.len());
        }
        current.push(ch);
        columns += w;
    }
    segments.push(current);
    if segments.is_empty() {
        segments.push(String::new());
    }
    segments
}

/// Move highlight ranges into a window that starts at `from` and is `len` characters wide.
fn shift_hits(hits: &[(usize, usize)], from: usize, len: usize) -> Vec<(usize, usize)> {
    hits.iter()
        .filter_map(|(start, count)| {
            let end = start + count;
            if end <= from || *start >= from + len {
                return None;
            }
            let s = start.saturating_sub(from);
            let e = (end - from).min(len);
            (e > s).then_some((s, e - s))
        })
        .collect()
}

/// Map a character index in the raw decode onto the tab-expanded text.
fn expand_shift(expanded: &str, raw_bytes: &[u8], char_index: usize, tab_width: usize) -> usize {
    if !raw_bytes.contains(&b'\t') {
        return char_index;
    }
    // Count how many expanded characters correspond to the first `char_index` raw characters.
    let raw = String::from_utf8_lossy(raw_bytes);
    let mut column = 0usize;
    for (i, ch) in raw.chars().enumerate() {
        if i >= char_index {
            break;
        }
        if ch == '\t' {
            column += tab_width - (column % tab_width);
        } else {
            column += ch.width().unwrap_or(0);
        }
    }
    column.min(expanded.chars().count())
}

/// Does the instruction text match the pattern? The pieces of the pattern have to appear in
/// the text, in order; `*` is what stands between them, and a pattern with no `*` is simply a
/// substring. So `call` finds every call, `mov *, eax` every move into that register, and
/// `cmpsb` finds `repe cmpsb` too — a reader searching for an instruction is not thinking
/// about what prefixes it.
fn matches(text: &str, needle: &str) -> bool {
    // The disassembler pads its operands into columns; the pattern should not have to know.
    let text: String = text
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut at = 0usize;
    for part in needle.split('*') {
        if part.is_empty() {
            continue;
        }
        match text[at..].find(part) {
            Some(found) => at += found + part.len(),
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::BytesSource;

    fn viewer(bytes: &[u8]) -> Viewer {
        Viewer::new(
            Box::new(BytesSource::new(bytes.to_vec())),
            VPath::local("/tmp/sample"),
        )
    }

    fn texts(v: &mut Viewer, w: u16, h: u16) -> Vec<String> {
        v.rows(w, h).into_iter().map(|r| r.text).collect()
    }

    #[test]
    fn the_top_line_is_counted_and_found_again() {
        let text: String = (0..50).map(|i| format!("line {i}\n")).collect();
        let mut v = viewer(text.as_bytes());
        v.goto_line(20);
        assert_eq!(v.line_at_top(), 20);
        assert!(texts(&mut v, 40, 1)[0].starts_with("line 20"));
        v.goto_line(0);
        assert_eq!(v.line_at_top(), 0);
    }

    /// `Enter` on a picture's prompt graph in the structure pane: the graph, laid out as
    /// JSON, as a view of its own; on any other row, nothing of the kind.
    #[test]
    fn enter_on_an_image_model_s_graph_opens_it_laid_out() {
        fn chunk(kind: &[u8], body: &[u8]) -> Vec<u8> {
            let mut c = (body.len() as u32).to_be_bytes().to_vec();
            c.extend(kind);
            c.extend(body);
            c.extend([0, 0, 0, 0]);
            c
        }
        let mut p = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut ihdr = 1u32.to_be_bytes().to_vec();
        ihdr.extend(1u32.to_be_bytes());
        ihdr.extend([8, 2, 0, 0, 0]);
        p.extend(chunk(b"IHDR", &ihdr));
        let mut text = b"prompt\0".to_vec();
        text.extend(br#"{"1":{"class_type":"KSampler","inputs":{"seed":5}}}"#);
        p.extend(chunk(b"tEXt", &text));
        p.extend(chunk(b"IEND", b""));
        let mut v = viewer(&p);
        assert!(v.toggle_structure());
        let rows = v.structure().expect("a structure").rows.clone();
        let at = rows
            .iter()
            .position(|r| r.kind == crate::structure::RowKind::Text)
            .unwrap_or_else(|| panic!("no row that opens the graph: {rows:#?}"));
        v.struct_cursor = 0;
        assert!(!v.structure_text(), "the first row is a heading");
        v.struct_cursor = at;
        assert!(v.structure_text());
        let shown = texts(&mut v, 80, 10).join("\n");
        assert!(shown.contains("\"class_type\": \"KSampler\""), "{shown}");
        assert!(shown.lines().count() > 3, "laid out, not one line: {shown}");
    }

    /// `Enter` on the cover of an MP3 and of a FLAC: the picture itself, the way a picture
    /// file is shown; `F2` goes back to the bytes.
    #[test]
    fn enter_on_the_cover_of_a_song_shows_the_picture() {
        let buffer: image::RgbaImage =
            image::ImageBuffer::from_fn(3, 2, |_, _| image::Rgba([200, 30, 30, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(buffer)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let syncsafe = |n: usize| {
            [
                (n >> 21) as u8 & 0x7F,
                (n >> 14) as u8 & 0x7F,
                (n >> 7) as u8 & 0x7F,
                n as u8 & 0x7F,
            ]
        };
        // An ID3v2.4 tag with one APIC frame.
        let mut apic = b"\x03image/png\0\x03Cover\0".to_vec();
        apic.extend(&png);
        let mut frame = b"APIC".to_vec();
        frame.extend(syncsafe(apic.len()));
        frame.extend([0, 0]);
        frame.extend(&apic);
        let mut mp3 = b"ID3\x04\x00\x00".to_vec();
        mp3.extend(syncsafe(frame.len()));
        mp3.extend(&frame);
        mp3.extend(vec![0u8; 256]);

        // A FLAC with STREAMINFO and a PICTURE block.
        let mut picture = 3u32.to_be_bytes().to_vec();
        picture.extend(9u32.to_be_bytes());
        picture.extend(b"image/png");
        picture.extend(0u32.to_be_bytes());
        picture.extend([0u8; 16]);
        picture.extend((png.len() as u32).to_be_bytes());
        picture.extend(&png);
        let mut flac = b"fLaC".to_vec();
        flac.extend([0x00, 0, 0, 34]);
        flac.extend([0u8; 34]);
        flac.push(0x80 | 6);
        flac.extend(&(picture.len() as u32).to_be_bytes()[1..]);
        flac.extend(&picture);

        for bytes in [mp3, flac] {
            let mut v = viewer(&bytes);
            let before = v.mode;
            assert!(v.toggle_structure());
            let rows = v.structure().expect("a structure").rows.clone();
            let at = rows
                .iter()
                .position(|r| r.label == "cover")
                .unwrap_or_else(|| panic!("no cover row: {rows:#?}"));
            assert!(rows[at].value.starts_with("front cover"), "{:?}", rows[at]);
            v.struct_cursor = at;
            assert!(v.structure_text(), "the picture was not shown");
            assert_eq!(v.mode, Mode::Image);
            let shown = v.decode_picture().as_ref().expect("a picture").clone();
            assert_eq!((shown.width, shown.height), (3, 2));
            v.toggle_wrap(); // F2
            assert_ne!(v.mode, Mode::Image, "F2 goes back to the bytes");
            let _ = before;
        }
    }

    /// `Enter` on the lyrics of an MP3 in the structure pane: the words, line by line, as a
    /// view of their own — the frame is read where the row points.
    #[test]
    fn enter_on_the_lyrics_of_an_mp3_opens_the_words() {
        let words = "[Verse 1]\nPrima riga\nSeconda riga\n\0";
        let mut uslt = b"\x03eng\0".to_vec();
        uslt.extend(words.as_bytes());
        let n = uslt.len();
        let mut frames = b"TIT2".to_vec();
        frames.extend([0, 0, 0, 6, 0, 0]);
        frames.extend(b"\x03Brano");
        frames.extend(b"USLT");
        frames.extend([
            (n >> 21) as u8 & 0x7F,
            (n >> 14) as u8 & 0x7F,
            (n >> 7) as u8 & 0x7F,
            n as u8 & 0x7F,
            0,
            0,
        ]);
        frames.extend(&uslt);
        let len = frames.len();
        let mut m = b"ID3\x04\x00\x00".to_vec();
        m.extend([0, 0, (len >> 7) as u8 & 0x7F, len as u8 & 0x7F]);
        m.extend(frames);
        m.extend(vec![0u8; 512]);
        let mut v = viewer(&m);
        assert!(v.toggle_structure());
        let rows = v.structure().expect("a structure").rows.clone();
        let at = rows
            .iter()
            .position(|r| r.kind == crate::structure::RowKind::Text && r.label == "lyrics")
            .unwrap_or_else(|| panic!("no lyrics row: {rows:#?}"));
        v.struct_cursor = at;
        assert!(v.structure_text());
        let shown = texts(&mut v, 80, 10).join("\n");
        assert!(shown.contains("[Verse 1]"), "{shown}");
        assert!(shown.contains("Seconda riga"), "{shown}");
        assert!(shown.lines().count() >= 3, "line by line: {shown}");
    }

    /// A form's `{ … }` of binary data scrolled half off the top: the rows still on screen
    /// are inside the block, and they stay its colour.
    #[test]
    fn a_block_opened_above_the_window_still_colours_the_rows_under_it() {
        let mut text = String::from("object Image4: TImage\n  PNG = {\n");
        for _ in 0..40 {
            text.push_str("    89504E470D0A1A0A0000000D49484452\n");
        }
        text.push_str("    4E44AE426082}\n  Align = Left\nend\n");
        let mut v = Viewer::new(
            Box::new(BytesSource::new(text.into_bytes())),
            VPath::local("BarCode_Client.fmx"),
        );
        let syntax = fcmd_syntax::of_name("BarCode_Client.fmx").expect("a form has a syntax");
        assert_eq!(v.syntax_state_at_top(syntax), fcmd_syntax::State::default());
        // Down past the line that opens the block, one line at a time and then in one jump:
        // both ways land inside it.
        for _ in 0..10 {
            v.scroll(1, 80, 5);
        }
        let stepped = v.syntax_state_at_top(syntax);
        assert_ne!(stepped, fcmd_syntax::State::default(), "inside the block");
        v.syntax_memo = None;
        assert_eq!(
            v.syntax_state_at_top(syntax),
            stepped,
            "the same from scratch"
        );
        // And past its end, out of it again.
        v.to_end(80, 2);
        assert_eq!(v.syntax_state_at_top(syntax), fcmd_syntax::State::default());
    }

    /// A viewer on a Markdown file, which is what `renders_markdown` asks about.
    fn markdown_viewer(text: &str) -> Viewer {
        Viewer::new(
            Box::new(BytesSource::new(text.as_bytes().to_vec())),
            VPath::local("/tmp/read.md"),
        )
    }

    /// A `.docx` of these paragraphs of `word/document.xml`, as a viewer on it.
    fn document_viewer(name: &str, body: &str) -> Viewer {
        use std::io::Write;
        let xml = format!("<w:document><w:body>{body}</w:body></w:document>");
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (part, text) in [
            (
                "docProps/core.xml",
                "<cp:coreProperties><dc:title>Report</dc:title></cp:coreProperties>",
            ),
            ("word/document.xml", xml.as_str()),
        ] {
            zip.start_file(part, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        Viewer::new(
            Box::new(BytesSource::new(bytes)),
            VPath::local(std::env::temp_dir().join(name)),
        )
    }

    fn para(text: &str) -> String {
        format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
    }

    /// An `.xlsx` of one sheet whose cells are these rows of `<sheetData>`.
    #[cfg(feature = "sheets")]
    fn workbook_viewer(rows: &str) -> Viewer {
        use std::io::Write;
        let sheet = format!("<worksheet><sheetData>{rows}</sheetData></worksheet>");
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (part, text) in [
            (
                "xl/workbook.xml",
                r#"<workbook xmlns:r="r"><sheets><sheet name="Big" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
            ),
            (
                "xl/_rels/workbook.xml.rels",
                r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml" Type="x"/></Relationships>"#,
            ),
            ("xl/worksheets/sheet1.xml", sheet.as_str()),
        ] {
            zip.start_file(part, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        Viewer::new(
            Box::new(BytesSource::new(bytes)),
            VPath::local(std::env::temp_dir().join("big.xlsx")),
        )
    }

    /// A sheet longer than a page opens on its first page, `End` goes to its last one, and
    /// moving past the top of a page goes on into the page before it, under the heading of
    /// the first (issue #113).
    #[cfg(feature = "sheets")]
    #[test]
    fn a_long_sheet_is_shown_a_page_at_a_time() {
        let page = crate::document::SHEET_ROWS;
        let rows: String = std::iter::once(
            r#"<row r="1"><c r="A1" t="inlineStr"><is><t>Id</t></is></c><c r="B1" t="inlineStr"><is><t>Name</t></is></c></row>"#.to_string(),
        )
        .chain((2..=page + 10).map(|r| {
            format!(r#"<row r="{r}"><c r="A{r}"><v>{}</v></c><c r="B{r}" t="inlineStr"><is><t>n{r}</t></is></c></row>"#, r - 1)
        }))
        .collect();
        let mut v = workbook_viewer(&rows);
        assert!(v.reads_table());
        assert!(v.as_table());
        let note = v.table_note().unwrap();
        assert!(note.contains(&format!("rows 1–{page} of more")), "{note}");
        assert!(!note.contains("cut"), "{note}");
        v.to_end(80, 12);
        let note = v.table_note().unwrap();
        assert!(
            note.ends_with(&format!("rows {}–{}", page + 1, page + 10)),
            "{note}"
        );
        let shown = texts(&mut v, 80, 12);
        assert!(
            shown[0].contains("Id") && shown[0].contains("Name"),
            "{shown:?}"
        );
        assert!(
            shown.iter().any(|l| l.contains(&format!("n{}", page + 10))),
            "{shown:?}"
        );
        // Up past the first row of the last page: the page before, on its last row.
        v.to_start();
        v.to_end(80, 12);
        v.scroll_table(-10);
        let note = v.table_note().unwrap();
        assert!(note.contains(&format!("rows 1–{page}")), "{note}");
        let here = v
            .table
            .as_ref()
            .unwrap()
            .cells(&mut *v.source, None, v.table_cursor);
        assert_eq!(here[1], format!("n{page}"));
        v.to_start();
        assert!(v.table_note().unwrap().contains("rows 1–"));
    }

    /// A workbook that cannot be read says why rather than being nothing.
    #[cfg(feature = "sheets")]
    #[test]
    fn a_workbook_that_cannot_be_read_says_why() {
        let mut v = Viewer::new(
            Box::new(BytesSource::new(b"PK not really".to_vec())),
            VPath::local(std::env::temp_dir().join("broken.xlsx")),
        );
        assert!(!v.as_table());
        assert_eq!(
            v.sheet_error(),
            Some(crate::document::DocumentError::Unreadable)
        );
    }

    #[test]
    fn a_short_file_is_handed_over_whole_as_text_and_a_long_one_is_not() {
        let mut v = viewer("caf\u{e9}\n".as_bytes());
        assert_eq!(v.text_within(100).as_deref(), Some("caf\u{e9}\n"));
        assert_eq!(v.text_within(3), None);
        // In its own code page, and without the mark that says which.
        let mut wide = vec![0xFF, 0xFE];
        wide.extend_from_slice(&Codepage::Utf16Le.encode("ciao"));
        let mut v = viewer(&wide);
        assert_eq!(v.text_within(100).as_deref(), Some("ciao"));
    }

    #[test]
    fn a_playlist_opens_as_its_list_and_goes_back_to_its_text() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("here.mp3"), b"x").unwrap();
        let text = "#EXTM3U\n#EXTINF:187,Band - Here\nhere.mp3\n#EXTINF:65,Gone\ngone.mp3\n";
        let file = dir.path().join("mix.m3u");
        std::fs::write(&file, text).unwrap();
        let source = crate::source::FileSource::open(&file).unwrap();
        let mut v = Viewer::new(Box::new(source), VPath::local(&file));
        v.playlist_dir = Some(dir.path().to_path_buf());
        assert_eq!(
            v.mode,
            Mode::Text,
            "a playlist is text until it is laid out"
        );
        assert!(v.renders_document());
        assert_eq!(v.playlist_counts(), None);
        assert_eq!(v.as_document(), Some(Ok(())));
        assert_eq!(v.mode, Mode::Markdown);
        assert!(v.in_document());
        assert_eq!(v.playlist_counts(), Some((2, 1)));
        let rows: Vec<String> = v.rows(40, 10).into_iter().map(|r| r.text).collect();
        assert_eq!(
            rows,
            [
                "1. Band - Here (3:07)",
                "   here.mp3",
                "2. Gone (1:05)",
                "   ✗ gone.mp3"
            ]
        );
        // It is searched as it is shown.
        let cancel = CancelToken::new();
        assert!(v
            .search("gone.mp3", SearchMode::Plain, false, false, &cancel)
            .unwrap());

        // `F2` is the way to the source, where it wraps as in any text from then on.
        v.toggle_wrap();
        assert_eq!(v.mode, Mode::Text);
        assert!(!v.in_document());
        assert_eq!(v.playlist_counts(), None);
        assert_eq!(v.rows(40, 1)[0].text, "#EXTM3U");
        // `Shift+F4` from the list is the hex of the file, not of the list.
        assert_eq!(v.as_document(), Some(Ok(())));
        v.toggle_hex();
        assert_eq!(v.mode, Mode::Hex);
        assert!(v.rows(80, 1)[0].text.contains("23 45 58 54"));
        v.toggle_hex();
        assert_eq!(v.mode, Mode::Text);
        // Asked for by its mode — a file remembered as laid out — it is the list again.
        v.set_mode(Mode::Markdown);
        assert!(v.in_document());
        assert_eq!(v.rows(40, 1)[0].text, "1. Band - Here (3:07)");
    }

    #[test]
    fn a_playlist_with_nothing_in_it_or_too_much_stays_the_text_it_is() {
        let empty = Box::new(BytesSource::new(b"#EXTM3U\n# nothing yet\n".to_vec()));
        let mut v = Viewer::new(empty, VPath::local("empty.m3u"));
        assert_eq!(v.as_document(), None);
        assert_eq!(v.mode, Mode::Text);
        v.set_mode(Mode::Markdown);
        assert!(!v.in_document());

        let line = "some/folder/with/a/song.mp3\n";
        let big = line.repeat(PLAYLIST_LIMIT as usize / line.len() + 1);
        let mut v = Viewer::new(
            Box::new(BytesSource::new(big.into_bytes())),
            VPath::local("big.m3u8"),
        );
        assert_eq!(
            v.as_document(),
            Some(Err(crate::document::DocumentError::TooLarge))
        );
        assert_eq!(v.mode, Mode::Text);

        // A `.pls` is read by its keys, and with no folder given nothing is marked.
        let pls = "[playlist]\nFile1=a.mp3\nTitle1=One\nLength1=59\n";
        let mut v = Viewer::new(
            Box::new(BytesSource::new(pls.as_bytes().to_vec())),
            VPath::local("radio.pls"),
        );
        assert_eq!(v.as_document(), Some(Ok(())));
        assert_eq!(v.playlist_counts(), Some((1, 0)));
        let rows: Vec<String> = v.rows(40, 10).into_iter().map(|r| r.text).collect();
        assert_eq!(rows, ["1. One (0:59)", "   a.mp3"]);
    }

    #[test]
    fn a_document_opens_as_its_text_and_goes_back_to_its_bytes() {
        let body = format!(
            "<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t>Report</w:t></w:r></w:p>{}",
            para("Version 3.5 is out.")
        );
        let mut v = document_viewer("report.docx", &body);
        assert_eq!(v.mode, Mode::Dump, "a zip is bytes until it is laid out");
        assert!(v.renders_document());
        assert_eq!(v.as_document(), Some(Ok(())));
        assert_eq!(v.mode, Mode::Markdown);
        assert!(v.in_document());
        let rows: Vec<String> = v.rows(40, 10).into_iter().map(|r| r.text).collect();
        assert_eq!(rows, ["Report", "══════", "", "Version 3.5 is out."]);
        // The structure pane still says what the file says about itself.
        assert!(v.structure().is_some_and(|s| s.summary.contains("Report")));
        // It is one view of the file, not a file of its own: nothing is laid out twice.
        assert!(!v.renders_document());
        assert_eq!(v.as_document(), None);

        // `F2` is the way to the source, and the source of a `.docx` is a zip.
        v.toggle_wrap();
        assert_eq!(v.mode, Mode::Dump);
        assert!(!v.in_document());
        assert!(v.derived.is_none());
        assert!(v.rows(40, 2)[0].text.starts_with("PK"));
        // And back, and from there to the hex of the file, not of the text.
        assert_eq!(v.as_document(), Some(Ok(())));
        v.toggle_hex();
        assert_eq!(v.mode, Mode::Hex);
        assert!(!v.in_document());
        assert!(v.rows(80, 1)[0].text.contains("50 4B 03 04"));
        v.toggle_hex();
        assert_eq!(v.mode, Mode::Dump);

        // Asked for by its mode — a file remembered as laid out — it is laid out, not
        // drawn as Markdown over its own bytes.
        v.set_mode(Mode::Markdown);
        assert!(v.in_document());
        assert_eq!(v.rows(40, 1)[0].text, "Report");
    }

    #[test]
    fn a_search_in_a_document_finds_the_text_as_it_is_shown() {
        let mut body = String::new();
        for i in 0..40 {
            body.push_str(&para(&format!("Line {i} of the report.")));
        }
        body.push_str(&para("The total is 3.5 (three and a half)."));
        body.push_str(&para("Nothing else."));
        body.push_str(&para("Again: 3.5 exactly."));
        let mut v = document_viewer("totals.docx", &body);
        assert_eq!(v.as_document(), Some(Ok(())));
        let cancel = CancelToken::new();
        // The text behind the screen has a backslash before the full stop; the reader's
        // query has not, and it is the reader who is searching.
        assert!(v
            .search("3.5 (three", SearchMode::Plain, false, false, &cancel)
            .unwrap());
        let rows = v.rows(60, 3);
        assert_eq!(rows[0].text, "The total is 3.5 (three and a half).");
        assert_eq!(rows[0].hits, [(13, 10)]);
        // Again, forwards and then back.
        assert!(v
            .search("3.5", SearchMode::Plain, false, false, &cancel)
            .unwrap());
        assert_eq!(v.rows(60, 1)[0].text, "Again: 3.5 exactly.");
        assert!(!v.find_again(false, &cancel), "there is no third");
        assert!(v.find_again(true, &cancel));
        assert_eq!(
            v.rows(60, 1)[0].text,
            "The total is 3.5 (three and a half)."
        );
        // `Ctrl+Z` goes back to where the search started from.
        assert!(v.undo_jump());
        assert!(!v
            .search("no such words", SearchMode::Plain, false, false, &cancel)
            .unwrap());
    }

    #[test]
    fn a_document_that_cannot_be_read_stays_as_it_was() {
        // The name of a document on something that is not one.
        let mut v = Viewer::new(
            Box::new(BytesSource::new(b"PK\x03\x04 not really".to_vec())),
            VPath::local(std::env::temp_dir().join("broken.odt")),
        );
        assert_eq!(
            v.as_document(),
            Some(Err(crate::document::DocumentError::Unreadable))
        );
        assert_eq!(v.mode, Mode::Dump);
        assert!(!v.in_document());
        v.set_mode(Mode::Markdown);
        assert_eq!(v.mode, Mode::Dump, "nor by asking for the mode");
        // Too much XML for the allowance: refused, and the bytes are still there to read.
        let filler = "<w:p><w:r><w:t>          </w:t></w:r></w:p>";
        let body = filler.repeat(crate::document::XML_LIMIT / filler.len() + 1);
        let mut v = document_viewer("bomb.docx", &body);
        assert_eq!(
            v.as_document(),
            Some(Err(crate::document::DocumentError::TooLarge))
        );
        assert_eq!(v.mode, Mode::Dump);
        assert!(v.rows(40, 1)[0].text.starts_with("PK"));
        // And a name that says nothing is not tried at all.
        let mut v = document_viewer("report.zip", &para("x"));
        assert_eq!(v.as_document(), None);
    }

    /// A viewer on a tabular file, which is what `reads_table` asks about.
    fn table_viewer(name: &str, text: &str) -> Viewer {
        Viewer::new(
            Box::new(BytesSource::new(text.as_bytes().to_vec())),
            VPath::local(format!("/tmp/{name}")),
        )
    }

    /// A base64 file decoded in place (SPEC 05 §1.13): the viewer keeps the path and shows
    /// what came out, as text when it is text and in the hex pane when it is not.
    /// A picture opens as the picture (SPEC 05 §1.14), and `F4`'s wheel goes on to the
    /// bytes for the times one came for those instead.
    #[test]
    fn a_picture_opens_as_a_picture_and_the_wheel_goes_on_to_its_bytes() {
        // A 4×4 PNG written here, so the test depends on no file in the tree.
        let buffer: image::RgbaImage = image::ImageBuffer::from_fn(4, 4, |x, _| {
            image::Rgba(if x < 2 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            })
        });
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgba8(buffer)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();

        let mut v = Viewer::new(
            Box::new(BytesSource::new(bytes.clone())),
            VPath::local("/tmp/shot.png"),
        );
        assert_eq!(v.mode, Mode::Image, "it opens as the picture");
        assert_eq!(v.status().mode.letter(), 'i');
        assert_eq!(v.picture_note().unwrap(), "PNG 4×4");
        // Nothing is written in this mode: the caller paints the cells instead.
        assert!(v.rows(40, 10).is_empty());
        let cells = v.picture_cells(40, 10, [0, 0, 0]);
        assert_eq!(
            cells.len(),
            2,
            "four pixels tall is two rows of half blocks"
        );
        assert_eq!(cells[0][0].0, [255, 0, 0]);

        // A limit smaller than the file puts the viewer back on the bytes rather than
        // leaving it in a mode it cannot draw: the quick view sets one, so that the cursor
        // walking a directory of photographs does not decode one per keystroke.
        let mut small = Viewer::new(
            Box::new(BytesSource::new(bytes.clone())),
            VPath::local("/tmp/shot.png"),
        );
        assert_eq!(small.mode, Mode::Image);
        small.limit_pictures(8);
        assert_ne!(small.mode, Mode::Image, "too large for this window's limit");
        assert!(small.picture_note().is_err());

        // `F2` goes to the text, which for a PNG is the bytes as characters.
        v.toggle_wrap();
        assert_eq!(v.mode, Mode::Text);
        // And a file that is not a picture says so rather than clearing the window.
        let mut v = table_viewer("notes.txt", "just some prose\n");
        assert!(!v.as_picture());
        assert_eq!(v.mode, Mode::Text);
        assert!(v.picture_note().is_err());
    }

    #[test]
    fn a_base64_file_is_decoded_and_shown_as_what_came_out() {
        use fcmd_core::codec::Format;
        let mut v = table_viewer("token.txt", "aGVsbG8sIHdvcmxkCg==\n");
        assert_eq!(v.reads_encoded(), Some(Format::Base64));
        assert_eq!(v.as_decoded().map(|d| d.bytes), Ok(13));
        assert_eq!(v.derived.as_deref(), Some("base64"));
        assert_eq!(v.mode, Mode::Text);
        assert_eq!(texts(&mut v, 40, 2)[0].trim_end(), "hello, world");

        // Bytes that are not text open in the hex pane, which is what one came to look at.
        // `AAECA/8=` is 00 01 02 03 ff.
        let mut v = table_viewer("blob.b64", "AAECA/8=\n");
        assert_eq!(v.as_decoded().map(|d| d.bytes), Ok(5));
        assert_eq!(v.mode, Mode::Hex);

        // A file that is not base64 says where it stops being base64 and changes nothing.
        let mut v = table_viewer("prose.txt", "This is a sentence, not a payload.\n");
        assert_eq!(v.reads_encoded(), None);
        assert_eq!(
            v.as_decoded().unwrap_err().to_string(),
            "byte 18 is 0x2c, which is not base64"
        );
        assert_eq!(v.mode, Mode::Text);
        assert_eq!(v.derived, None, "the file is still the file");
        assert!(!v.shows_decoded());

        // And a derived view is not offered again: there is one undoing per file.
        let mut v = table_viewer("token.txt", "aGVsbG8sIHdvcmxkCg==\n");
        assert_eq!(v.as_decoded().map(|d| d.bytes), Ok(13));
        assert_eq!(v.reads_encoded(), None);
    }

    /// `Alt+B` reads every format the file command reads (SPEC 05 §1.13), and what came out
    /// is there for `Shift+F2` under the name the file carried.
    #[test]
    fn every_encoding_the_file_command_reads_is_decoded_in_the_viewer() {
        use fcmd_core::codec::{encode_file, EncodeOptions, Format};
        let plain = "hello, world — and a second line\n".repeat(4);
        for format in Format::FILES {
            let options = EncodeOptions {
                format,
                line: None,
                part_size: None,
            };
            let written = encode_file("note.txt", plain.as_bytes(), &options).unwrap();
            let coded: String = written[0].bytes.iter().map(|b| *b as char).collect();
            let mut v = Viewer::new(
                Box::new(crate::source::BytesSource::new(written[0].bytes.clone())),
                VPath::local(std::env::temp_dir().join(&written[0].name)),
            );
            assert_eq!(v.reads_encoded(), Some(format), "{coded}");
            let shown = v.as_decoded().unwrap();
            assert_eq!(shown.format, format);
            assert_eq!(shown.bytes, plain.len());
            assert_eq!(shown.name, "note.txt");
            assert_eq!(shown.others, 0);
            assert_eq!(shown.checked, format == Format::Yenc);
            assert_eq!(v.derived.as_deref(), Some(format.id()));
            assert_eq!(v.mode, Mode::Text);
            assert_eq!(
                v.decoded(),
                Some(("note.txt".to_string(), plain.clone().into_bytes()))
            );
        }

        // A UU file with a base64 inside it: the key again decodes what the key decoded.
        let inner = "aGVsbG8sIHdvcmxkCg==\n";
        let options = EncodeOptions {
            format: Format::Uu,
            line: None,
            part_size: None,
        };
        let outer = encode_file("token.b64", inner.as_bytes(), &options).unwrap();
        let mut v = Viewer::new(
            Box::new(crate::source::BytesSource::new(outer[0].bytes.clone())),
            VPath::local(std::env::temp_dir().join("token.b64.uue")),
        );
        assert_eq!(v.as_decoded().map(|d| d.name), Ok("token.b64".to_string()));
        let again = v.as_decoded().unwrap();
        assert_eq!(
            (again.format, again.name.as_str()),
            (Format::Base64, "token")
        );
        assert_eq!(texts(&mut v, 40, 2)[0].trim_end(), "hello, world");

        // A damaged yEnc file says so and shows nothing of it.
        let damaged =
            b"=ybegin line=128 size=3 name=a\n\x8b\x8c\x8d\n=yend size=3 crc32=00000000\n";
        let mut v = Viewer::new(
            Box::new(crate::source::BytesSource::new(damaged.to_vec())),
            VPath::local(std::env::temp_dir().join("a.yenc")),
        );
        assert!(v.as_decoded().unwrap_err().to_string().contains("CRC32"));
        assert!(!v.shows_decoded());
    }

    #[test]
    fn table_rows_are_marked_copied_and_the_heading_turned_round() {
        let mut v = table_viewer("people.csv", "name,age\nmb,51\nada,36\nlee,8\n");
        assert!(v.as_table());
        let _ = texts(&mut v, 40, 6);
        // Nothing marked: the cursor's row, under the heading.
        assert_eq!(v.table_copy(), Some(("name\tage\nmb\t51\n".into(), 1)));
        // `Ins` marks and moves on; `Shift+↑` takes a mark off going back.
        assert_eq!(v.table_mark(1), Some(1));
        assert_eq!(v.table_mark(1), Some(2));
        assert_eq!(v.table_row_state(2), (false, true));
        assert_eq!(v.table_row_state(4), (true, false));
        assert_eq!(
            v.table_copy(),
            Some(("name\tage\nmb\t51\nada\t36\n".into(), 2))
        );
        let note = v.status().table.expect("a note");
        assert!(note.contains("2 marked"), "{note}");

        // The heading guessed right, and `Ctrl+H` says it is data after all.
        assert_eq!(v.table_toggle_header(), Some(false));
        assert_eq!(v.table_rows(), 4);
        let rows = texts(&mut v, 40, 6);
        assert!(rows[0].starts_with("#1"), "{:?}", rows[0]);
        assert!(rows[2].starts_with("name"), "{:?}", rows[2]);
        let note = v.status().table.expect("a note");
        assert!(note.contains("no heading"), "{note}");
        assert_eq!(v.table_copy(), Some(("name\tage\n".into(), 1)));
        assert_eq!(v.table_toggle_header(), Some(true));
        assert_eq!(v.table_rows(), 3);

        // A cell that would split the paste is quoted.
        let mut v = table_viewer("q.csv", "a,b\n\"x\ty\",\"say \"\"hi\"\"\"\n");
        assert!(v.as_table());
        let _ = texts(&mut v, 40, 6);
        assert_eq!(
            v.table_copy(),
            Some(("a\tb\n\"x\ty\"\t\"say \"\"hi\"\"\"\n".into(), 1))
        );
    }

    #[test]
    fn a_jsonl_table_has_no_heading_to_turn_round() {
        let mut v = table_viewer("log.jsonl", "{\"a\":1,\"b\":2}\n{\"a\":3,\"b\":4}\n");
        assert!(v.as_table());
        assert_eq!(v.table_toggle_header(), None);
    }

    #[test]
    fn a_csv_reads_as_a_table_with_a_heading_that_stays_put() {
        let mut v = table_viewer("people.csv", "name,age\nmb,51\nada,36\nlee,8\n");
        assert!(v.reads_table());
        assert!(v.as_table());
        assert_eq!(v.mode, Mode::Table);
        assert_eq!(v.status().mode.letter(), 'b');

        let rows = texts(&mut v, 40, 5);
        assert_eq!(rows[0], "name │ age");
        assert!(rows[1].starts_with("────"), "{:?}", rows[1]);
        assert_eq!(rows[2], "mb   │ 51 ");
        assert_eq!(rows[4], "lee  │ 8  ");

        // Moving moves the cursor, and once the cursor reaches the bottom of the window the
        // rows move under a heading that stays where it is.
        let _ = texts(&mut v, 40, 4);
        v.scroll(1, 40, 4);
        assert_eq!((v.table_row, v.table_cursor), (0, 1));
        v.scroll(1, 40, 4);
        assert_eq!((v.table_row, v.table_cursor), (1, 2));
        let rows = texts(&mut v, 40, 4);
        assert_eq!(rows[0], "name │ age");
        assert_eq!(rows[2], "ada  │ 36 ");
        // And `top` follows the record, so a bookmark or a search means the same thing here.
        assert_eq!(v.top, "name,age\nmb,51\n".len() as u64);

        // The status line says what it was read as, and admits the delimiter was a guess.
        let note = v.status().table.expect("a note");
        assert!(note.contains("CSV"), "{note}");
        assert!(note.contains('`'), "the delimiter should be named: {note}");
        assert!(note.contains("3 × 2"), "{note}");

        // `F2` goes back to the commas.
        v.toggle_wrap();
        assert_eq!(v.mode, Mode::Text);
    }

    #[test]
    fn json_lines_read_as_a_table_and_a_plain_text_file_does_not() {
        let mut v = table_viewer("log.jsonl", "{\"at\":\"now\",\"ok\":true}\n");
        assert!(v.as_table());
        let rows = texts(&mut v, 40, 3);
        assert_eq!(rows[0], "at  │ ok  ");
        assert_eq!(rows[2], "now │ true");

        // A name that says nothing tabular does not *open* as a table, but the key still
        // offers it: tab-separated columns in a `.txt` are as common as in a `.tsv`, and the
        // reader can see that the file is a table even where its name cannot.
        let mut v = table_viewer("notes.txt", "name\tage\nmb\t51\n");
        assert!(!v.reads_table(), "it does not open as one");
        assert!(v.as_table(), "but the key puts it in table mode");
        assert_eq!(v.mode, Mode::Table);
        assert_eq!(texts(&mut v, 40, 3)[2], "mb   │ 51 ");

        // A file of prose is not a table, and saying so is better than drawing one.
        let mut v = table_viewer("readme.txt", "This is a sentence.\nAnd another one.\n");
        assert!(!v.as_table());
        assert_eq!(v.mode, Mode::Text);
    }

    #[cfg(feature = "dbf")]
    #[test]
    fn a_dbase_table_opens_as_a_table_however_large_it_says_it_is() {
        // The same hand-built table the reader's own test uses.
        let bytes = crate::dbf::tests::dbase_bytes();
        let mut v = Viewer::new(
            Box::new(BytesSource::new(bytes)),
            VPath::local("/tmp/people.dbf"),
        );
        assert!(v.reads_table());
        assert!(v.as_table());
        let rows = texts(&mut v, 40, 5);
        assert_eq!(rows[0], "* │ NAME       │ BORN      ");
        assert_eq!(rows[2], "  │ mb         │ 1975-03-12");
        assert_eq!(rows[3], "* │ gone       │           ");
        let note = v.status().table.expect("a note");
        assert!(note.contains("dBase III"), "{note}");
        assert!(note.contains("3 × 2"), "{note}");
        // No delimiter was guessed, because a dBase table has none to guess.
        assert!(!note.contains('`'), "{note}");
    }

    #[cfg(feature = "dbf")]
    #[test]
    fn the_cell_to_edit_is_the_cursors_record_and_the_views_column() {
        let bytes = crate::dbf::tests::dbase_bytes();
        let mut v = Viewer::new(
            Box::new(BytesSource::new(bytes.clone())),
            VPath::local("/tmp/people.dbf"),
        );
        assert_eq!(v.dbf_here(), None, "not in table mode yet");
        assert!(v.as_table());
        let _ = texts(&mut v, 40, 6);
        // The view opens on the deletion flag's column, which is no field.
        let here = v.dbf_here().expect("a cell");
        assert_eq!((here.record, here.field, here.deleted), (0, None, false));
        v.scroll(1, 40, 6);
        v.scroll_h_column(true);
        v.scroll_h_column(true);
        let here = v.dbf_here().expect("a cell");
        assert_eq!((here.record, here.field, here.deleted), (1, Some(1), true));
        assert_eq!(v.dbf().and_then(|d| d.field(1)).map(|f| f.kind), Some('D'));

        // A record appended behind the viewer's back is there after a reload, with the
        // cursor on it and the window moved to show it.
        let mut longer = bytes.clone();
        longer.pop();
        longer.extend_from_slice(b" new       20261125\x1a");
        longer[4] = 4;
        v.dbf_reload(Box::new(BytesSource::new(longer)), Some(3));
        assert_eq!(v.table_rows(), 4);
        let here = v.dbf_here().expect("a cell");
        assert_eq!(
            (here.record, here.cells),
            (3, vec!["new".into(), "2026-11-25".into()])
        );
        // The view is still on the date's column, so that is where the row begins.
        let rows = texts(&mut v, 40, 6);
        assert_eq!(rows[5], "2026-11-25");

        // A table of text has no dBase header to give.
        let mut v = table_viewer("people.csv", "name,age\nmb,51\n");
        assert!(v.dbf().is_none());
        assert_eq!(v.dbf_here(), None);
    }

    #[test]
    fn a_table_too_large_to_read_whole_is_not_offered_the_mode() {
        let mut v = table_viewer("small.csv", "a,b\nx,y\n");
        assert!(v.reads_table());
        let huge = "a,b\n".to_string() + &"1,2\n".repeat((TABLE_LIMIT as usize / 4) + 1);
        let mut v = table_viewer("huge.csv", &huge);
        assert!(!v.reads_table(), "a file over the limit opens as text");
    }

    #[test]
    fn a_new_code_page_lays_the_markdown_out_again() {
        // "café" in Windows-1252: read as UTF-8 the é is not a letter.
        let mut v = Viewer::new(
            Box::new(BytesSource::new(b"# caf\xe9\n".to_vec())),
            VPath::local("/tmp/read.md"),
        );
        assert!(v.as_markdown());
        v.set_codepage(Codepage::Utf8);
        assert_ne!(texts(&mut v, 40, 1), vec!["café"]);
        v.set_codepage(Codepage::Cp1252);
        assert_eq!(
            texts(&mut v, 40, 1),
            vec!["café"],
            "F8 changed nothing on the screen"
        );
    }

    #[test]
    fn a_markdown_file_can_be_laid_out_and_scrolls_by_rendered_lines() {
        let mut v = markdown_viewer("# One\n\nbody\n\n## Two\n\n| a | b |\n|---|---|\n| 1 | 2 |\n");
        assert!(v.renders_markdown());
        assert!(v.as_markdown());
        assert_eq!(v.mode, Mode::Markdown);
        assert_eq!(v.status().mode.letter(), 'm');
        assert_eq!(texts(&mut v, 40, 2), vec!["One", "═══"]);

        // Scrolling moves by rendered lines, and comes back to exactly where it was. The
        // blank line between the heading and the body is a line like any other.
        v.scroll(2, 40, 2);
        assert_eq!(texts(&mut v, 40, 2), vec!["", "body"]);
        v.scroll(1, 40, 2);
        assert_eq!(texts(&mut v, 40, 1), vec!["body"]);
        v.scroll(-3, 40, 2);
        assert_eq!(texts(&mut v, 40, 2), vec!["One", "═══"]);

        // Past the start and past the end both stop rather than going blank.
        v.scroll(-50, 40, 2);
        assert_eq!(texts(&mut v, 40, 1), vec!["One"]);
        v.scroll(500, 40, 2);
        assert_eq!(
            texts(&mut v, 40, 1),
            vec!["└───┴───┘"],
            "the last line of the table is the last line of the document"
        );

        // `End` shows the last screenful, as it does in text mode.
        v.to_start();
        v.to_end(40, 3);
        let tail = texts(&mut v, 40, 3);
        assert!(tail.iter().any(|l| l.starts_with('└')), "{tail:?}");

        // `F2` out of it is the source, marks and all.
        v.to_start();
        v.toggle_wrap();
        assert_eq!(v.mode, Mode::Text);
        assert!(texts(&mut v, 40, 1)[0].starts_with("# One"));
    }

    #[test]
    fn only_a_markdown_file_small_enough_to_render_is_laid_out() {
        // The name decides, as it does for the syntax colouring.
        let mut v = viewer(b"# not markdown\n");
        assert!(!v.renders_markdown());
        assert!(!v.as_markdown(), "a .txt stays text");
        assert_eq!(v.mode, Mode::Text);

        // And so does the size: rendering reads the whole file, so there is a limit on it.
        let big = format!("# big\n\n{}\n", "x".repeat(MARKDOWN_LIMIT as usize + 1));
        let mut v = markdown_viewer(&big);
        assert!(!v.renders_markdown());
        assert!(!v.as_markdown());
    }

    #[test]
    fn searching_a_laid_out_document_finds_what_is_on_screen() {
        let mut v = markdown_viewer("| name | size |\n|---|---|\n| a | 1 |\n");
        assert!(v.as_markdown());
        // `size` is in a cell. In the source it sits between pipes; on screen it is a word,
        // and the hit has to be marked where the word is.
        v.search("size", SearchMode::Plain, false, false, &CancelToken::new())
            .expect("the search compiles");
        let row = v
            .rows(40, 10)
            .into_iter()
            .find(|r| r.text.contains("size"))
            .expect("the header is on screen");
        let (start, len) = row.hits.first().copied().expect("the hit is marked");
        let hit: String = row.text.chars().skip(start).take(len).collect();
        assert_eq!(hit, "size");
    }

    #[test]
    fn text_mode_shows_lines_and_scrolls_by_rows() {
        let mut v = viewer(b"one\ntwo\nthree\nfour\nfive\n");
        assert_eq!(texts(&mut v, 20, 3), vec!["one", "two", "three"]);
        v.scroll(2, 20, 3);
        assert_eq!(texts(&mut v, 20, 3), vec!["three", "four", "five"]);
        v.scroll(-1, 20, 3);
        assert_eq!(texts(&mut v, 20, 1), vec!["two"]);
        v.scroll(-10, 20, 3);
        assert_eq!(
            v.top, 0,
            "scrolling up past the start must stop at the start"
        );
    }

    #[test]
    fn end_shows_the_last_screenful_not_an_empty_screen() {
        let mut v = viewer(b"1\n2\n3\n4\n5\n6\n7\n8\n");
        v.to_end(20, 3);
        let rows = texts(&mut v, 20, 3);
        assert_eq!(rows.last().unwrap(), "8");
        assert_eq!(rows.len(), 3, "{rows:?}");
        v.to_start();
        assert_eq!(v.top, 0);
    }

    #[test]
    fn horizontal_scrolling_works_only_without_wrapping() {
        let mut v = viewer(b"abcdefghij\n");
        v.scroll_h(3);
        assert_eq!(texts(&mut v, 4, 1), vec!["defg"]);
        v.toggle_wrap(); // Off -> Char
        assert_eq!(v.wrap, Wrap::Char);
        assert_eq!(v.col, 0, "turning wrapping on resets the horizontal offset");
        v.scroll_h(3);
        assert_eq!(
            v.col, 0,
            "with wrapping there is nothing to scroll sideways"
        );
    }

    #[test]
    fn character_wrapping_splits_a_long_line() {
        let mut v = viewer(b"abcdefghij\nnext\n");
        v.wrap = Wrap::Char;
        assert_eq!(texts(&mut v, 4, 4), vec!["abcd", "efgh", "ij", "next"]);
        // Scrolling moves one *display* row, staying inside the long line.
        v.scroll(1, 4, 4);
        assert_eq!(texts(&mut v, 4, 1), vec!["efgh"]);
    }

    #[test]
    fn word_wrapping_does_not_break_words() {
        let mut v = viewer(b"the quick brown fox jumps\n");
        v.wrap = Wrap::Word;
        let rows = texts(&mut v, 10, 4);
        assert!(rows.iter().all(|r| r.len() <= 10), "{rows:?}");
        assert!(
            rows[0].ends_with("quick") || rows[0].ends_with("the"),
            "{rows:?}"
        );
        assert!(!rows.join("|").contains("qui|"), "a word was cut: {rows:?}");
    }

    #[test]
    fn tabs_line_up_on_tab_stops() {
        let mut v = viewer(b"a\tb\n");
        assert_eq!(texts(&mut v, 20, 1), vec!["a       b"]);
    }

    #[test]
    fn a_binary_file_opens_in_dump_mode() {
        let mut bytes = vec![0x7f, b'E', b'L', b'F'];
        bytes.extend(std::iter::repeat_n(0u8, 200));
        let mut v = viewer(&bytes);
        assert_eq!(v.mode, Mode::Dump, "a binary should not pretend to be text");
        let rows = v.rows(16, 2);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].text.chars().count() <= 16);
        assert!(
            rows[0].text.contains('.'),
            "control bytes should show as dots"
        );
    }

    #[test]
    fn hex_mode_shows_offsets_bytes_and_ascii() {
        let mut v = viewer(b"Hello, hex!");
        v.toggle_hex();
        assert_eq!(v.mode, Mode::Hex);
        let rows = v.rows(80, 2);
        assert!(
            rows[0].text.starts_with("00000000  48 65 6C 6C 6F"),
            "{}",
            rows[0].text
        );
        assert!(rows[0].text.contains("|Hello, hex!|"), "{}", rows[0].text);
        // F4 goes back to the mode we came from.
        v.toggle_hex();
        assert_eq!(v.mode, Mode::Text);
    }

    #[test]
    fn a_hex_row_never_overruns_the_window() {
        let mut v = viewer(&(0u8..=255).collect::<Vec<_>>());
        v.set_mode(Mode::Hex);
        for width in [30u16, 45, 60, 78, 100] {
            let rows = v.rows(width, 4);
            for row in &rows {
                assert!(
                    row.text.chars().count() <= width as usize,
                    "width {width} produced a {} column row: {}",
                    row.text.chars().count(),
                    row.text
                );
                assert!(
                    row.text.ends_with('|'),
                    "the printable gutter was cut: {}",
                    row.text
                );
            }
        }
        // Wide enough for the setting and it is honoured; too narrow and it drops a group
        // of eight at a time, with four as the floor for a window too narrow even for one.
        assert_eq!(v.hex_fit(100), 16);
        assert_eq!(v.hex_fit(60), 8);
        assert_eq!(v.hex_fit(30), 4);
        v.bytes_per_row = 40;
        assert_eq!(v.hex_fit(1000), 40);
        assert_eq!(v.hex_fit(hex_row_width(32)), 32);
        assert_eq!(v.hex_fit(hex_row_width(24) + 2), 24);
        v.bytes_per_row = 16;
        // Never more than the setting, however much room there is.
        v.set_bytes_per_row(-1, 200);
        assert_eq!(v.bytes_per_row, 8);
        assert_eq!(v.hex_fit(200), 8);
    }

    /// The arrows in hex mode set the row width; `Ctrl` plus the arrows nudges the dump off
    /// the grid so a structure that starts at an odd offset can be read in line.
    #[test]
    fn a_hex_dump_can_be_widened_and_nudged() {
        let mut v = viewer(&(0..=255u8).collect::<Vec<u8>>());
        v.set_mode(Mode::Hex);
        assert_eq!(v.bytes_per_row, 16);

        // One press, one block of eight — the group the dump already draws a gap between —
        // and the screen follows every press, which is what the steps are for.
        let wide = 1000;
        for want in [24, 32, 40, 48, 56, 64] {
            v.set_bytes_per_row(1, wide);
            assert_eq!(v.bytes_per_row, want);
            assert_eq!(v.hex_fit(wide), want, "the screen followed the setting");
        }
        v.set_bytes_per_row(1, wide);
        assert_eq!(v.bytes_per_row, 64, "it stops at the widest it draws");

        for want in [56, 48, 40, 32, 24, 16, 8] {
            v.set_bytes_per_row(-1, wide);
            assert_eq!(v.bytes_per_row, want);
        }
        v.set_bytes_per_row(-1, wide);
        assert_eq!(
            v.bytes_per_row, 8,
            "eight is the narrowest the arrows offer"
        );

        // And it never climbs past what the window can hold: a press that would need a
        // wider screen than there is leaves the width where it was.
        v.bytes_per_row = 16;
        let narrow = hex_row_width(16);
        v.set_bytes_per_row(1, narrow);
        assert_eq!(
            v.bytes_per_row, 16,
            "32 does not fit in this window, so the press changes nothing"
        );
        v.set_bytes_per_row(1, hex_row_width(32));
        assert_eq!(v.bytes_per_row, 24, "and it does when the room is there");

        for _ in 0..20 {
            v.set_bytes_per_row(1, wide);
        }
        assert_eq!(v.bytes_per_row, 64);

        // A jump snaps to the row width, which is what keeps the offsets round...
        v.bytes_per_row = 16;
        v.goto(33);
        assert_eq!(v.top, 32);
        // ...and a nudge does not, which is the whole point of it.
        v.shift(1);
        assert_eq!(v.top, 33);
        v.shift(1);
        assert_eq!(v.top, 34);
        v.shift(-4);
        assert_eq!(v.top, 30);
        // It stops at the ends rather than wrapping or going negative.
        v.shift(-1000);
        assert_eq!(v.top, 0);
        v.shift(-1);
        assert_eq!(v.top, 0);
        v.shift(100_000);
        assert_eq!(v.top, 256);
    }

    #[test]
    fn hex_rows_follow_the_bytes_per_row_setting() {
        let mut v = viewer(&[0u8; 64]);
        v.set_mode(Mode::Hex);
        assert_eq!(v.bytes_per_row, 16);
        v.set_bytes_per_row(1, 1000);
        assert_eq!(v.bytes_per_row, 24);
        for _ in 0..100 {
            v.set_bytes_per_row(-1, 1000);
        }
        assert_eq!(v.bytes_per_row, 8, "it stops at the narrowest it offers");
        v.scroll(1, 80, 4);
        assert_eq!(v.top, 8);
    }

    #[test]
    fn search_moves_to_the_hit_and_highlights_it() {
        let mut v = viewer(b"alpha\nbeta\ngamma beta\n");
        let found = v
            .search("beta", SearchMode::Plain, false, false, &CancelToken::new())
            .unwrap();
        assert!(found);
        assert_eq!(v.last_match.unwrap().offset, 6);
        let rows = v.rows(20, 2);
        assert_eq!(rows[0].text, "beta");
        assert_eq!(rows[0].hits, [(0, 4)]);

        // The next hit is on the following line, highlighted at its own column.
        assert!(v.find_again(false, &CancelToken::new()));
        let rows = v.rows(20, 1);
        assert_eq!(rows[0].text, "gamma beta");
        assert_eq!(rows[0].hits, [(6, 4)]);

        // And back.
        assert!(v.find_again(true, &CancelToken::new()));
        assert_eq!(v.last_match.unwrap().offset, 6);
        assert!(
            !v.find_again(true, &CancelToken::new()),
            "no hit before the first"
        );
    }

    #[test]
    fn a_missing_search_leaves_the_position_alone() {
        let mut v = viewer(b"alpha\nbeta\n");
        v.scroll(1, 20, 2);
        let before = v.top;
        let found = v
            .search("zeta", SearchMode::Plain, false, false, &CancelToken::new())
            .unwrap();
        assert!(!found);
        assert_eq!(v.top, before);
    }

    #[test]
    fn highlights_survive_horizontal_scrolling_and_wrapping() {
        let mut v = viewer(b"xxxxxxxxxxNEEDLExxxxx\n");
        v.search(
            "NEEDLE",
            SearchMode::Plain,
            false,
            false,
            &CancelToken::new(),
        )
        .unwrap();
        v.goto(0);
        v.scroll_h(8);
        let rows = v.rows(10, 1);
        assert_eq!(rows[0].hits, [(2, 6)], "{:?}", rows[0]);

        v.wrap = Wrap::Char;
        v.col = 0;
        let rows = v.rows(10, 3);
        // The needle starts exactly at the second segment, so the first has no hit.
        assert!(rows[0].hits.is_empty(), "{:?}", rows[0]);
        assert_eq!(rows[1].hits, [(0, 6)], "{:?}", rows[1]);
    }

    #[test]
    fn goto_percent_and_offset_are_remembered_for_undo() {
        let mut v = viewer(b"0123456789\nabcdefghij\n");
        v.jump(11);
        assert_eq!(v.top, 11);
        v.goto_percent(0);
        assert_eq!(v.top, 0);
        assert!(v.undo_jump());
        assert_eq!(v.top, 11, "undo should come back to the previous position");
        assert!(v.undo_jump());
        assert_eq!(v.top, 0);
        assert!(!v.undo_jump());
    }

    #[test]
    fn bookmarks_store_and_recall_positions() {
        let mut v = viewer(b"a\nb\nc\nd\n");
        v.scroll(2, 20, 2);
        assert!(v.set_bookmark(3));
        v.to_start();
        assert!(v.goto_bookmark(3));
        assert_eq!(v.top, 4);
        assert!(!v.goto_bookmark(7), "an unset bookmark does nothing");
        assert!(!v.set_bookmark(99));
        assert_eq!(v.status().bookmarks, [3]);
    }

    #[test]
    fn follow_mode_shows_what_was_appended() {
        let mut source = BytesSource::new(b"line 1\n".to_vec());
        source.append(b"line 2\n");
        let mut v = Viewer::new(Box::new(source), VPath::local("/tmp/log"));
        assert!(!v.follow);
        v.toggle_follow();
        assert!(v.follow_tick(20, 1) || v.top > 0);
        let rows = texts(&mut v, 20, 1);
        assert_eq!(rows, vec!["line 2"]);
        // Scrolled back while nothing was written, it stays where the reader put it.
        v.scroll(-1, 20, 1);
        let back = v.top;
        assert!(!v.follow_tick(20, 1));
        assert_eq!(v.top, back);
    }

    #[test]
    fn the_status_line_reports_mode_codepage_and_position() {
        let mut v = viewer(b"hello\nworld\n");
        let s = v.status();
        assert_eq!(s.mode, Mode::Text);
        assert_eq!(s.codepage, "UTF-8");
        assert_eq!((s.offset, s.len, s.percent), (0, 12, 0));
        v.to_end(20, 1);
        let s = v.status();
        assert!(s.percent > 0, "{s:?}");
        v.next_codepage();
        assert_eq!(v.status().codepage, "UTF-16LE");
    }

    #[test]
    fn the_chrome_flags_start_as_what_the_viewer_draws_today() {
        let v = viewer(b"hello\n");
        assert!(v.show_key_bar, "the key bar is drawn today");
        assert!(v.show_status_line, "so is the status line");
        assert!(
            !v.show_scrollbar,
            "the viewer has never drawn a scrollbar, so asking for one is opting in"
        );
    }

    #[test]
    fn each_chrome_toggle_moves_only_its_own_flag() {
        let mut v = viewer(b"hello\n");
        assert!(!v.toggle_key_bar(), "Ctrl+B hides the key bar");
        assert!(v.show_status_line, "and leaves the status line alone");
        assert!(!v.show_scrollbar);
        assert!(v.toggle_key_bar(), "and brings it back");

        assert!(
            !v.toggle_status_line(),
            "Ctrl+Shift+B hides the status line"
        );
        assert!(v.show_key_bar);
        assert!(v.toggle_status_line());

        assert!(v.toggle_scrollbar(), "Ctrl+S asks for the scrollbar");
        assert!(v.show_key_bar);
        assert!(v.show_status_line);
        assert!(!v.toggle_scrollbar());
    }

    #[test]
    fn hiding_the_chrome_changes_nothing_the_viewer_itself_renders() {
        // The viewer keeps the answer and draws none of it: the rows are the rows either way,
        // so wiring the keys cannot change what the content pane shows.
        let mut v = viewer(b"one\ntwo\nthree\n");
        let before = texts(&mut v, 20, 3);
        v.show_key_bar = false;
        v.show_status_line = false;
        v.show_scrollbar = true;
        assert_eq!(texts(&mut v, 20, 3), before);
        assert_eq!(v.status().mode, Mode::Text);
    }

    #[test]
    fn a_huge_file_is_opened_and_navigated_without_reading_it_all() {
        // 8 MB of lines: opening, End and a page up must all be cheap.
        let line = b"the quick brown fox jumps over the lazy dog\n";
        let mut bytes = Vec::with_capacity(8 * 1024 * 1024);
        while bytes.len() < 8 * 1024 * 1024 {
            bytes.extend_from_slice(line);
        }
        let total = bytes.len() as u64;
        let mut v = viewer(&bytes);
        assert_eq!(v.len(), total);
        v.to_end(80, 25);
        assert!(v.top > total - 80 * 25, "End did not land near the end");
        v.scroll(-25, 80, 25);
        let rows = texts(&mut v, 80, 25);
        assert_eq!(rows.len(), 25);
        assert!(rows[0].starts_with("the quick"));
        assert_eq!(v.status().percent, 99);
    }

    #[test]
    fn an_empty_file_renders_nothing_and_says_so() {
        let mut v = viewer(b"");
        assert!(v.is_empty());
        assert!(v.rows(20, 5).is_empty());
        assert_eq!(v.status().percent, 100);
    }

    /// A Windows executable over the parse limit is swept as native code, as an ELF that size
    /// is, rather than refused because it could not be read whole to look for .NET in it.
    #[test]
    fn a_windows_executable_over_the_parse_limit_is_swept_raw() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big.exe");
        let file = std::fs::File::create(&path).unwrap();
        use std::io::Write as _;
        (&file).write_all(b"MZ").unwrap();
        // Sparse: the size is what matters, not the bytes.
        file.set_len(disasm::MAX_PARSE as u64 + 1).unwrap();
        drop(file);
        let mut v = Viewer::new(
            Box::new(crate::source::FileSource::open(&path).unwrap()),
            VPath::local(&path),
        );
        match v.start_disasm() {
            Ok(Started::Instructions) => {
                assert_eq!(v.mode, Mode::Disasm);
                assert!(v.status().binary.unwrap_or_default().contains("raw"));
            }
            Ok(Started::Derived(producer)) => panic!("not {producer}"),
            // A host with no decoder of its own: the message says what is needed.
            Err(e) => assert!(e.to_string().contains("external tool"), "{e}"),
        }
    }

    #[test]
    fn a_real_executable_disassembles_in_the_viewer() {
        let path = std::env::current_exe().unwrap();
        let mut v = Viewer::new(
            Box::new(crate::source::FileSource::open(&path).unwrap()),
            VPath::local(&path),
        );
        // A native binary opens in dump mode; asking for disassembly analyses it first.
        assert_eq!(v.mode, Mode::Dump);
        match v.start_disasm() {
            Ok(Started::Instructions) => {}
            Ok(Started::Derived(producer)) => {
                panic!("a native binary should give instructions, not {producer}")
            }
            Err(e) => {
                // On a non-x86 runner this is objdump's job, and the message says so.
                assert!(e.to_string().contains("external tool"), "{e}");
                return;
            }
        }
        assert_eq!(v.mode, Mode::Disasm);
        // A debug build of this test is often over the parse limit; then the viewer sweeps raw
        // bytes instead of following sections, and says so.
        match v.binary.as_ref() {
            Some(binary) => {
                assert!(binary.format.native_support());
                assert!(
                    v.top > 0,
                    "disassembly should start at the code, not the header"
                );
            }
            None => assert!(
                v.status().binary.unwrap_or_default().contains("raw"),
                "a raw sweep must be announced"
            ),
        }

        let rows = v.rows(100, 10);
        assert!(!rows.is_empty());
        let code_rows: Vec<&Row> = rows.iter().filter(|r| r.kind == RowKind::Code).collect();
        assert!(code_rows.len() >= 5, "{rows:?}");
        assert!(
            code_rows[0].text.contains("  "),
            "a row is address, bytes and mnemonic: {:?}",
            code_rows[0].text
        );
        for row in &rows {
            assert!(
                unicode_width::UnicodeWidthStr::width(row.text.as_str()) <= 100,
                "row wider than the screen: {:?}",
                row.text
            );
        }
        // And in a narrow pane, where the symbol headings have to be clipped as well: a
        // mangled Rust name runs to a couple of hundred characters, and one row that
        // overflowed would push the frame off the screen.
        for row in v.rows(40, 10) {
            assert!(
                unicode_width::UnicodeWidthStr::width(row.text.as_str()) <= 40,
                "row wider than a narrow pane: {:?}",
                row.text
            );
        }

        // Scrolling moves by whole instructions, forwards and back to where it started.
        let start = v.top;
        v.scroll(3, 100, 10);
        assert!(v.top > start);
        v.scroll(-3, 100, 10);
        assert_eq!(
            v.top, start,
            "scrolling back must land on the same instruction"
        );

        assert_eq!(v.status().mode, Mode::Disasm);
        assert!(
            v.status().binary.is_some(),
            "the status must say what the file is"
        );
    }

    #[test]
    fn an_instruction_pattern_matches_the_way_a_reader_writes_it() {
        assert!(matches("call rax", "call"));
        assert!(matches("CALL rax", "call"));
        // The disassembler pads its operands; the pattern should not have to.
        assert!(matches("mov    eax, 1", "mov eax, 1"));
        assert!(!matches("mov eax, 1", "call"));
        // `*` stands for anything, so a register can be asked for without its source.
        assert!(matches("mov ebx, eax", "mov *, eax"));
        assert!(!matches("mov eax, ebx", "mov *, eax"));
        assert!(matches("jne 0x401000", "jne *"));
        assert!(matches("lock xchg eax, ebx", "*xchg*"));
        assert!(!matches("xor eax, eax", "*xchg*"));
        // A plain query is a substring: someone looking for `cmpsb` means the one with a
        // `repe` in front of it as well.
        assert!(matches("repe cmpsb", "cmpsb"));
        // The pieces have to come in the pattern's own order, though.
        assert!(!matches("mov eax, ebx", "ebx*mov"));
    }

    #[test]
    fn searching_the_disassembly_finds_an_instruction_not_its_letters() {
        // push rbp / mov rbp,rsp / xor eax,eax / nop*8 / call rax / ret
        let mut code = vec![0x55, 0x48, 0x89, 0xE5, 0x31, 0xC0];
        code.extend(std::iter::repeat_n(0x90u8, 8));
        code.extend_from_slice(&[0xFF, 0xD0, 0xC3]);
        let mut v = viewer(&code);
        if v.start_disasm().is_err() {
            return; // no x86 decoder on this target: the external-tool path is tested elsewhere
        }
        assert_eq!(v.mode, Mode::Disasm);
        let cancel = CancelToken::new();

        // The bytes `call` appear nowhere in the file, but the instruction does.
        assert!(
            v.search_instructions("call", false, &cancel),
            "no call found"
        );
        assert_eq!(v.last_match.unwrap().offset, 14);

        // From the top again, a pattern with a wildcard.
        v.clear_search();
        v.jump(0);
        assert!(v.search_instructions("mov *, rsp", false, &cancel));
        assert_eq!(v.last_match.unwrap().offset, 1);

        // Repeating the search walks forwards: the eight nops, one after another.
        v.clear_search();
        v.jump(0);
        assert!(v.search_instructions("nop", false, &cancel));
        let first = v.last_match.unwrap().offset;
        assert_eq!(first, 6);
        assert!(
            v.find_again(false, &cancel),
            "Shift+F7 must find the next nop"
        );
        assert_eq!(v.last_match.unwrap().offset, 7);
        // And backwards, back to the first one.
        assert!(v.find_again(true, &cancel));
        assert_eq!(v.last_match.unwrap().offset, 6);

        // Something that is not in the code at all leaves the search empty.
        v.clear_search();
        v.jump(0);
        assert!(!v.search_instructions("syscall", false, &cancel));
        assert!(!v.search_instructions("", false, &cancel));
    }

    #[test]
    fn disassembly_of_known_bytes_shows_addresses_and_mnemonics() {
        // Not a container: a raw code fragment is disassembled from offset 0.
        let mut v = viewer(&[0x55, 0x48, 0x89, 0xE5, 0x31, 0xC0, 0x5D, 0xC3]);
        v.mode = Mode::Disasm;
        let arch = v.disasm_arch();
        let rows = v.rows(80, 8);
        let joined = rows
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        // Whatever the architecture, a row starts with the address.
        assert!(joined.contains("0000000000000000"), "{joined}");
        // A fragment with no header is decoded for the machine it is being read on, so these
        // bytes are an x86 prologue on an x86 machine and four ARM words on an ARM one. The
        // mnemonics are only the first file's; what is asserted on the other is the shape.
        if arch == Arch::Aarch64 {
            assert!(joined.contains("55 48 89 E5"), "one word a row: {joined}");
        } else {
            assert!(joined.contains("push"), "{joined}");
            assert!(joined.contains("mov"), "{joined}");
            assert!(joined.contains("ret"), "{joined}");
            assert!(joined.contains("48 89 E5"), "{joined}");
        }
    }

    #[test]
    fn raw_bytes_are_decoded_with_an_architecture_we_have_a_decoder_for() {
        // On a host we cannot decode (an ARM Mac, say) raw bytes still disassemble, as x86-64,
        // and the status line calls that an assumption. Without this, `F5` on a code fragment
        // would do nothing at all on Apple Silicon.
        let v = viewer(&[0x90]);
        assert!(
            v.disasm_arch().disassemblable(),
            "the fallback architecture must have a decoder"
        );
        if !disasm::host_arch().disassemblable() {
            assert_eq!(v.disasm_arch(), Arch::X86_64);
        }
    }

    #[test]
    fn a_wasm_module_is_printed_as_its_text_format_rather_than_swept_as_x86() {
        let wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01, 0x60, 0x00, 0x01,
            0x7f, 0x03, 0x02, 0x01, 0x00, 0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, 0x2a, 0x0b,
        ];
        let mut v = viewer(wasm);
        assert_eq!(v.format(), crate::disasm::Format::Wasm);
        // `F5` on bytecode prints it, in process: the WAT text, as a view derived from the
        // file, never a sweep with the host's instruction set.
        let started = v.start_disasm().expect("a module prints");
        assert!(matches!(started, Started::Derived("WAT")), "{started:?}");
        let shown = texts(&mut v, 80, 10).join("\n");
        assert!(shown.contains("(module"), "{shown}");
        assert!(shown.contains("i32.const 42"), "{shown}");

        // A damaged one is refused with the parser's reason, and the viewer stays where it was.
        let mut v = viewer(&wasm[..20]);
        let before = v.mode;
        assert!(v.start_disasm().is_err());
        assert!(v.derived.is_none());
        assert_eq!(v.mode, before, "the mode must not change on failure");
    }

    #[test]
    fn asking_for_disassembly_of_a_text_file_is_refused_with_a_reason() {
        let mut v = viewer(b"#!/bin/sh\necho hi\n");
        let err = v.start_disasm().unwrap_err();
        assert!(err.to_string().contains("parse"), "{err}");
        assert_eq!(v.mode, Mode::Text, "the mode must not change on failure");
    }

    #[test]
    fn mode_cycling_keeps_the_position() {
        let mut v = viewer(b"0123456789\nabcdefghij\nABCDEFGHIJ\n");
        v.goto(11);
        v.set_mode(Mode::Hex);
        assert_eq!(v.top, 0, "hex snaps to the row boundary (16 bytes)");
        v.goto(16);
        v.set_mode(Mode::Dump);
        assert_eq!(v.top, 16);
        v.set_mode(Mode::Text);
        assert_eq!(v.top, 11, "text snaps back to the start of the line");
    }

    #[test]
    fn utf16_and_cp1252_files_are_decoded_in_the_viewer() {
        let mut utf16 = vec![0xFF, 0xFE];
        for c in "wide\n".chars() {
            utf16.push(c as u8);
            utf16.push(0);
        }
        let v = viewer(&utf16);
        assert_eq!(v.codepage, Codepage::Utf16Le);

        let mut v = viewer(b"caf\xe9\n");
        assert_eq!(v.codepage, Codepage::Cp1252);
        assert_eq!(texts(&mut v, 20, 1), vec!["café"]);
    }

    fn a_film() -> crate::media::Film {
        crate::media::Film {
            seconds: 120.0,
            codec: "H.264/AVC".into(),
            width: 1920,
            height: 1080,
        }
    }

    fn a_frame(shade: u8) -> crate::picture::Picture {
        crate::picture::Picture::from_rgba(2, 2, "PNG", vec![shade; 16]).expect("four pixels")
    }

    #[test]
    fn a_frame_of_a_film_is_shown_as_a_picture_and_stepped_by_tenths() {
        // The first bytes of an MP4, which is all the viewer looks at when it opens one.
        let mut bytes = b"\0\0\0\x18ftypisom\0\0\0\0isommp42".to_vec();
        bytes.extend_from_slice(&[0u8; 64]);
        let mut v = Viewer::new(
            Box::new(BytesSource::new(bytes)),
            VPath::local("film.mp4".to_string()),
        );
        assert!(v.may_be_film());
        assert_ne!(v.mode, Mode::Image, "nothing to draw until a frame arrives");
        assert_eq!(v.film_note(), None);
        assert_eq!(v.film_step(1), None, "and nothing to step through");

        // The frame at 10% arrives: the viewer turns to it and says where it is.
        let ask = v.film_ask();
        assert!(v.show_frame(ask, a_film(), 12.0, a_frame(10)));
        assert_eq!(v.mode, Mode::Image);
        assert_eq!(
            v.film_note().as_deref(),
            Some("00:12 / 02:00  H.264/AVC 1920×1080")
        );
        let (first, _) = v.picture_shared().expect("the frame is the picture");

        // Two steps before the first has answered are two tenths, not one.
        let (want, _) = v.film_step(1).unwrap();
        assert_eq!(want, 24.0);
        let (want, ask) = v.film_step(1).unwrap();
        assert_eq!(want, 36.0);
        assert!(v.show_frame(ask, a_film(), 36.0, a_frame(20)));
        let (second, _) = v.picture_shared().unwrap();
        assert_ne!(
            first, second,
            "a new frame is a new picture to whoever encoded the old"
        );
        assert_eq!(v.film.as_ref().unwrap().at, 36.0);

        // The ends.
        assert_eq!(v.film_end(true).unwrap().0, 119.0);
        assert_eq!(v.film_end(false).unwrap().0, 0.0);
    }

    #[test]
    fn a_frame_that_answers_an_old_question_is_dropped() {
        let mut v = Viewer::new(
            Box::new(BytesSource::new(
                b"\0\0\0\x18ftypisom\0\0\0\0isommp42".to_vec(),
            )),
            VPath::local("film.mp4".to_string()),
        );
        let old = v.film_ask();
        let new = v.film_ask();
        assert!(!v.show_frame(old, a_film(), 12.0, a_frame(1)));
        assert_eq!(v.film, None);
        assert!(v.show_frame(new, a_film(), 24.0, a_frame(2)));
        // `F4` goes on to the bytes, and a frame that arrives afterwards does not drag the
        // reader back to the picture.
        v.set_mode(Mode::Hex);
        let (_, ask) = v.film_step(1).unwrap();
        assert!(v.show_frame(ask, a_film(), 36.0, a_frame(3)));
        assert_eq!(v.mode, Mode::Hex);
        // The wheel still comes round to the frame.
        assert!(v.as_picture());
        assert_eq!(v.mode, Mode::Image);
    }

    #[test]
    fn playing_starts_from_the_frame_on_screen_and_again_from_the_start_at_the_end() {
        let mut v = Viewer::new(
            Box::new(BytesSource::new(
                b"\0\0\0\x18ftypisom\0\0\0\0isommp42".to_vec(),
            )),
            VPath::local("film.mp4".to_string()),
        );
        assert_eq!(v.film_play(true), None, "no frame yet, nothing to play");
        let ask = v.film_ask();
        v.show_frame(ask, a_film(), 12.0, a_frame(1));
        let (from, ask) = v.film_play(true).unwrap();
        assert_eq!(from, 12.0);
        assert!(v.film.as_ref().unwrap().playing);
        // Frames arrive under the one number and move the position on.
        assert!(v.show_frame(ask, a_film(), 12.5, a_frame(2)));
        assert!(v.show_frame(ask, a_film(), 119.5, a_frame(3)));
        // Pausing outdates the frames still on their way.
        let (_, _) = v.film_play(false).unwrap();
        assert!(!v.show_frame(ask, a_film(), 13.0, a_frame(4)));
        assert!(!v.film.as_ref().unwrap().playing);
        // At the end, playing starts over.
        assert_eq!(v.film_play(true).unwrap().0, 0.0);
    }
}
