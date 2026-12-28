//! Spreadsheets read as tables: `.xlsx` and `.ods`, a sheet at a time (SPEC 05 §1.11).
//!
//! Both are zips of XML, read with the zip and the XML of the documents next door. What comes
//! out is a grid of the cells as a person would see them in the program that wrote them —
//! a date as a date, a shared string as its text, a percentage with its sign — for table
//! mode to lay out, sort and filter like a CSV. Formulas are not worked out: the value the
//! program saved with them is what is shown, which is what it showed too.
//!
//! An `.ods` keeps the text of each cell as it is displayed, so that is read as it is. An
//! `.xlsx` keeps the value and a style number, and the few formats that change what a value
//! reads as — dates and times, percentages — are applied here; every other number is written
//! the way Excel's *General* writes it, fifteen digits at most.
//!
//! A sheet can say it has a million empty rows (ODS repeats them to the end of the sheet), so
//! empty runs are counted and written only when something comes after them. A sheet is read
//! a page of [`ROWS`] rows at a time, up to [`COLS`] columns: its XML is walked a piece at a
//! time from the start, the rows before the page passed over and the walk stopped at the first
//! row after it, so a workbook of any size opens on its first rows and only one page is ever
//! held (issue #113: a sheet of more than the documents' sixteen megabytes of XML used to
//! fail whole, and the viewer fell back to the zip's bytes).

use std::collections::HashMap;

use super::{attr, attr_number, unescape, DocumentError, Tok, Xml, Zip};

/// The rows of one page of a sheet, and the most columns a sheet is read to.
pub const ROWS: usize = super::SHEET_ROWS;
pub const COLS: usize = 1024;

/// One sheet of a workbook.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sheet {
    /// The names of every sheet of the workbook, in its order.
    pub names: Vec<String>,
    /// Which of them this is.
    pub index: usize,
    /// `XLSX` or `ODS`.
    pub format: &'static str,
    /// The cells, row by row; the rows end at their last cell with something in it.
    pub rows: Vec<Vec<String>>,
    /// The sheet had more than [`COLS`] columns, or more XML than [`SHEET_XML`].
    pub cut: bool,
    /// Which page of rows this is, from zero: rows `page * ROWS` on.
    pub page: usize,
    /// There are rows after this page.
    pub more: bool,
    /// How many rows the sheet says it has, when it says (an `.xlsx`'s `<dimension>`).
    pub total: Option<usize>,
}

/// How much of a worksheet's XML is walked at most: a million rows of a dozen columns is
/// well under it, and what goes past it is a zip bomb rather than a sheet.
pub const SHEET_XML: u64 = 4 << 30;

/// The allowance for the rest of a workbook — the shared strings above all, which have to be
/// held whole because any cell may point at any of them.
const PARTS: usize = 128 << 20;

/// Does this name say "a workbook"?
pub(super) fn is_sheet(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [".xlsx", ".xlsm", ".xltx", ".xltm", ".ods", ".ots"]
        .iter()
        .any(|ext| name.ends_with(ext))
}

/// Sheet `index` of the workbook, or the last one when there are fewer.
pub(super) fn read(zip: &mut Zip, index: usize, page: usize) -> Result<Sheet, DocumentError> {
    zip.left = PARTS;
    if zip.has("xl/workbook.xml") {
        xlsx(zip, index, page)
    } else if zip.has("content.xml") {
        ods(zip, index, page)
    } else {
        Err(DocumentError::Unreadable)
    }
}

/// The rows of one page being gathered, with the empty runs held back until something
/// follows them.
#[derive(Debug)]
struct Grid {
    rows: Vec<Vec<String>>,
    cut: bool,
    /// The first row of the page, and how many rows a page has.
    start: usize,
    size: usize,
    /// A cell was seen past the end of the page.
    more: bool,
}

impl Grid {
    fn page(page: usize, size: usize) -> Grid {
        Grid {
            rows: Vec::new(),
            cut: false,
            start: page.saturating_mul(size),
            size,
            more: false,
        }
    }

    /// Is row `row` on this page? A cell of a row before it is not worth working out.
    fn wants(&self, row: usize) -> bool {
        row >= self.start && row - self.start < self.size
    }

