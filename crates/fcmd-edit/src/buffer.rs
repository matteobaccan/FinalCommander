use std::path::Path;

use fcmd_view::Codepage;

/// Which line terminator the file uses. The editor keeps what it found: changing every line
/// ending of a file because someone fixed a typo is the kind of thing that ruins a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Eol {
    #[default]
    Lf,
    Crlf,
    Cr,
}

impl Eol {
    pub fn as_str(self) -> &'static str {
        match self {
            Eol::Lf => "LF",
            Eol::Crlf => "CRLF",
            Eol::Cr => "CR",
        }
    }

    pub fn bytes(self) -> &'static str {
        match self {
            Eol::Lf => "\n",
            Eol::Crlf => "\r\n",
            Eol::Cr => "\r",
        }
    }

    /// The dominant terminator in `text`; mixed files keep the majority and are reported.
    pub fn detect(text: &str) -> (Eol, bool) {
        let crlf = text.matches("\r\n").count();
        let cr = text.matches('\r').count() - crlf;
        let lf = text.matches('\n').count() - crlf;
        let mixed = [crlf, cr, lf].iter().filter(|n| **n > 0).count() > 1;
        if crlf == 0 && cr == 0 && lf == 0 {
            // A new or single-line file has nothing to preserve: use the platform's.
            let default = if cfg!(windows) { Eol::Crlf } else { Eol::Lf };
            return (default, false);
        }
        let eol = if crlf >= lf && crlf >= cr {
            Eol::Crlf
        } else if cr > lf {
            Eol::Cr
        } else {
            Eol::Lf
        };
        (eol, mixed)
    }
}

/// A position in the buffer: line index, and column in **characters** (not bytes, not display
/// columns — those conversions belong to the view).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Position {
    pub line: usize,
    pub col: usize,
}

impl Position {
    pub const fn new(line: usize, col: usize) -> Self {
        Position { line, col }
    }
}

/// A half-open range of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