    /// Put cell `col` of row `row` (both from zero) in place.
    fn set(&mut self, row: usize, col: usize, value: String) {
        if value.is_empty() || row < self.start {
            return;
        }
        if row - self.start >= self.size {
            self.more = true;
            return;
        }
        if col >= COLS {
            self.cut = true;
            return;
        }
        let row = row - self.start;
        if self.rows.len() <= row {
            self.rows.resize(row + 1, Vec::new());
        }
        let cells = &mut self.rows[row];
        if cells.len() <= col {
            cells.resize(col + 1, String::new());
        }
        cells[col] = value;
    }

    fn finish(mut self) -> Grid {
        // Rows that are empty at the end are nothing anybody wrote.
        while self.rows.last().is_some_and(Vec::is_empty) {
            self.rows.pop();
        }
        self
    }
}

// ── Excel ──────────────────────────────────────────────────────────────────────────────────

fn xlsx(zip: &mut Zip, index: usize, page: usize) -> Result<Sheet, DocumentError> {
    let workbook = zip.text("xl/workbook.xml")?.unwrap_or_default();
    let rels = zip.extra("xl/_rels/workbook.xml.rels")?;
    let mut targets: HashMap<String, String> = HashMap::new();
    for tok in Xml::new(&rels) {
        if let Tok::Open { name, attrs, .. } = tok {
            if local(name) == "Relationship" {
                if let (Some(id), Some(target)) = (attr(attrs, "Id"), attr(attrs, "Target")) {
                    targets.insert(id, target);
                }
            }
        }
    }
    let mut sheets: Vec<(String, String)> = Vec::new();
    let mut date1904 = false;
    for tok in Xml::new(&workbook) {
        if let Tok::Open { name, attrs, .. } = tok {
            match local(name) {
                "sheet" => {
                    let title = attr(attrs, "name").unwrap_or_default();
                    let id = attr(attrs, "r:id").unwrap_or_default();
                    if let Some(target) = targets.get(&id) {
                        let path = match target.strip_prefix('/') {
                            Some(absolute) => absolute.to_string(),
                            None => format!("xl/{target}"),
                        };
                        sheets.push((title, path));
                    }
                }
                "workbookPr" => {
                    date1904 = attr(attrs, "date1904").is_some_and(|v| v == "1" || v == "true")
                }
                _ => {}
            }
        }
    }
    if sheets.is_empty() {
        return Err(DocumentError::Unreadable);
    }
    let index = index.min(sheets.len() - 1);
    let strings = shared_strings(&zip.extra("xl/sharedStrings.xml")?);
    let styles = Styles::read(&zip.extra("xl/styles.xml")?);
    let mut pieces = zip
        .pieces(&sheets[index].1, SHEET_XML)?
        .ok_or(DocumentError::Unreadable)?;
    let (grid, total) = xlsx_cells(
        &mut pieces,
        &strings,
        &styles,
        date1904,
        Grid::page(page, ROWS),
    );
    Ok(Sheet {
        names: sheets.into_iter().map(|(name, _)| name).collect(),
        index,
        format: "XLSX",
        rows: grid.rows,
        cut: grid.cut || pieces.cut,
        page,
        more: grid.more,
        total,
    })
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// The shared strings, each the text of all its runs; the phonetic guides of a Japanese
/// workbook are not its text and are passed over.
fn shared_strings(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    let mut in_text = false;
    let mut phonetic = 0usize;
    for tok in Xml::new(xml) {
        match tok {
            Tok::Open { name, empty, .. } => match local(name) {
                "si" if !empty => current = Some(String::new()),
                "si" => out.push(String::new()),
                "rPh" if !empty => phonetic += 1,
                "t" if !empty => in_text = true,
                _ => {}
            },
            Tok::Close(name) => match local(name) {
                "si" => out.push(current.take().unwrap_or_default()),
                "rPh" => phonetic = phonetic.saturating_sub(1),
                "t" => in_text = false,
                _ => {}
            },
            Tok::Text(t) if in_text && phonetic == 0 => {
                if let Some(c) = current.as_mut() {
                    c.push_str(&unescape(t));
                }
            }
            Tok::Raw(t) if in_text && phonetic == 0 => {
                if let Some(c) = current.as_mut() {
                    c.push_str(t);
                }
            }
            _ => {}
        }
    }
    out
}

/// What a style does to a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Plain,
    Date,
    Time,
    DateTime,
    Percent,
}

/// The cell styles of a workbook, each with what it does to a number.
#[derive(Debug, Default)]
struct Styles {
    looks: Vec<Look>,
}

impl Styles {
    fn read(xml: &str) -> Styles {
        let mut codes: HashMap<usize, String> = HashMap::new();
        let mut looks = Vec::new();
        let mut in_xfs = false;
        for tok in Xml::new(xml) {
            match tok {
                Tok::Open { name, attrs, empty } => match local(name) {
                    "numFmt" => {
                        if let (Some(id), Some(code)) =
                            (attr_number(attrs, "numFmtId"), attr(attrs, "formatCode"))
                        {
                            codes.insert(id, code);
                        }
                    }
                    "cellXfs" if !empty => in_xfs = true,
                    "xf" if in_xfs => {
                        let id = attr_number(attrs, "numFmtId").unwrap_or(0);
                        looks.push(look_of(id, codes.get(&id).map(String::as_str)));
                    }
                    _ => {}
                },
                Tok::Close(name) if local(name) == "cellXfs" => in_xfs = false,
                _ => {}
            }
        }
        Styles { looks }
    }

    fn look(&self, style: usize) -> Look {
        self.looks.get(style).copied().unwrap_or(Look::Plain)
    }
}

/// What a number format makes of a number: the built-in ones by number, a workbook's own by
/// the letters of its code outside quotes, brackets and escapes.
fn look_of(id: usize, code: Option<&str>) -> Look {
    match id {
        14..=17 | 27..=36 | 50..=58 => return Look::Date,
        18..=21 | 45..=47 => return Look::Time,
        22 => return Look::DateTime,
        9 | 10 => return Look::Percent,
        _ => {}
    }
    let Some(code) = code else {
        return Look::Plain;
    };
    // The first section is the one for a positive number, which is what decides.
    let mut letters = String::new();
    let mut chars = code.chars();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => {}
            '\\' => {
                chars.next();
            }
            '[' => {
                // `[h]` is elapsed hours, a time; `[Red]` and `[$-410]` are not letters.
                let inside: String = chars.by_ref().take_while(|c| *c != ']').collect();
                if matches!(
                    inside.to_ascii_lowercase().as_str(),
                    "h" | "hh" | "m" | "mm" | "s" | "ss"
                ) {
                    letters.push('h');
                }
            }
            ';' => break,
            c => letters.push(c.to_ascii_lowercase()),
        }
    }
    let date = letters.contains('y') || letters.contains('d');
    let time = letters.contains('h') || letters.contains('s');
    match (date, time) {
        (true, true) => Look::DateTime,
        (true, false) => Look::Date,
        (false, true) => Look::Time,
        _ if letters.contains('%') => Look::Percent,
        _ => Look::Plain,
    }
}