impl Range {
    pub fn new(start: Position, end: Position) -> Self {
        if start <= end {
            Range { start, end }
        } else {
            Range {
                start: end,
                end: start,
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// One undoable step. Edits are stored as what to do to get *back*, which is all an undo stack
/// needs and makes redo the inverse of the inverse.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Edit {
    /// Put `text` back at `at` (undoing a delete).
    Insert { at: Position, text: String },
    /// Remove `range` (undoing an insert).
    Delete { range: Range, text: String },
    /// Write the file the way it was written before a conversion: `from` is what undo puts
    /// back and `to` what redo sets again. The text is not touched by either.
    Format { from: Format, to: Format },
}

/// How the text becomes bytes: everything a save needs besides the lines themselves.
///
/// Kept together because a conversion changes them together — a file sent to Windows-1252
/// loses its byte order mark in the same step — and undo has to give all of it back at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Format {
    pub eol: Eol,
    pub mixed_eol: bool,
    pub codepage: Codepage,
    pub bom: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    edits: Vec<Edit>,
    /// Where the cursor was before the change, so undo puts it back.
    cursor_before: Position,
    cursor_after: Position,
}

#[derive(Debug, thiserror::Error)]
pub enum BufferError {
    #[error("{path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("{path}: {size} bytes is over the {limit} byte editor limit")]
    TooBig { path: String, size: u64, limit: u64 },
    #[error("the buffer is read-only")]
    ReadOnly,
}

/// Files above this open read-only, rather than pulling a gigabyte into memory and pretending.
pub const MAX_OPEN: u64 = 256 * 1024 * 1024;

/// How many undo steps a buffer keeps unless it is told otherwise.
pub const UNDO_DEPTH: usize = 1000;

/// A text buffer: lines, the metadata needed to write them back unchanged, and undo history.
#[derive(Debug, Clone)]
pub struct Buffer {
    lines: Vec<String>,
    pub eol: Eol,
    pub mixed_eol: bool,
    pub codepage: Codepage,
    pub bom: bool,
    /// A file with no terminator on its last line keeps it that way.
    pub final_newline: bool,
    pub read_only: bool,
    modified: bool,
    undo: Vec<Group>,
    redo: Vec<Group>,
    /// Edits are grouped until this is taken; a burst of typing is one undo step.
    open_group: Option<Group>,
    /// The open group is a burst — keys of one kind, one after the other — and not a command
    /// in the middle of its edits. A burst stays open between keys, which is the whole point
    /// of it, so it is also what anything else has to close before recording under its own
    /// name: `Ctrl+Y` after a word was typed is two steps, not one.
    burst_open: bool,
    /// The burst's own key is being applied right now: only then do edits join it.
    burst_armed: bool,
    /// How many steps are kept. The oldest go first, so a file edited all day does not
    /// keep every key of the morning in memory (`editor.undo_depth`).
    undo_depth: usize,
    /// The lowest line changed since anybody last asked, or `usize::MAX` for none.
    ///
    /// Syntax highlighting remembers what it scanned, and a cache has to be told how far
    /// back to throw away. Every change goes through `insert_raw` or `delete_raw`, so that
    /// is where it is recorded — undo and redo included, since they go through them too.
    touched: usize,
}

impl Default for Buffer {
    fn default() -> Self {
        Buffer::from_text("")
    }
}

impl Buffer {
    pub fn from_text(text: &str) -> Buffer {
        let (eol, mixed_eol) = Eol::detect(text);
        let final_newline = text.ends_with('\n') || text.ends_with('\r');
        let lines = split_lines(text);
        Buffer {
            lines,
            eol,
            mixed_eol,
            codepage: Codepage::Utf8,
            bom: false,
            final_newline,
            read_only: false,
            modified: false,
            undo: Vec::new(),
            redo: Vec::new(),
            open_group: None,
            burst_open: false,
            burst_armed: false,
            undo_depth: UNDO_DEPTH,
            touched: usize::MAX,
        }
    }

    /// Read a file, keeping its encoding, its BOM and its line endings.
    pub fn open(path: &Path) -> Result<Buffer, BufferError> {
        Buffer::open_in(path, None)
    }

    /// Read a file in the code page given rather than the one it is taken for. A byte order
    /// mark is kept as one only when it is the mark of that page; otherwise its bytes are
    /// text like any other, which is what reading a file "as" a page means.
    pub fn open_in(path: &Path, page: Option<Codepage>) -> Result<Buffer, BufferError> {
        let meta = std::fs::metadata(path).map_err(|source| BufferError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let bytes = std::fs::read(path).map_err(|source| BufferError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let too_big = meta.len() > MAX_OPEN;

        let (codepage, bom_len) = match (page, fcmd_view::sniff_bom(&bytes)) {
            (Some(page), Some((cp, len))) if cp == page => (page, len),
            (Some(page), _) => (page, 0),
            (None, Some((cp, len))) => (cp, len),
            (None, None) => (fcmd_view::detect(&bytes[..bytes.len().min(4096)]), 0),
        };
        let text = codepage.decode(&bytes[bom_len..]);
        let mut buffer = Buffer::from_text(&text);
        buffer.codepage = codepage;
        buffer.bom = bom_len > 0;
        buffer.read_only = too_big || meta.permissions().readonly();
        Ok(buffer)
    }

    /// The whole buffer as text, with the original line endings and final-newline policy.
    pub fn to_text(&self) -> String {
        let mut out = String::with_capacity(self.lines.iter().map(|l| l.len() + 2).sum());
        for (i, line) in self.lines.iter().enumerate() {
            out.push_str(line);
            if i + 1 < self.lines.len() || self.final_newline {
                out.push_str(self.eol.bytes());
            }
        }
        out
    }

    /// Encode for writing: the BOM, if there was one, then the text in its codepage.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        if self.bom {
            match self.codepage {
                Codepage::Utf8 => out.extend_from_slice(&[0xEF, 0xBB, 0xBF]),
                Codepage::Utf16Le => out.extend_from_slice(&[0xFF, 0xFE]),
                Codepage::Utf16Be => out.extend_from_slice(&[0xFE, 0xFF]),
                _ => {}
            }
        }
        out.extend_from_slice(&self.codepage.encode(&self.to_text()));
        out
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.len() == 1 && self.lines[0].is_empty()
    }

    pub fn line(&self, index: usize) -> &str {
        self.lines.get(index).map(String::as_str).unwrap_or("")
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn line_chars(&self, index: usize) -> usize {
        self.line(index).chars().count()
    }

    /// Say that `line` and everything after it may have changed.
    pub fn touch(&mut self, line: usize) {
        self.touched = self.touched.min(line);
    }

    /// The lowest line changed since this was last called, and forget it.
    pub fn take_touched(&mut self) -> Option<usize> {
        let touched = std::mem::replace(&mut self.touched, usize::MAX);
        (touched != usize::MAX).then_some(touched)
    }

    pub fn modified(&self) -> bool {
        self.modified
    }

    pub fn mark_saved(&mut self) {
        self.modified = false;
    }

    /// The last position in the buffer.
    pub fn end(&self) -> Position {
        let line = self.lines.len() - 1;
        Position::new(line, self.line_chars(line))
    }

    /// Clamp a position onto real text.
    pub fn clamp(&self, position: Position) -> Position {
        let line = position.line.min(self.lines.len() - 1);
        Position::new(line, position.col.min(self.line_chars(line)))
    }

    pub fn text_in(&self, range: Range) -> String {
        let range = Range::new(self.clamp(range.start), self.clamp(range.end));
        if range.is_empty() {
            return String::new();
        }
        if range.start.line == range.end.line {
            return self
                .line(range.start.line)
                .chars()
                .skip(range.start.col)
                .take(range.end.col - range.start.col)
                .collect();
        }
        let mut out: String = self
            .line(range.start.line)
            .chars()
            .skip(range.start.col)
            .collect();
        for line in range.start.line + 1..range.end.line {
            out.push('\n');
            out.push_str(self.line(line));
        }
        out.push('\n');
        out.extend(self.line(range.end.line).chars().take(range.end.col));
        out
    }

    // ── editing ────────────────────────────────────────────────────────────────────────────

    /// Begin an undo group for a command made of several edits, or continue the one it
    /// already opened. A burst of typing left open is closed first: it is a step of its own.
    pub fn begin_group(&mut self, cursor: Position) {
        if self.burst_open && !self.burst_armed {
            self.close_group();
        }
        if self.open_group.is_none() {
            self.open_group = Some(Group {
                edits: Vec::new(),
                cursor_before: cursor,
                cursor_after: cursor,
            });
        }
    }

    /// Begin one key of a burst: a character typed, a `Backspace`, a `Del`. With `continues`
    /// the key joins the burst that is still open, so the whole run is undone at once, as
    /// FAR does; without it, or when something has closed the burst since, a new step
    /// starts here. Whether two keys belong together is the editor's to say — it knows what
    /// kind they are and where the cursor was; whether the burst is still there to be joined
    /// is known only here, because any edit recorded in between has closed it.
    pub fn begin_burst(&mut self, cursor: Position, continues: bool) {
        if !(continues && self.burst_open && self.open_group.is_some()) {
            self.close_group();
            self.open_group = Some(Group {
                edits: Vec::new(),
                cursor_before: cursor,
                cursor_after: cursor,
            });
        }
        self.burst_open = true;
        self.burst_armed = true;
    }

    /// The key of the burst is done; the burst stays open for the next one. The cursor is
    /// kept now because nobody will be asked for it when something else closes the burst.
    pub fn end_burst(&mut self, cursor: Position) {
        if let Some(group) = &mut self.open_group {
            group.cursor_after = cursor;
        }
        self.burst_armed = false;
    }

    /// Close the current undo group: the next edit starts a new one.
    pub fn end_group(&mut self, cursor: Position) {
        // A burst already knows where its last key left the cursor, and that is where redo
        // has to put it — not wherever the movement that closed it has gone since.
        if !self.burst_open {
            if let Some(group) = &mut self.open_group {
                group.cursor_after = cursor;
            }
        }
        self.close_group();
    }

    /// Push the open group onto the history as it stands.
    fn close_group(&mut self) {
        self.burst_open = false;
        self.burst_armed = false;
        if let Some(group) = self.open_group.take() {
            if group.edits.is_empty() {
                return;
            }
            self.undo.push(group);
            self.redo.clear();
            self.trim_history();
        }
    }

    /// Forget the oldest steps beyond the depth.
    fn trim_history(&mut self) {
        if self.undo.len() > self.undo_depth {
            let excess = self.undo.len() - self.undo_depth;
            self.undo.drain(..excess);
        }
    }

    /// How many steps `undo` can take back; at least one, since an editor that cannot undo
    /// the last key is not what anybody means by a small number here.
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.undo_depth = depth.max(1);
        self.trim_history();
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_depth
    }

    fn record(&mut self, edit: Edit, cursor: Position) {
        self.begin_group(cursor);
        if let Some(group) = &mut self.open_group {
            group.edits.push(edit);
        }
        self.modified = true;
    }

    /// Insert text at `at`, returning where the cursor ends up.
    pub fn insert(&mut self, at: Position, text: &str) -> Result<Position, BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        let at = self.clamp(at);
        let end = self.insert_raw(at, text);
        self.record(
            Edit::Delete {
                range: Range::new(at, end),
                text: text.to_string(),
            },
            at,
        );
        Ok(end)
    }

    fn insert_raw(&mut self, at: Position, text: &str) -> Position {
        self.touch(at.line);
        let line = self.lines[at.line].clone();
        let before: String = line.chars().take(at.col).collect();
        let after: String = line.chars().skip(at.col).collect();

        let pieces: Vec<&str> = text.split('\n').collect();
        if pieces.len() == 1 {
            self.lines[at.line] = format!("{before}{text}{after}");
            return Position::new(at.line, at.col + text.chars().count());
        }

        self.lines[at.line] = format!("{before}{}", pieces[0]);
        let mut insert_at = at.line + 1;
        for piece in &pieces[1..pieces.len() - 1] {
            self.lines.insert(insert_at, (*piece).to_string());
            insert_at += 1;
        }
        let last = pieces[pieces.len() - 1];
        self.lines.insert(insert_at, format!("{last}{after}"));
        Position::new(insert_at, last.chars().count())
    }

    /// Delete `range`, returning the text that was there.
    pub fn delete(&mut self, range: Range) -> Result<String, BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        let range = Range::new(self.clamp(range.start), self.clamp(range.end));
        if range.is_empty() {
            return Ok(String::new());
        }
        let text = self.text_in(range);
        self.delete_raw(range);
        self.record(
            Edit::Insert {
                at: range.start,
                text: text.clone(),
            },
            range.end,
        );
        Ok(text)
    }