/// The cells of one page of a worksheet, and how many rows it says it has.
fn xlsx_cells(
    pieces: &mut dyn Iterator<Item = String>,
    strings: &[String],
    styles: &Styles,
    date1904: bool,
    mut grid: Grid,
) -> (Grid, Option<usize>) {
    let mut total = None;
    let mut row = 0usize;
    let mut next_col = 0usize;
    // The cell being read: where, its type, its style, and what is in it.
    let mut cell: Option<(usize, String, usize)> = None;
    let mut value = String::new();
    let mut inline = String::new();
    let mut in_value = false;
    let mut in_inline = false;
    'pieces: for xml in pieces {
        for tok in Xml::new(&xml) {
            match tok {
                Tok::Open { name, attrs, empty } => match local(name) {
                    // `A1:F120000`: the last row is the sheet's height.
                    "dimension" => {
                        total = attr(attrs, "ref")
                            .and_then(|r| r.rsplit(':').next().map(str::to_string))
                            .and_then(|corner| {
                                corner
                                    .trim_start_matches(|c: char| c.is_ascii_alphabetic())
                                    .parse::<usize>()
                                    .ok()
                            });
                    }
                    "row" => {
                        row = attr_number(attrs, "r")
                            .map(|r| r.saturating_sub(1))
                            .unwrap_or(row);
                        next_col = 0;
                        if empty {
                            row += 1;
                        }
                    }
                    "c" => {
                        let col = attr(attrs, "r")
                            .and_then(|r| column_of(&r))
                            .unwrap_or(next_col);
                        next_col = col + 1;
                        let kind = attr(attrs, "t").unwrap_or_default();
                        let style = attr_number(attrs, "s").unwrap_or(0);
                        // A cell of a row before the page is passed over unread.
                        if !empty && grid.wants(row) {
                            cell = Some((col, kind, style));
                            value.clear();
                            inline.clear();
                        } else if !grid.wants(row) && row >= grid.start {
                            grid.more = true;
                        }
                    }
                    "v" if !empty => in_value = true,
                    "is" if !empty => in_inline = true,
                    _ => {}
                },
                Tok::Close(name) => match local(name) {
                    "v" => in_value = false,
                    "is" => in_inline = false,
                    "c" => {
                        if let Some((col, kind, style)) = cell.take() {
                            let shown = match kind.as_str() {
                                "s" => value
                                    .trim()
                                    .parse::<usize>()
                                    .ok()
                                    .and_then(|i| strings.get(i).cloned())
                                    .unwrap_or_default(),
                                "inlineStr" => inline.clone(),
                                "b" => match value.trim() {
                                    "1" => "TRUE".into(),
                                    _ => "FALSE".into(),
                                },
                                "str" | "e" => value.clone(),
                                _ => number(&value, styles.look(style), date1904),
                            };
                            grid.set(row, col, shown);
                        }
                    }
                    "row" => row += 1,
                    _ => {}
                },
                Tok::Text(t) => {
                    if in_value {
                        value.push_str(&unescape(t));
                    } else if in_inline {
                        inline.push_str(&unescape(t));
                    }
                }
                Tok::Raw(t) => {
                    if in_value {
                        value.push_str(t);
                    } else if in_inline {
                        inline.push_str(t);
                    }
                }
            }
            if grid.more {
                break 'pieces;
            }
        }
    }
    (grid.finish(), total)
}

/// `B12` → column 1 (from zero).
fn column_of(reference: &str) -> Option<usize> {
    let letters: String = reference
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    let mut col = 0usize;
    for c in letters.chars() {
        col = col * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1);
    }
    Some(col - 1)
}

/// A number as the cell shows it.
fn number(raw: &str, look: Look, date1904: bool) -> String {
    let raw = raw.trim();
    let Ok(n) = raw.parse::<f64>() else {
        return raw.to_string();
    };
    match look {
        Look::Plain => general(n),
        Look::Percent => format!("{}%", general(n * 100.0)),
        Look::Date | Look::Time | Look::DateTime => {
            serial_date(n, look, date1904).unwrap_or_else(|| general(n))
        }
    }
}

/// Excel's *General*: an integer as one, anything else to fifteen significant digits with
/// the zeros at the end taken off — so `0.1 + 0.2` reads `0.3`, as it does in the program.
fn general(n: f64) -> String {
    if !n.is_finite() {
        return n.to_string();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    let digits = 15i32 - 1 - n.abs().log10().floor() as i32;
    if !(0..=30).contains(&digits) {
        return format!("{n:e}");
    }
    let text = format!("{n:.*}", digits as usize);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_string()
}

/// A serial date — days since the last day of 1899, with Lotus's 29 February 1900 counted —
/// as `2026-12-15`, `10:30:00` or both.
fn serial_date(n: f64, look: Look, date1904: bool) -> Option<String> {
    if !(0.0..2_958_466.0).contains(&n) {
        return None;
    }
    let mut days = n.floor() as i64;
    let seconds = ((n - n.floor()) * 86_400.0).round() as i64;
    let (days_extra, seconds) = (seconds / 86_400, seconds % 86_400);
    days += days_extra;
    // To days since 1970-01-01.
    let since_1970 = if date1904 {
        days - 24_107
    } else if days >= 61 {
        days - 25_569
    } else {
        // Before the day that never was, the count is one less.
        days - 25_568
    };
    let date = civil(since_1970);
    let time = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    );
    Some(match look {
        Look::Time if days == 0 => time,
        Look::Date => date,
        _ => format!("{date} {time}"),
    })
}

/// Days since 1970-01-01 as a civil date (Howard Hinnant's algorithm).
fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

// ── OpenDocument ───────────────────────────────────────────────────────────────────────────

fn ods(zip: &mut Zip, index: usize, page: usize) -> Result<Sheet, DocumentError> {
    // The names first, so the index can be held to the sheets there are: one walk through
    // the whole content for them, and one more for the cells.
    let mut spreadsheet = false;
    let mut names: Vec<String> = Vec::new();
    for xml in zip
        .pieces("content.xml", SHEET_XML)?
        .ok_or(DocumentError::Unreadable)?
    {
        for tok in Xml::new(&xml) {
            if let Tok::Open { name, attrs, .. } = tok {
                match name {
                    "office:spreadsheet" => spreadsheet = true,
                    "table:table" => names.push(attr(attrs, "table:name").unwrap_or_default()),
                    _ => {}
                }
            }
        }
    }
    if !spreadsheet || names.is_empty() {
        return Err(DocumentError::Unreadable);
    }
    let index = index.min(names.len() - 1);
    let mut pieces = zip
        .pieces("content.xml", SHEET_XML)?
        .ok_or(DocumentError::Unreadable)?;
    let grid = ods_cells(&mut pieces, index, Grid::page(page, ROWS));
    Ok(Sheet {
        names,
        index,
        format: "ODS",
        rows: grid.rows,
        cut: grid.cut || pieces.cut,
        page,
        more: grid.more,
        total: None,
    })
}

/// The cells of table `index` of an ODS content part. A repeated row or cell is written as
/// many times as it says only when it has something in it; an empty run is counted, and it
/// moves what follows it along without writing anything.
fn ods_cells(pieces: &mut dyn Iterator<Item = String>, index: usize, mut grid: Grid) -> Grid {
    let mut tables = 0usize;
    let mut inside = false;
    let mut depth = 0usize;
    let mut row = 0usize;
    let mut row_repeat = 1usize;
    let mut col = 0usize;
    // The cell being read: its repeat count and its text so far.
    let mut cell: Option<(usize, String)> = None;
    let mut paras = 0usize;
    // The row being read, so a repeated row can be copied.
    let mut cells: Vec<(usize, String)> = Vec::new();
    'pieces: for xml in pieces {
        for tok in Xml::new(&xml) {
            match tok {
                Tok::Open { name, attrs, empty } => {
                    if name == "table:table" && !empty {
                        if tables == index {
                            inside = true;
                        }
                        tables += 1;
                        if inside {
                            depth += 1;
                        }
                        continue;
                    }
                    if !inside {
                        continue;
                    }
                    match name {
                        // A table inside a cell is a drawing's, not the sheet's.
                        "table:table" => depth += 1,
                        "table:table-row" if depth == 1 => {
                            row_repeat = attr_number(attrs, "table:number-rows-repeated")
                                .unwrap_or(1)
                                .max(1);
                            col = 0;
                            cells.clear();
                            if empty {
                                row = row.saturating_add(row_repeat);
                            }
                        }
                        "table:table-cell" | "table:covered-table-cell" if depth == 1 => {
                            let repeat = attr_number(attrs, "table:number-columns-repeated")
                                .unwrap_or(1)
                                .max(1);
                            if empty {
                                col = col.saturating_add(repeat);
                            } else {
                                cell = Some((repeat, String::new()));
                                paras = 0;
                            }
                        }
                        "text:p" if depth == 1 && cell.is_some() && !empty => {
                            if let Some((_, text)) = cell.as_mut() {
                                if paras > 0 {
                                    text.push(' ');
                                }
                            }
                            paras += 1;
                        }
                        "text:s" if depth == 1 => {
                            if let Some((_, text)) = cell.as_mut() {
                                let n = attr_number(attrs, "text:c").unwrap_or(1).clamp(1, 16);
                                text.push_str(&" ".repeat(n));
                            }
                        }
                        "text:tab" if depth == 1 => {
                            if let Some((_, text)) = cell.as_mut() {
                                text.push(' ');
                            }
                        }
                        "text:line-break" if depth == 1 => {
                            if let Some((_, text)) = cell.as_mut() {
                                text.push(' ');
                            }
                        }
                        // A comment on a cell is not what the cell shows: while one is open the
                        // depth is out of reach of everything above, and comes back at its end.
                        "office:annotation" if !empty => depth += 100,
                        _ => {}
                    }
                }
                Tok::Close(name) => {
                    if !inside {
                        continue;
                    }
                    match name {
                        "office:annotation" if depth > 100 => depth -= 100,
                        "table:table" => {
                            depth -= 1;
                            if depth == 0 {
                                break 'pieces;
                            }
                        }
                        "table:table-cell" | "table:covered-table-cell" if depth == 1 => {
                            if let Some((repeat, text)) = cell.take() {
                                let text = text.trim().to_string();
                                if !text.is_empty() {
                                    for i in 0..repeat.min(COLS) {
                                        cells.push((col + i, text.clone()));
                                    }
                                }
                                col = col.saturating_add(repeat);
                            }
                        }
                        "table:table-row" if depth == 1 => {
                            if cells.is_empty() {
                                row = row.saturating_add(row_repeat);
                            } else {
                                // A repeat that ends before the page is a count; one that reaches
                                // into it is written as far as the page goes.
                                let skip = grid.start.saturating_sub(row).min(row_repeat);
                                row += skip;
                                for _ in skip..row_repeat {
                                    if !grid.wants(row) {
                                        grid.more = true;
                                        break;
                                    }
                                    for (c, text) in &cells {
                                        grid.set(row, *c, text.clone());
                                    }
                                    row += 1;
                                }
                            }
                            // Empty rows past the end are nothing; a cell past it means a page more.
                            if grid.more {
                                break 'pieces;
                            }
                        }
                        _ => {}
                    }
                }
                Tok::Text(t) if inside && depth == 1 && paras > 0 => {
                    if let Some((_, text)) = cell.as_mut() {
                        text.push_str(&unescape(t));
                    }
                }
                Tok::Raw(t) if inside && depth == 1 && paras > 0 => {
                    if let Some((_, text)) = cell.as_mut() {
                        text.push_str(t);
                    }
                }
                _ => {}
            }
        }
    }
    grid.finish()
}