    fn delete_raw(&mut self, range: Range) {
        self.touch(range.start.line);
        if range.start.line == range.end.line {
            let line = &self.lines[range.start.line];
            let kept: String = line
                .chars()
                .take(range.start.col)
                .chain(line.chars().skip(range.end.col))
                .collect();
            self.lines[range.start.line] = kept;
            return;
        }
        let head: String = self.lines[range.start.line]
            .chars()
            .take(range.start.col)
            .collect();
        let tail: String = self.lines[range.end.line]
            .chars()
            .skip(range.end.col)
            .collect();
        self.lines[range.start.line] = format!("{head}{tail}");
        self.lines.drain(range.start.line + 1..=range.end.line);
    }

    /// Undo one group. Returns where the cursor should go.
    pub fn undo(&mut self) -> Option<Position> {
        self.end_group(Position::default());
        let group = self.undo.pop()?;
        for edit in group.edits.iter().rev() {
            match edit {
                Edit::Insert { at, text } => {
                    self.insert_raw(*at, text);
                }
                Edit::Delete { range, .. } => self.delete_raw(*range),
                Edit::Format { from, .. } => self.put_format(*from),
            }
        }
        let cursor = group.cursor_before;
        self.redo.push(group);
        self.modified = true;
        Some(cursor)
    }