#[cfg(test)]
mod tests {
    use super::super::{sheet, DocumentError};
    use super::*;
    use std::io::Write;

    fn zip(parts: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, text) in parts {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    const WORKBOOK: &str = r#"<workbook xmlns:r="r"><workbookPr/><sheets>
        <sheet name="Sales" sheetId="1" r:id="rId1"/>
        <sheet name="Notes &amp; more" sheetId="2" r:id="rId2"/>
        </sheets></workbook>"#;
    const RELS: &str = r#"<Relationships>
        <Relationship Id="rId1" Target="worksheets/sheet1.xml" Type="x"/>
        <Relationship Id="rId2" Target="/xl/worksheets/sheet2.xml" Type="x"/>
        </Relationships>"#;
    const STRINGS: &str = r#"<sst><si><t>Item</t></si><si><t>When</t></si>
        <si><r><t>Ra</t></r><r><t>dio</t></r><rPh><t>ラ</t></rPh></si><si><t>Share</t></si></sst>"#;
    const STYLES: &str = r#"<styleSheet><numFmts><numFmt numFmtId="164" formatCode="dd/mm/yyyy\ hh:mm"/>
        <numFmt numFmtId="165" formatCode="&quot;days&quot;\ 0"/></numFmts>
        <cellXfs><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="164"/><xf numFmtId="10"/><xf numFmtId="165"/></cellXfs></styleSheet>"#;
    const SHEET1: &str = r#"<worksheet><sheetData>
        <row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="D1" t="s"><v>3</v></c></row>
        <row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2" s="1"><v>46371</v></c><c r="C2"><v>0.30000000000000004</v></c><c r="D2" s="3"><v>0.125</v></c></row>
        <row r="4"><c r="A4" t="inlineStr"><is><t>inline</t></is></c><c r="B4" s="2"><v>46371.4375</v></c><c r="C4" t="b"><v>1</v></c><c r="D4" s="4"><v>7</v></c><c r="E4" t="str"><f>A1</f><v>Item</v></c></row>
        </sheetData></worksheet>"#;
    const SHEET2: &str = r#"<worksheet><sheetData><row r="1"><c r="B1" t="inlineStr"><is><t>second</t></is></c></row></sheetData></worksheet>"#;

    fn xlsx_bytes() -> Vec<u8> {
        zip(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/sharedStrings.xml", STRINGS),
            ("xl/styles.xml", STYLES),
            ("xl/worksheets/sheet1.xml", SHEET1),
            ("xl/worksheets/sheet2.xml", SHEET2),
        ])
    }