    /// Redo one group.
    pub fn redo(&mut self) -> Option<Position> {
        // Anything typed since the undo is a step of its own, and closing it empties the
        // redo list: what was undone no longer fits the text that is there now.
        self.close_group();
        let group = self.redo.pop()?;
        for edit in &group.edits {
            match edit {
                // The inverse of the inverse: a recorded "insert this back" is undone by
                // deleting it again.
                Edit::Insert { at, text } => {
                    let end = end_of(*at, text);
                    self.delete_raw(Range::new(*at, end));
                }
                Edit::Delete { range, text } => {
                    self.insert_raw(range.start, text);
                }
                Edit::Format { to, .. } => self.put_format(*to),
            }
        }
        let cursor = group.cursor_after;
        self.undo.push(group);
        self.modified = true;
        Some(cursor)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
            || self
                .open_group
                .as_ref()
                .is_some_and(|g| !g.edits.is_empty())
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    // ── conversions ────────────────────────────────────────────────────────────────────────

    /// How the buffer would be written right now.
    pub fn format(&self) -> Format {
        Format {
            eol: self.eol,
            mixed_eol: self.mixed_eol,
            codepage: self.codepage,
            bom: self.bom,
        }
    }

    fn put_format(&mut self, format: Format) {
        self.eol = format.eol;
        self.mixed_eol = format.mixed_eol;
        self.codepage = format.codepage;
        self.bom = format.bom;
    }

    /// Write the file another way from now on, as one undo step of its own.
    ///
    /// Nothing happens to the lines: the conversion is what the next save does with them.
    /// It still counts as a change — the bytes on disk will differ — so the buffer is
    /// modified and the step can be taken back like any other. `Ok(false)` when the file is
    /// already written that way.
    fn convert(&mut self, to: Format, cursor: Position) -> Result<bool, BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        let from = self.format();
        if from == to {
            return Ok(false);
        }
        // A step of its own, whatever was being typed before it and whatever comes after.
        self.end_group(cursor);
        self.put_format(to);
        self.record(Edit::Format { from, to }, cursor);
        self.end_group(cursor);
        Ok(true)
    }

    /// End every line with `eol` when the file is next written. A file with mixed endings
    /// stops being one: every line gets the same.
    pub fn convert_eol(&mut self, eol: Eol, cursor: Position) -> Result<bool, BufferError> {
        let to = Format {
            eol,
            mixed_eol: false,
            ..self.format()
        };
        self.convert(to, cursor)
    }

    /// Write a byte order mark, or stop writing one. Only the pages that have a mark can be
    /// given one — [`has_bom`] says which — and asking for it elsewhere changes nothing.
    pub fn convert_bom(&mut self, bom: bool, cursor: Position) -> Result<bool, BufferError> {
        let to = Format {
            bom: bom && has_bom(self.codepage),
            ..self.format()
        };
        self.convert(to, cursor)
    }

    /// Write the file in another code page. The text in memory is Unicode and stays as it
    /// is; whether `codepage` can hold all of it is the caller's to ask first
    /// ([`Codepage::can_encode`]), because what to do about a character that does not fit
    /// is a question for a person.
    ///
    /// The mark follows the page: UTF-16 gets one, since without it nothing but a guess
    /// tells the two byte orders apart; UTF-8 keeps whatever it had; a page with no mark
    /// loses it.
    pub fn convert_codepage(
        &mut self,
        codepage: Codepage,
        cursor: Position,
    ) -> Result<bool, BufferError> {
        let bom = match codepage {
            Codepage::Utf16Le | Codepage::Utf16Be => true,
            Codepage::Utf8 => self.bom,
            _ => false,
        };
        let to = Format {
            codepage,
            bom,
            ..self.format()
        };
        self.convert(to, cursor)
    }

    // ── line operations ────────────────────────────────────────────────────────────────────

    pub fn delete_line(&mut self, index: usize) -> Result<(), BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        if index >= self.lines.len() {
            return Ok(());
        }
        let range = if index + 1 < self.lines.len() {
            Range::new(Position::new(index, 0), Position::new(index + 1, 0))
        } else {
            Range::new(
                Position::new(index, 0),
                Position::new(index, self.line_chars(index)),
            )
        };
        self.delete(range)?;
        Ok(())
    }

    pub fn duplicate_line(&mut self, index: usize) -> Result<(), BufferError> {
        let text = format!("{}\n", self.line(index));
        self.insert(Position::new(index, 0), &text)?;
        Ok(())
    }

    /// Swap a line with the one above or below. Returns the line's new index.
    pub fn move_line(&mut self, index: usize, down: bool) -> Result<usize, BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        let other = if down {
            if index + 1 >= self.lines.len() {
                return Ok(index);
            }
            index + 1
        } else {
            if index == 0 {
                return Ok(index);
            }
            index - 1
        };
        self.begin_group(Position::new(index, 0));
        let text = self.line(index).to_string();
        self.delete_line(index)?;
        let target = other.min(self.lines.len());
        self.insert(Position::new(target, 0), &format!("{text}\n"))?;
        self.end_group(Position::new(target, 0));
        Ok(target)
    }

    #[allow(clippy::needless_range_loop)]
    pub fn indent(
        &mut self,
        lines: std::ops::Range<usize>,
        width: usize,
    ) -> Result<(), BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        let pad = " ".repeat(width);
        self.begin_group(Position::new(lines.start, 0));
        for line in lines {
            if line >= self.lines.len() || self.line(line).is_empty() {
                continue;
            }
            self.insert(Position::new(line, 0), &pad)?;
        }
        self.end_group(Position::new(0, 0));
        Ok(())
    }

    pub fn outdent(
        &mut self,
        lines: std::ops::Range<usize>,
        width: usize,
    ) -> Result<(), BufferError> {
        if self.read_only {
            return Err(BufferError::ReadOnly);
        }
        self.begin_group(Position::new(lines.start, 0));
        for line in lines {
            if line >= self.lines.len() {
                continue;
            }
            let spaces = self
                .line(line)
                .chars()
                .take(width)
                .take_while(|c| *c == ' ' || *c == '\t')
                .count();
            if spaces > 0 {
                self.delete(Range::new(
                    Position::new(line, 0),
                    Position::new(line, spaces),
                ))?;
            }
        }
        self.end_group(Position::new(0, 0));
        Ok(())
    }

    /// Replace the content of a line, as a single edit.
    pub fn set_line(&mut self, index: usize, text: &str) -> Result<(), BufferError> {
        let end = Position::new(index, self.line_chars(index));
        self.begin_group(Position::new(index, 0));
        self.delete(Range::new(Position::new(index, 0), end))?;
        self.insert(Position::new(index, 0), text)?;
        self.end_group(Position::new(index, text.chars().count()));
        Ok(())
    }
}

/// Split text into lines, treating `\r\n` as **one** terminator — splitting on either
/// character separately turns every CRLF file into twice as many lines, which is exactly the
/// bug the round-trip test caught.
fn split_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                lines.push(std::mem::take(&mut current));
            }
            '\n' => lines.push(std::mem::take(&mut current)),
            other => current.push(other),
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// Whether files in this code page can start with a byte order mark: the three Unicode
/// forms, and nothing else.
pub fn has_bom(codepage: Codepage) -> bool {
    matches!(
        codepage,
        Codepage::Utf8 | Codepage::Utf16Le | Codepage::Utf16Be
    )
}