    #[test]
    fn an_xlsx_sheet_reads_as_the_cells_the_program_shows() {
        let bytes = xlsx_bytes();
        let s = sheet(&mut &bytes[..], 0, 0).expect("a workbook");
        assert_eq!(s.names, ["Sales", "Notes & more"]);
        assert_eq!(s.format, "XLSX");
        assert_eq!(s.rows[0], ["Item", "When", "", "Share"]);
        assert_eq!(s.rows[1], ["Radio", "2026-12-15", "0.3", "12.5%"]);
        assert!(s.rows[2].is_empty(), "row 3 has nothing in it");
        assert_eq!(
            s.rows[3],
            ["inline", "2026-12-15 10:30:00", "TRUE", "7", "Item"]
        );
        let second = sheet(&mut &bytes[..], 1, 0).expect("the second sheet");
        assert_eq!(second.index, 1);
        assert_eq!(second.rows, [vec![String::new(), "second".to_string()]]);
        // Past the last sheet is the last sheet.
        assert_eq!(sheet(&mut &bytes[..], 9, 0).unwrap().index, 1);
    }

    const ODS: &str = r#"<office:document-content><office:body><office:spreadsheet>
        <table:table table:name="First">
          <table:table-column table:number-columns-repeated="3"/>
          <table:table-row>
            <table:table-cell office:value-type="string"><text:p>Name</text:p></table:table-cell>
            <table:table-cell office:value-type="string"><text:p>Born</text:p></table:table-cell>
          </table:table-row>
          <table:table-row table:number-rows-repeated="2">
            <table:table-cell table:number-columns-repeated="2" office:value-type="float" office:value="1"><text:p>1,00</text:p></table:table-cell>
            <table:table-cell table:number-columns-repeated="16380"/>
          </table:table-row>
          <table:table-row table:number-rows-repeated="1048570"><table:table-cell table:number-columns-repeated="16384"/></table:table-row>
          <table:table-row>
            <table:table-cell><text:p>two</text:p><text:p>lines</text:p><office:annotation><text:p>a note</text:p></office:annotation></table:table-cell>
            <table:table-cell><text:p>a<text:s text:c="2"/>b &amp; <text:span>c</text:span></text:p></table:table-cell>
          </table:table-row>
        </table:table>
        <table:table table:name="Second"><table:table-row><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row></table:table>
        </office:spreadsheet></office:body></office:document-content>"#;

    #[test]
    fn an_ods_sheet_reads_as_its_displayed_text_with_repeats_counted() {
        let bytes = zip(&[("content.xml", ODS)]);
        let s = sheet(&mut &bytes[..], 0, 0).expect("a workbook");
        assert_eq!(s.names, ["First", "Second"]);
        assert_eq!(s.format, "ODS");
        assert_eq!(s.rows[0], ["Name", "Born"]);
        assert_eq!(s.rows[1], ["1,00", "1,00"]);
        assert_eq!(s.rows[2], ["1,00", "1,00"]);
        // A million empty rows are a count, not a million rows; what follows them is on a
        // page of its own further down, which the first page says is there.
        assert!(s.more);
        assert!(!s.cut);
        assert!(s.rows.len() <= ROWS);
        let far = 6 + 1_048_570;
        let page = sheet(&mut &bytes[..], 0, far / ROWS).unwrap();
        assert_eq!(page.page, far / ROWS);
        assert!(
            page.rows.iter().flatten().any(|c| !c.is_empty()),
            "{:?}",
            page.rows.len()
        );
        let second = sheet(&mut &bytes[..], 1, 0).unwrap();
        assert_eq!(second.rows, [vec!["x".to_string()]]);
    }

    #[test]
    fn an_ods_cell_is_its_paragraphs_without_its_comment() {
        let ods = ODS.replace(
            r#"table:number-rows-repeated="1048570""#,
            r#"table:number-rows-repeated="3""#,
        );
        let bytes = zip(&[("content.xml", &ods)]);
        let s = sheet(&mut &bytes[..], 0, 0).unwrap();
        assert!(!s.cut);
        assert_eq!(s.rows[6], ["two lines", "a  b & c"]);
    }