/// Where inserting `text` at `at` ends.
fn end_of(at: Position, text: &str) -> Position {
    let pieces: Vec<&str> = text.split('\n').collect();
    if pieces.len() == 1 {
        Position::new(at.line, at.col + text.chars().count())
    } else {
        Position::new(
            at.line + pieces.len() - 1,
            pieces[pieces.len() - 1].chars().count(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converting_the_end_of_line_changes_what_is_written_and_not_the_lines() {
        let mut buffer = Buffer::from_text("a\nb\n");
        assert!(buffer.convert_eol(Eol::Crlf, Position::default()).unwrap());
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer.to_text(), "a\r\nb\r\n");
        assert!(buffer.modified(), "the bytes on disk will differ");
        assert!(buffer.convert_eol(Eol::Cr, Position::default()).unwrap());
        assert_eq!(buffer.to_text(), "a\rb\r");
        // Asking for what the file already has is not a change, and leaves no step behind.
        let mut same = Buffer::from_text("a\nb\n");
        assert!(!same.convert_eol(Eol::Lf, Position::default()).unwrap());
        assert!(!same.modified());
        assert!(!same.can_undo());
    }

    #[test]
    fn converting_a_file_with_mixed_endings_gives_every_line_the_same() {
        let mut buffer = Buffer::from_text("a\r\nb\nc\n");
        assert!(buffer.mixed_eol);
        // The majority already is LF, and it is still a conversion: the file changes.
        assert!(buffer.convert_eol(Eol::Lf, Position::default()).unwrap());
        assert!(!buffer.mixed_eol);
        assert!(buffer.modified());
        buffer.undo();
        assert!(buffer.mixed_eol, "undo says it is mixed again");
    }

    #[test]
    fn a_conversion_is_one_undo_step_apart_from_the_typing_around_it() {
        let mut buffer = Buffer::from_text("a\n");
        buffer.begin_burst(Position::default(), false);
        buffer.insert(Position::new(0, 1), "b").unwrap();
        buffer.end_burst(Position::new(0, 2));
        buffer.convert_eol(Eol::Crlf, Position::new(0, 2)).unwrap();
        buffer.begin_burst(Position::new(0, 2), true);
        buffer.insert(Position::new(0, 2), "c").unwrap();
        buffer.end_burst(Position::new(0, 3));

        buffer.undo();
        assert_eq!((buffer.line(0), buffer.eol), ("ab", Eol::Crlf));
        buffer.undo();
        assert_eq!((buffer.line(0), buffer.eol), ("ab", Eol::Lf));
        buffer.undo();
        assert_eq!(buffer.line(0), "a");
        buffer.redo();
        buffer.redo();
        assert_eq!((buffer.line(0), buffer.eol), ("ab", Eol::Crlf));
    }

    #[test]
    fn the_byte_order_mark_is_added_and_removed_only_where_there_is_one() {
        let mut buffer = Buffer::from_text("ciao\n");
        buffer.eol = Eol::Lf;
        assert!(buffer.convert_bom(true, Position::default()).unwrap());
        assert_eq!(buffer.to_bytes(), b"\xEF\xBB\xBFciao\n");
        assert!(buffer.convert_bom(false, Position::default()).unwrap());
        assert_eq!(buffer.to_bytes(), b"ciao\n");
        // Windows-1252 has no mark to write: nothing changes, and nothing is recorded.
        buffer.mark_saved();
        buffer.codepage = Codepage::Cp1252;
        assert!(!buffer.convert_bom(true, Position::default()).unwrap());
        assert!(!buffer.bom && !buffer.modified());
    }

    #[test]
    fn another_code_page_is_what_the_next_save_writes_and_the_mark_follows_it() {
        let mut buffer = Buffer::from_text("perch\u{e9}\n");
        buffer.eol = Eol::Lf;
        buffer.bom = true;
        assert!(buffer
            .convert_codepage(Codepage::Cp1252, Position::default())
            .unwrap());
        assert_eq!(buffer.to_bytes(), b"perch\xE9\n", "one byte, and no mark");
        assert!(buffer
            .convert_codepage(Codepage::Utf16Le, Position::default())
            .unwrap());
        assert_eq!(&buffer.to_bytes()[..4], b"\xFF\xFEp\0", "UTF-16 is marked");
        // Two steps back is the file as it was read: UTF-8 with its mark.
        buffer.undo();
        buffer.undo();
        assert_eq!(buffer.codepage, Codepage::Utf8);
        assert!(buffer.bom);
        assert_eq!(buffer.line(0), "perch\u{e9}", "the text never changed");
    }

    #[test]
    fn a_read_only_buffer_refuses_a_conversion() {
        let mut buffer = Buffer::from_text("a\n");
        buffer.read_only = true;
        assert!(matches!(
            buffer.convert_eol(Eol::Crlf, Position::default()),
            Err(BufferError::ReadOnly)
        ));
        assert!(!buffer.modified());
    }

    #[test]
    fn text_round_trips_with_its_line_endings() {
        for (text, eol) in [
            ("a\nb\n", Eol::Lf),
            ("a\r\nb\r\n", Eol::Crlf),
            ("a\rb\r", Eol::Cr),
        ] {
            let buffer = Buffer::from_text(text);
            assert_eq!(buffer.eol, eol, "{text:?}");
            assert_eq!(buffer.len(), 2, "{text:?}");
            assert_eq!(buffer.to_text(), text, "{text:?}");
        }
    }

    #[test]
    fn a_file_without_a_final_newline_keeps_it_that_way() {
        let buffer = Buffer::from_text("one\ntwo");
        assert!(!buffer.final_newline);
        assert_eq!(buffer.to_text(), "one\ntwo");
        let buffer = Buffer::from_text("one\ntwo\n");
        assert!(buffer.final_newline);
        assert_eq!(buffer.to_text(), "one\ntwo\n");
    }

    #[test]
    fn a_file_with_no_terminator_uses_the_platform_default() {
        let expected = if cfg!(windows) { Eol::Crlf } else { Eol::Lf };
        assert_eq!(Buffer::from_text("").eol, expected);
        assert_eq!(Buffer::from_text("one line").eol, expected);
    }

    #[test]
    fn mixed_line_endings_are_noticed_not_silently_unified() {
        let buffer = Buffer::from_text("a\r\nb\nc\n");
        assert!(buffer.mixed_eol);
        assert_eq!(buffer.eol, Eol::Lf, "the majority wins");
    }

    #[test]
    fn inserting_and_deleting_inside_a_line() {
        let mut buffer = Buffer::from_text("hello world\n");
        let end = buffer.insert(Position::new(0, 5), ",").unwrap();
        assert_eq!(end, Position::new(0, 6));
        assert_eq!(buffer.line(0), "hello, world");
        assert!(buffer.modified());

        let removed = buffer
            .delete(Range::new(Position::new(0, 5), Position::new(0, 7)))
            .unwrap();
        assert_eq!(removed, ", ");
        assert_eq!(buffer.line(0), "helloworld");
    }

    #[test]
    fn inserting_a_newline_splits_the_line() {
        let mut buffer = Buffer::from_text("hello world\n");
        let end = buffer.insert(Position::new(0, 5), "\n").unwrap();
        assert_eq!(end, Position::new(1, 0));
        assert_eq!(buffer.lines(), &["hello".to_string(), " world".to_string()]);
        assert_eq!(buffer.to_text(), "hello\n world\n");
    }

    #[test]
    fn inserting_several_lines_at_once() {
        let mut buffer = Buffer::from_text("ad\n");
        let end = buffer.insert(Position::new(0, 1), "b\nc").unwrap();
        assert_eq!(end, Position::new(1, 1));
        assert_eq!(buffer.to_text(), "ab\ncd\n");
    }

    #[test]
    fn deleting_across_lines_joins_them() {
        let mut buffer = Buffer::from_text("one\ntwo\nthree\n");
        let removed = buffer
            .delete(Range::new(Position::new(0, 1), Position::new(2, 2)))
            .unwrap();
        assert_eq!(removed, "ne\ntwo\nth");
        assert_eq!(buffer.to_text(), "oree\n");
    }

    #[test]
    fn text_in_a_range_reads_across_lines() {
        let buffer = Buffer::from_text("one\ntwo\nthree\n");
        assert_eq!(
            buffer.text_in(Range::new(Position::new(0, 1), Position::new(1, 2))),
            "ne\ntw"
        );
        assert_eq!(
            buffer.text_in(Range::new(Position::new(1, 0), Position::new(1, 3))),
            "two"
        );
        // A reversed range is the same range.
        assert_eq!(
            buffer.text_in(Range::new(Position::new(1, 3), Position::new(1, 0))),
            "two"
        );
    }

    #[test]
    fn undo_and_redo_walk_the_history_and_the_cursor() {
        let mut buffer = Buffer::from_text("hello\n");
        buffer.insert(Position::new(0, 5), " world").unwrap();
        buffer.end_group(Position::new(0, 11));
        assert_eq!(buffer.line(0), "hello world");

        let cursor = buffer.undo().expect("something to undo");
        assert_eq!(buffer.line(0), "hello");
        assert_eq!(cursor, Position::new(0, 5));

        let cursor = buffer.redo().expect("something to redo");
        assert_eq!(buffer.line(0), "hello world");
        assert_eq!(cursor, Position::new(0, 11));
        assert!(buffer.undo().is_some());
        assert!(buffer.undo().is_none(), "the history is exhausted");
    }

    #[test]
    fn a_typing_burst_is_one_undo_step() {
        let mut buffer = Buffer::from_text("");
        buffer.begin_group(Position::new(0, 0));
        for (i, c) in "hello".chars().enumerate() {
            buffer.insert(Position::new(0, i), &c.to_string()).unwrap();
        }
        buffer.end_group(Position::new(0, 5));
        assert_eq!(buffer.line(0), "hello");
        buffer.undo();
        assert_eq!(buffer.line(0), "", "the whole burst should go at once");
    }

    #[test]
    fn a_burst_stays_open_between_its_keys_and_closes_when_it_does_not_continue() {
        let mut buffer = Buffer::from_text("");
        for (i, c) in "ab".chars().enumerate() {
            buffer.begin_burst(Position::new(0, i), i > 0);
            buffer.insert(Position::new(0, i), &c.to_string()).unwrap();
            buffer.end_burst(Position::new(0, i + 1));
        }
        // A key that does not continue: a step of its own.
        buffer.begin_burst(Position::new(0, 2), false);
        buffer.insert(Position::new(0, 2), "c").unwrap();
        buffer.end_burst(Position::new(0, 3));
        assert_eq!(buffer.line(0), "abc");
        assert_eq!(buffer.undo(), Some(Position::new(0, 2)));
        assert_eq!(buffer.line(0), "ab");
        assert_eq!(buffer.undo(), Some(Position::new(0, 0)));
        assert_eq!(buffer.line(0), "");
        // Redo puts the cursor where the burst's last key left it.
        assert_eq!(buffer.redo(), Some(Position::new(0, 2)));
        assert_eq!(buffer.line(0), "ab");
    }

    #[test]
    fn an_edit_that_is_not_the_bursts_own_closes_the_burst() {
        let mut buffer = Buffer::from_text("x\ny\nz\n");
        buffer.begin_burst(Position::new(0, 1), false);
        buffer.insert(Position::new(0, 1), "a").unwrap();
        buffer.end_burst(Position::new(0, 2));
        // A command arrives while the burst is still open.
        buffer.delete_line(1).unwrap();
        buffer.end_group(Position::new(0, 2));
        assert_eq!(buffer.to_text(), "xa\nz\n");
        buffer.undo();
        assert_eq!(buffer.to_text(), "xa\ny\nz\n", "only the command went back");
        // And the burst cannot be joined again: it is history now.
        buffer.begin_burst(Position::new(0, 2), true);
        buffer.insert(Position::new(0, 2), "b").unwrap();
        buffer.end_burst(Position::new(0, 3));
        buffer.undo();
        assert_eq!(buffer.line(0), "xa");
    }

    #[test]
    fn the_history_keeps_only_as_many_steps_as_the_depth_allows() {
        let mut buffer = Buffer::from_text("");
        buffer.set_undo_depth(3);
        for i in 0..5 {
            buffer.insert(Position::new(0, i), "x").unwrap();
            buffer.end_group(Position::new(0, i + 1));
        }
        let mut steps = 0;
        while buffer.undo().is_some() {
            steps += 1;
        }
        assert_eq!(steps, 3);
        assert_eq!(
            buffer.line(0),
            "xx",
            "the two oldest steps are out of reach"
        );
        // Narrowing the depth drops what no longer fits; zero still leaves one step.
        buffer.insert(Position::new(0, 2), "y").unwrap();
        buffer.end_group(Position::new(0, 3));
        buffer.insert(Position::new(0, 3), "z").unwrap();
        buffer.end_group(Position::new(0, 4));
        buffer.set_undo_depth(0);
        assert_eq!(buffer.undo_depth(), 1);
        assert!(buffer.undo().is_some());
        assert!(buffer.undo().is_none());
    }

    #[test]
    fn undo_restores_a_multi_line_delete() {
        let mut buffer = Buffer::from_text("one\ntwo\nthree\n");
        buffer
            .delete(Range::new(Position::new(0, 0), Position::new(2, 0)))
            .unwrap();
        buffer.end_group(Position::new(0, 0));
        assert_eq!(buffer.to_text(), "three\n");
        buffer.undo();
        assert_eq!(buffer.to_text(), "one\ntwo\nthree\n");
    }

    #[test]
    fn line_operations() {
        let mut buffer = Buffer::from_text("one\ntwo\nthree\n");
        buffer.duplicate_line(1).unwrap();
        assert_eq!(buffer.to_text(), "one\ntwo\ntwo\nthree\n");
        buffer.delete_line(1).unwrap();
        assert_eq!(buffer.to_text(), "one\ntwo\nthree\n");
        let moved = buffer.move_line(0, true).unwrap();
        assert_eq!(moved, 1);
        assert_eq!(buffer.to_text(), "two\none\nthree\n");
        assert_eq!(buffer.move_line(0, false).unwrap(), 0, "the top line stays");
    }

    #[test]
    fn deleting_the_last_line_leaves_a_buffer_not_a_hole() {
        let mut buffer = Buffer::from_text("only\n");
        buffer.delete_line(0).unwrap();
        assert_eq!(buffer.len(), 1);
        assert!(buffer.is_empty());
    }

    #[test]
    fn indent_and_outdent_skip_empty_lines() {
        let mut buffer = Buffer::from_text("a\n\nb\n");
        buffer.indent(0..3, 2).unwrap();
        assert_eq!(buffer.to_text(), "  a\n\n  b\n");
        buffer.outdent(0..3, 2).unwrap();
        assert_eq!(buffer.to_text(), "a\n\nb\n");
        // Outdenting unindented text changes nothing.
        buffer.outdent(0..3, 2).unwrap();
        assert_eq!(buffer.to_text(), "a\n\nb\n");
    }

    #[test]
    fn a_read_only_buffer_refuses_every_edit() {
        let mut buffer = Buffer::from_text("locked\n");
        buffer.read_only = true;
        assert!(matches!(
            buffer.insert(Position::new(0, 0), "x"),
            Err(BufferError::ReadOnly)
        ));
        assert!(matches!(
            buffer.delete(Range::new(Position::new(0, 0), Position::new(0, 1))),
            Err(BufferError::ReadOnly)
        ));
        assert!(matches!(buffer.delete_line(0), Err(BufferError::ReadOnly)));
        assert_eq!(buffer.to_text(), "locked\n");
        assert!(!buffer.modified());
    }

    #[test]
    fn positions_are_clamped_onto_real_text() {
        let buffer = Buffer::from_text("ab\ncd\n");
        assert_eq!(buffer.clamp(Position::new(9, 9)), Position::new(1, 2));
        assert_eq!(buffer.clamp(Position::new(0, 5)), Position::new(0, 2));
        assert_eq!(buffer.end(), Position::new(1, 2));
    }

    #[test]
    fn unicode_columns_count_characters_not_bytes() {
        let mut buffer = Buffer::from_text("héllo wörld\n");
        assert_eq!(buffer.line_chars(0), 11);
        buffer.insert(Position::new(0, 1), "ü").unwrap();
        assert_eq!(buffer.line(0), "hüéllo wörld");
        let removed = buffer
            .delete(Range::new(Position::new(0, 1), Position::new(0, 3)))
            .unwrap();
        assert_eq!(removed, "üé");
    }
}