    /// A sheet is read a page at a time: the rows before the page are passed over, the
    /// walk stops at the first row after it, and the page says there is more. The XML comes
    /// in pieces cut in front of a tag, as a large part does.
    #[test]
    fn a_sheet_is_read_a_page_at_a_time() {
        let rows: String = (1..=7)
            .map(|r| {
                format!(
                    r#"<row r="{r}"><c r="A{r}" t="inlineStr"><is><t>row {r}</t></is></c></row>"#
                )
            })
            .collect();
        let xml = format!(
            r#"<worksheet><dimension ref="A1:A7"/><sheetData>{rows}</sheetData></worksheet>"#
        );
        let cut = xml.find("<row r=\"4\"").unwrap();
        let read = |page: usize| {
            let mut pieces = vec![xml[..cut].to_string(), xml[cut..].to_string()].into_iter();
            xlsx_cells(
                &mut pieces,
                &[],
                &Styles::default(),
                false,
                Grid::page(page, 3),
            )
        };
        let (first, total) = read(0);
        assert_eq!(total, Some(7));
        assert_eq!(first.rows, [["row 1"], ["row 2"], ["row 3"]]);
        assert!(first.more);
        let (second, _) = read(1);
        assert_eq!(second.rows, [["row 4"], ["row 5"], ["row 6"]]);
        assert!(second.more);
        let (last, _) = read(2);
        assert_eq!(last.rows, [["row 7"]]);
        assert!(!last.more);
    }

    /// A sheet with more XML than a document may have is still read: the sheet is walked a
    /// piece at a time and never held whole (issue #113, where such a workbook fell back to
    /// the bytes of its zip).
    #[test]
    fn a_sheet_with_more_xml_than_a_document_reads() {
        let long = "x".repeat(super::super::XML_LIMIT / 4);
        let rows: String = (1..=5)
            .map(|r| {
                format!(
                    r#"<row r="{r}"><c r="A{r}" t="inlineStr"><is><t>{r}{long}</t></is></c></row>"#
                )
            })
            .collect();
        let big = format!("<worksheet><sheetData>{rows}</sheetData></worksheet>");
        assert!(big.len() > super::super::XML_LIMIT);
        let bytes = zip(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/worksheets/sheet1.xml", &big),
        ]);
        let s = sheet(&mut &bytes[..], 0, 0).expect("a workbook");
        assert_eq!(s.rows.len(), 5);
        assert!(s.rows[4][0].starts_with("5x"));
        assert!(!s.cut && !s.more);
    }

    #[test]
    fn what_is_not_a_workbook_is_said_so() {
        let bytes = zip(&[("word/document.xml", "<w:document/>")]);
        assert_eq!(sheet(&mut &bytes[..], 0, 0), Err(DocumentError::Unreadable));
        assert_eq!(
            sheet(&mut &b"not a zip"[..], 0, 0),
            Err(DocumentError::Unreadable)
        );
    }

    #[test]
    fn numbers_read_as_excel_writes_them() {
        assert_eq!(general(0.1 + 0.2), "0.3");
        assert_eq!(general(1234.0), "1234");
        assert_eq!(general(-2.5), "-2.5");
        assert_eq!(general(1.0 / 3.0), "0.333333333333333");
        assert_eq!(column_of("A1"), Some(0));
        assert_eq!(column_of("AA10"), Some(26));
        assert_eq!(column_of("XFD1"), Some(16_383));
        assert_eq!(
            serial_date(1.0, Look::Date, false).as_deref(),
            Some("1900-01-01")
        );
        assert_eq!(
            serial_date(61.0, Look::Date, false).as_deref(),
            Some("1900-03-01")
        );
        assert_eq!(
            serial_date(0.0, Look::Date, true).as_deref(),
            Some("1904-01-01")
        );
        assert_eq!(
            serial_date(0.5, Look::Time, false).as_deref(),
            Some("12:00:00")
        );
        assert_eq!(look_of(165, Some("\"days\" 0")), Look::Plain);
        assert_eq!(look_of(164, Some("dd/mm/yyyy hh:mm")), Look::DateTime);
        assert_eq!(look_of(166, Some("[h]:mm")), Look::Time);
        assert_eq!(look_of(167, Some("0.0%")), Look::Percent);
        assert_eq!(look_of(168, Some("[Red]0.00")), Look::Plain);
    }
}
