//! E-books laid out to be read: EPUB and FictionBook (SPEC 05 §1.16).
//!
//! An EPUB is a zip of XHTML pages in the order a package file lists them (its *spine*),
//! with a table of contents beside them — a `nav` page in EPUB 3, an `.ncx` file in EPUB 2.
//! A FictionBook (`.fb2`) is one XML file with the book's title and author at the head and
//! its sections, nested, after; `.fb2.zip` and `.fbz` are the same file in a zip. Both are
//! written out as Markdown, the way the office documents next door are, so the viewer lays
//! them out with the code it already has.
//!
//! The limits are the documents': one allowance of XML for the whole book, and the text cut
//! where the Markdown view stops. The pictures are named where they stand and never read —
//! a FictionBook's are base64 in the same file, which is why its `binary` elements are
//! passed over without being looked at.

use std::collections::HashMap;

use super::{
    decode, unescape, DocumentError, Grid, Marks, Md, Para, Tok, Xml, Zip, BREAK, XML_LIMIT,
};
use crate::structure::Bytes;

/// How many pages of an EPUB are read, and how many entries of its contents listed.
const PAGES: usize = 5000;

/// Does this name say "an e-book"?
pub(super) fn is_ebook(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [".epub", ".fb2", ".fb2.zip", ".fbz"]
        .iter()
        .any(|ext| name.ends_with(ext))
}

/// A FictionBook that is not in a zip: the whole file, when it is one.
pub(super) fn fb2_file(src: &mut dyn Bytes) -> Option<Result<String, DocumentError>> {
    let len = src.len();
    let head = src.at(0, 1024);
    if !String::from_utf8_lossy(&head).contains("<FictionBook") {
        return None;
    }
    if len > XML_LIMIT as u64 {
        return Some(Err(DocumentError::TooLarge));
    }
    let bytes = src.at(0, len as usize);
    let mut md = Md::default();
    fb2(&decode(&bytes), &mut md);
    Some(md.finish())
}

/// An e-book in a zip: an EPUB, or a FictionBook packed alone. `None` when the zip is
/// neither, so the office readers can have it.
pub(super) fn in_zip(zip: &mut Zip, md: &mut Md) -> Option<Result<(), DocumentError>> {
    if zip.has("META-INF/container.xml") {
        return Some(epub(zip, md));
    }
    let name = zip
        .dir
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with(".fb2"))?
        .name
        .clone();
    Some(match zip.text(&name) {
        Ok(Some(text)) => {
            fb2(&text, md);
            Ok(())
        }
        Ok(None) => Err(DocumentError::Unreadable),
        Err(e) => Err(e),
    })
}

/// The local part of a tag's name: `fb:p` and `p` are the same paragraph.
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Text as HTML and FictionBook mean it: every run of white space one space.
fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() && c != '\u{a0}' {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    out
}

// ── EPUB ───────────────────────────────────────────────────────────────────────────────────

fn epub(zip: &mut Zip, md: &mut Md) -> Result<(), DocumentError> {
    let container = zip.text("META-INF/container.xml")?.unwrap_or_default();
    let opf_path = Xml::new(&container)
        .find_map(|tok| match tok {
            Tok::Open { name, attrs, .. } if local(name) == "rootfile" => {
                super::attr(attrs, "full-path")
            }
            _ => None,
        })
        .ok_or(DocumentError::Unreadable)?;
    let opf = zip.text(&opf_path)?.ok_or(DocumentError::Unreadable)?;
    let package = Package::read(&opf);
    let base = folder(&opf_path);

    if !package.title.is_empty() {
        md.heading(1, &escaped(&package.title));
    }
    if !package.authors.is_empty() {
        md.para(&format!("*{}*", escaped(&package.authors.join(", "))));
    }

    // The contents: the EPUB 3 page, or the EPUB 2 file, whichever the book has.
    let nav = package
        .nav
        .as_ref()
        .and_then(|id| package.items.get(id))
        .map(|item| join(&base, &item.0));
    let ncx = package
        .ncx
        .as_ref()
        .and_then(|id| package.items.get(id))
        .map(|item| join(&base, &item.0));
    let mut entries = Vec::new();
    if let Some(path) = &nav {
        entries = nav_entries(&zip.extra(path)?);
    }
    if entries.is_empty() {
        if let Some(path) = &ncx {
            entries = ncx_entries(&zip.extra(path)?);
        }
    }
    if !entries.is_empty() {
        md.heading(2, "Contents");
        for (depth, title) in entries.iter().take(PAGES) {
            md.list_item(*depth, None, &escaped(title));
        }
    }

    let mut pages = 0;
    for id in &package.spine {
        let Some((href, kind)) = package.items.get(id) else {
            continue;
        };
        if !kind.contains("html") {
            continue;
        }
        let path = join(&base, href);
        if nav.as_ref() == Some(&path) {
            continue;
        }
        pages += 1;
        if pages > PAGES || md.over {
            break;
        }
        // A page that is missing or broken is passed over: the rest of the book still reads.
        let page = zip.extra(&path)?;
        Page::default().walk(&page, md);
    }
    if pages == 0 {
        return Err(DocumentError::Unreadable);
    }
    Ok(())
}

/// Text of the book's own, for a heading or a list: its marks escaped.
fn escaped(text: &str) -> String {
    let mut para = Para::default();
    para.say(Marks::default(), &collapse(text));
    para.finish().text
}

/// What the package file says: the title, the authors, the files by id with their types,
/// the order of the pages and where the contents are.
#[derive(Debug, Default)]
struct Package {
    title: String,
    authors: Vec<String>,
    items: HashMap<String, (String, String)>,
    spine: Vec<String>,
    nav: Option<String>,
    ncx: Option<String>,
}

impl Package {
    fn read(opf: &str) -> Package {
        let mut package = Package::default();
        let mut field: Option<&str> = None;
        let mut text = String::new();
        for tok in Xml::new(opf) {
            match tok {
                Tok::Open { name, attrs, empty } => match local(name) {
                    "title" | "creator" if !empty => {
                        field = Some(if local(name) == "title" {
                            "title"
                        } else {
                            "creator"
                        });
                        text.clear();
                    }
                    "item" => {
                        let id = super::attr(attrs, "id").unwrap_or_default();
                        let href = super::attr(attrs, "href").unwrap_or_default();
                        let kind = super::attr(attrs, "media-type").unwrap_or_default();
                        if super::attr(attrs, "properties")
                            .is_some_and(|p| p.split_whitespace().any(|p| p == "nav"))
                        {
                            package.nav = Some(id.clone());
                        }
                        package.items.insert(id, (href, kind));
                    }
                    "spine" => package.ncx = super::attr(attrs, "toc"),
                    "itemref" => {
                        if let Some(id) = super::attr(attrs, "idref") {
                            package.spine.push(id);
                        }
                    }
                    _ => {}
                },
                Tok::Text(t) if field.is_some() => text.push_str(&unescape(t)),
                Tok::Raw(t) if field.is_some() => text.push_str(t),
                Tok::Close(name)
                    if field.is_some() && matches!(local(name), "title" | "creator") =>
                {
                    let value = collapse(&text).trim().to_string();
                    match field.take() {
                        Some("title") if package.title.is_empty() => package.title = value,
                        Some("creator") if !value.is_empty() => package.authors.push(value),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        package
    }
}

/// The folder of a path in the zip, with its slash: where the paths it names start from.
fn folder(path: &str) -> String {
    match path.rfind('/') {
        Some(cut) => path[..=cut].to_string(),
        None => String::new(),
    }
}

/// A path a page names, made a name in the zip: relative to `base`, its `..` walked, its
/// `%20` read and its `#fragment` taken off.
fn join(base: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or("");
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    let href = percent_decoded(href);
    for part in href.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    // `parts` borrows `href` past the loop, so the join is made here.
    parts.join("/")
}

fn percent_decoded(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(b) = u8::from_str_radix(hex, 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The entries of an EPUB 3 contents page: the `nav` that is the table of contents, its
/// `li`s as deep as they are nested.
fn nav_entries(page: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut in_toc = false;
    let mut navs = 0usize;
    let mut depth = 0usize;
    let mut label: Option<String> = None;
    for tok in Xml::new(page) {
        match tok {
            Tok::Open { name, attrs, empty } => match local(name) {
                "nav" if !empty => {
                    navs += 1;
                    // The first `nav` is the contents when none says which it is.
                    let kind = super::attr(attrs, "epub:type").unwrap_or_default();
                    in_toc = kind.split_whitespace().any(|k| k == "toc")
                        || (navs == 1 && kind.is_empty());
                }
                "ol" | "ul" if in_toc && !empty => depth += 1,
                "a" | "span" if in_toc && !empty && label.is_none() => label = Some(String::new()),
                _ => {}
            },
            Tok::Text(t) => {
                if let Some(l) = label.as_mut() {
                    l.push_str(&unescape(t));
                }
            }
            Tok::Close(name) => match local(name) {
                "nav" => in_toc = false,
                "ol" | "ul" if in_toc => depth = depth.saturating_sub(1),
                "a" | "span" => {
                    if let Some(l) = label.take() {
                        let l = collapse(&l).trim().to_string();
                        if !l.is_empty() {
                            out.push((depth.saturating_sub(1), l));
                        }
                    }
                }
                _ => {}
            },
            Tok::Raw(_) => {}
        }
        if out.len() >= PAGES {
            break;
        }
    }
    out
}

/// The entries of an EPUB 2 `.ncx`: each `navPoint`'s label, as deep as they are nested.
fn ncx_entries(ncx: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut in_map = false;
    let mut label: Option<String> = None;
    for tok in Xml::new(ncx) {
        match tok {
            Tok::Open { name, empty, .. } => match local(name) {
                "navMap" if !empty => in_map = true,
                "navPoint" if in_map && !empty => depth += 1,
                "text" if in_map && !empty => label = Some(String::new()),
                _ => {}
            },
            Tok::Text(t) => {
                if let Some(l) = label.as_mut() {
                    l.push_str(&unescape(t));
                }
            }
            Tok::Close(name) => match local(name) {
                "navMap" => in_map = false,
                "navPoint" => depth = depth.saturating_sub(1),
                "text" => {
                    if let Some(l) = label.take() {
                        let l = collapse(&l).trim().to_string();
                        if !l.is_empty() {
                            out.push((depth.saturating_sub(1), l));
                        }
                    }
                }
                _ => {}
            },
            Tok::Raw(_) => {}
        }
        if out.len() >= PAGES {
            break;
        }
    }
    out
}

/// A list that is open on a page.
#[derive(Debug, Default)]
struct List {
    numbered: bool,
    count: usize,
}

/// The reader of one XHTML page. The blocks are read flat: a block that opens ends the
/// paragraph before it and starts its own, and text outside any block starts one, so a
/// `div` holding text and paragraphs both gives every word back.
#[derive(Debug, Default)]
struct Page {
    para: Option<Para>,
    /// The marks of the inline elements that are open, the innermost last.
    marks: Vec<(String, Marks)>,
    lists: Vec<List>,
    /// The paragraph being read is a list's item.
    item: Option<Option<usize>>,
    grid: Grid,
    skip: usize,
    /// In `body`: a page's `head` has its title, which the contents already gave.
    body: bool,
}

impl Page {
    fn walk(&mut self, page: &str, md: &mut Md) {
        for tok in Xml::new(page) {
            if self.skip > 0 {
                match tok {
                    Tok::Open { empty: false, .. } => self.skip += 1,
                    Tok::Close(_) => self.skip -= 1,
                    _ => {}
                }
                continue;
            }
            match tok {
                Tok::Open { name, attrs, empty } => self.open(local(name), attrs, empty, md),
                Tok::Close(name) => self.close(local(name), md),
                Tok::Text(text) if self.body => self.say(&collapse(&unescape(text))),
                Tok::Raw(text) if self.body => self.say(&collapse(text)),
                _ => {}
            }
        }
        self.end(md);
        if let Some(rows) = self.grid.rest() {
            md.table(rows);
        }
    }

    fn current(&self) -> Marks {
        self.marks.last().map(|m| m.1).unwrap_or_default()
    }

    fn say(&mut self, text: &str) {
        if self.para.is_none() {
            if text.trim().is_empty() {
                return;
            }
            self.para = Some(Para {
                plain: self.grid.depth > 0,
                ..Para::default()
            });
        }
        let marks = self.current();
        if let Some(para) = self.para.as_mut() {
            para.say(marks, text);
        }
    }

    /// Start a block: what was being read is finished first.
    fn start(&mut self, heading: Option<usize>, md: &mut Md) {
        self.end(md);
        self.para = Some(Para {
            plain: heading.is_some() || self.grid.depth > 0,
            heading,
            ..Para::default()
        });
    }

    fn end(&mut self, md: &mut Md) {
        let Some(para) = self.para.take() else {
            return;
        };
        let para = para.finish();
        if self.grid.say(&para.text) || para.text.is_empty() {
            return;
        }
        if let Some(level) = para.heading {
            md.heading(level, &para.text);
        } else if let Some(number) = self.item.take() {
            md.list_item(self.lists.len().saturating_sub(1), number, &para.text);
        } else if !self.lists.is_empty() {
            md.list_more(&para.text);
        } else {
            md.para(&para.text);
        }
    }

    fn open(&mut self, name: &str, attrs: &str, empty: bool, md: &mut Md) {
        match name {
            "body" => self.body = true,
            "head" | "script" | "style" | "noscript" if !empty => self.skip = 1,
            _ if !self.body => {}
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if !empty => {
                let level = name[1..].parse().unwrap_or(1);
                self.start(Some(level), md);
            }
            "p" | "div" | "blockquote" | "pre" | "dt" | "dd" | "figcaption" | "section"
            | "article" | "aside" | "header" | "footer" | "hr" => self.end(md),
            "ul" | "ol" if !empty => {
                self.end(md);
                self.lists.push(List {
                    numbered: name == "ol",
                    count: 0,
                });
            }
            "li" if !empty => {
                self.end(md);
                let number = self.lists.last_mut().and_then(|l| {
                    l.numbered.then(|| {
                        l.count += 1;
                        l.count
                    })
                });
                self.item = Some(number);
                self.para = Some(Para::default());
            }
            "table" if !empty => {
                self.end(md);
                self.grid.open();
            }
            "tr" => {
                self.end(md);
                self.grid.row();
            }
            "td" | "th" => {
                self.end(md);
                self.grid.cell();
            }
            "br" => {
                let text = if self.grid.depth > 0 { " " } else { "\u{2028}" };
                if let Some(para) = self.para.as_mut() {
                    para.add(text);
                }
            }
            "img" | "image" => {
                let alt = super::attr(attrs, "alt").unwrap_or_default();
                if self.para.is_none() {
                    self.para = Some(Para::default());
                }
                if let Some(para) = self.para.as_mut() {
                    para.image(&alt);
                }
            }
            "b" | "strong" | "i" | "em" | "cite" | "s" | "strike" | "del" if !empty => {
                let mut marks = self.current();
                match name {
                    "b" | "strong" => marks.bold = true,
                    "i" | "em" | "cite" => marks.italic = true,
                    _ => marks.strike = true,
                }
                self.marks.push((name.to_string(), marks));
            }
            _ => {}
        }
    }

    fn close(&mut self, name: &str, md: &mut Md) {
        match name {
            "body" => {
                self.end(md);
                self.body = false;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "div" | "blockquote" | "pre" | "dt"
            | "dd" | "figcaption" | "section" | "article" | "aside" | "header" | "footer"
            | "li" => self.end(md),
            "ul" | "ol" => {
                self.end(md);
                self.lists.pop();
            }
            "td" | "th" | "tr" => self.end(md),
            "table" => {
                self.end(md);
                if let Some(rows) = self.grid.close() {
                    md.table(rows);
                }
            }
            "b" | "strong" | "i" | "em" | "cite" | "s" | "strike" | "del" => {
                if let Some(at) = self.marks.iter().rposition(|m| m.0 == name) {
                    self.marks.truncate(at);
                }
            }
            _ => {}
        }
    }
}

// ── FictionBook ────────────────────────────────────────────────────────────────────────────

/// A FictionBook: the title and the authors, the annotation, then the bodies — the book, and
/// the notes when it has them — with a section's title a heading as deep as the section.
fn fb2(xml: &str, md: &mut Md) {
    let mut book = Fb2::default();
    book.walk(xml, md);
}

#[derive(Debug, Default)]
struct Fb2 {
    para: Option<Para>,
    marks: Vec<(String, Marks)>,
    /// How many `section`s are open.
    depth: usize,
    /// In a `title`: its paragraphs are one heading.
    title: Option<Para>,
    /// In `title-info`, the head that has the book's own title and authors.
    info: bool,
    /// The author being read: first, middle and last name.
    author: Option<Vec<String>>,
    authors: Vec<String>,
    /// The book's title, being read.
    book_title: Option<String>,
    /// The annotation of `title-info`, read as paragraphs once the head is written.
    annotation: bool,
    /// Has the head — the title and the authors — been written?
    headed: bool,
    grid: Grid,
    skip: usize,
    /// The name of the inline element whose text is being gathered for a name field.
    field: Option<String>,
}

impl Fb2 {
    fn walk(&mut self, xml: &str, md: &mut Md) {
        for tok in Xml::new(xml) {
            if self.skip > 0 {
                match tok {
                    Tok::Open { empty: false, .. } => self.skip += 1,
                    Tok::Close(_) => self.skip -= 1,
                    _ => {}
                }
                continue;
            }
            match tok {
                Tok::Open { name, attrs, empty } => self.open(local(name), attrs, empty, md),
                Tok::Close(name) => self.close(local(name), md),
                Tok::Text(text) => self.say(&collapse(&unescape(text))),
                Tok::Raw(text) => self.say(&collapse(text)),
            }
            if md.over {
                break;
            }
        }
        self.end(md);
        self.head(md);
        if let Some(rows) = self.grid.rest() {
            md.table(rows);
        }
    }

    fn current(&self) -> Marks {
        self.marks.last().map(|m| m.1).unwrap_or_default()
    }

    fn say(&mut self, text: &str) {
        if let Some(field) = self.field.as_deref() {
            match field {
                "book-title" => {
                    if let Some(t) = self.book_title.as_mut() {
                        t.push_str(text);
                    }
                }
                _ => {
                    if let Some(a) = self.author.as_mut() {
                        if let Some(last) = a.last_mut() {
                            last.push_str(text);
                        }
                    }
                }
            }
            return;
        }
        let marks = self.current();
        if let Some(title) = self.title.as_mut() {
            title.say(marks, text);
        } else if let Some(para) = self.para.as_mut() {
            para.say(marks, text);
        }
    }

    /// The book's title and authors, written once, before anything else of it.
    fn head(&mut self, md: &mut Md) {
        if self.headed {
            return;
        }
        self.headed = true;
        if let Some(title) = self.book_title.take() {
            let title = escaped(&title);
            if !title.is_empty() {
                md.heading(1, &title);
            }
        }
        if !self.authors.is_empty() {
            md.para(&format!("*{}*", escaped(&self.authors.join(", "))));
        }
    }

    fn end(&mut self, md: &mut Md) {
        let Some(para) = self.para.take() else {
            return;
        };
        let para = para.finish();
        if self.grid.say(&para.text) || para.text.is_empty() {
            return;
        }
        md.para(&para.text);
    }

    fn open(&mut self, name: &str, attrs: &str, empty: bool, md: &mut Md) {
        match name {
            "binary" | "stylesheet" | "document-info" | "publish-info" | "custom-info"
            | "src-title-info"
                if !empty =>
            {
                self.skip = 1
            }
            "title-info" if !empty => self.info = true,
            "book-title" if self.info && !empty => {
                self.book_title = Some(String::new());
                self.field = Some(name.to_string());
            }
            "author" if self.info && !empty => self.author = Some(Vec::new()),
            "first-name" | "middle-name" | "last-name" | "nickname"
                if self.author.is_some() && !empty =>
            {
                if let Some(a) = self.author.as_mut() {
                    a.push(String::new());
                }
                self.field = Some(name.to_string());
            }
            "annotation" if self.info && !empty => {
                self.head(md);
                self.annotation = true;
            }
            // Everything else in the head is about the file, not the book.
            _ if self.info && !self.annotation => {
                if !empty && !matches!(name, "author") {
                    self.skip = 1;
                }
            }
            "body" if !empty => {
                self.head(md);
                self.depth = 0;
                if super::attr(attrs, "name").is_some_and(|n| n == "notes") {
                    md.block("---");
                }
            }
            "section" if !empty => {
                self.end(md);
                self.depth += 1;
            }
            "title" if !empty => {
                self.end(md);
                self.title = Some(Para {
                    plain: true,
                    heading: Some((self.depth + 1).min(6)),
                    ..Para::default()
                });
            }
            "p" | "v" | "subtitle" | "text-author" if !empty => {
                if let Some(title) = self.title.as_mut() {
                    if !title.text.is_empty() {
                        title.add(" — ");
                    }
                    return;
                }
                self.end(md);
                let mut para = Para {
                    plain: self.grid.depth > 0,
                    ..Para::default()
                };
                if name == "subtitle" {
                    para.mark(Marks {
                        bold: true,
                        ..Marks::default()
                    });
                    self.marks.push((
                        "subtitle".into(),
                        Marks {
                            bold: true,
                            ..self.current()
                        },
                    ));
                }
                if name == "text-author" {
                    self.marks.push((
                        "text-author".into(),
                        Marks {
                            italic: true,
                            ..self.current()
                        },
                    ));
                }
                self.para = Some(para);
            }
            "empty-line" | "stanza" => self.end(md),
            "emphasis" | "strong" | "strikethrough" if !empty => {
                let mut marks = self.current();
                match name {
                    "strong" => marks.bold = true,
                    "emphasis" => marks.italic = true,
                    _ => marks.strike = true,
                }
                self.marks.push((name.to_string(), marks));
            }
            "image" => {
                if self.para.is_none() && self.title.is_none() {
                    self.para = Some(Para::default());
                }
                let alt = super::attr(attrs, "alt").unwrap_or_default();
                if let Some(para) = self.para.as_mut() {
                    para.image(&alt);
                }
            }
            "table" if !empty => {
                self.end(md);
                self.grid.open();
            }
            "tr" => self.grid.row(),
            "td" | "th" => {
                self.end(md);
                self.grid.cell();
                self.para = Some(Para {
                    plain: true,
                    ..Para::default()
                });
            }
            _ => {}
        }
    }

    fn close(&mut self, name: &str, md: &mut Md) {
        match name {
            "title-info" => self.info = false,
            "book-title" | "first-name" | "middle-name" | "last-name" | "nickname" => {
                self.field = None
            }
            "author" if self.info => {
                if let Some(parts) = self.author.take() {
                    let name = parts
                        .iter()
                        .map(|p| collapse(p).trim().to_string())
                        .filter(|p| !p.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                    if !name.is_empty() {
                        self.authors.push(name);
                    }
                }
            }
            "annotation" => {
                self.end(md);
                self.annotation = false;
            }
            "section" => {
                self.end(md);
                self.depth = self.depth.saturating_sub(1);
            }
            "title" => {
                if let Some(title) = self.title.take() {
                    let title = title.finish();
                    if let Some(level) = title.heading {
                        md.heading(level, &title.text.replace(BREAK, " "));
                    }
                }
            }
            "p" | "v" | "subtitle" | "text-author" if self.title.is_none() => {
                if let Some(at) = self.marks.iter().rposition(|m| m.0 == name) {
                    self.marks.truncate(at);
                }
                self.end(md);
            }
            "emphasis" | "strong" | "strikethrough" => {
                if let Some(at) = self.marks.iter().rposition(|m| m.0 == name) {
                    self.marks.truncate(at);
                }
            }
            "td" | "th" => self.end(md),
            "table" => {
                self.end(md);
                if let Some(rows) = self.grid.close() {
                    md.table(rows);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{to_markdown, DocumentError};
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

    fn shown(text: &str) -> Vec<String> {
        crate::markdown::render(text, 80)
            .into_iter()
            .map(|l| l.text)
            .collect()
    }

    const CONTAINER: &str = r#"<?xml version="1.0"?><container><rootfiles>
        <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
        </rootfiles></container>"#;

    const OPF: &str = r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf">
        <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
          <dc:title>A Tale of Two Files</dc:title><dc:creator>Ada Writer</dc:creator>
        </metadata>
        <manifest>
          <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
          <item id="c1" href="text/chapter%201.xhtml" media-type="application/xhtml+xml"/>
          <item id="c2" href="text/two.xhtml" media-type="application/xhtml+xml"/>
          <item id="css" href="style.css" media-type="text/css"/>
        </manifest>
        <spine toc="ncx"><itemref idref="nav"/><itemref idref="c1"/><itemref idref="c2"/></spine>
        </package>"#;

    const NAV: &str = r#"<html><head><title>Contents</title></head><body>
        <nav epub:type="toc"><ol>
          <li><a href="text/chapter%201.xhtml">The first</a>
            <ol><li><a href="text/chapter%201.xhtml#a">A part of it</a></li></ol></li>
          <li><a href="text/two.xhtml">The second</a></li>
        </ol></nav></body></html>"#;

    const ONE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
        <html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title>
        <style>p { color: red }</style></head><body>
        <h1>The first</h1>
        <p>It was the <em>best</em> of
           files, it was the <b>worst</b> of files.</p>
        <ul><li>one</li><li>two</li></ul>
        <ol><li>first</li><li>second</li></ol>
        <div>Loose text<br/>on two lines</div>
        <img src="x.png" alt="a map"/>
        </body></html>"#;

    const TWO: &str = r#"<html><body><h2>The second</h2>
        <table><tr><th>Name</th><th>Size</th></tr><tr><td>a</td><td>1 *2*</td></tr></table>
        </body></html>"#;

    #[test]
    fn an_epub_reads_as_its_title_contents_and_pages_in_spine_order() {
        let bytes = zip(&[
            ("mimetype", "application/epub+zip"),
            ("META-INF/container.xml", CONTAINER),
            ("OEBPS/content.opf", OPF),
            ("OEBPS/nav.xhtml", NAV),
            ("OEBPS/text/chapter 1.xhtml", ONE),
            ("OEBPS/text/two.xhtml", TWO),
        ]);
        let md = to_markdown(&mut &bytes[..]).expect("a book");
        assert!(md.starts_with("# A Tale of Two Files\n"), "{md}");
        assert!(md.contains("## Contents"), "{md}");
        assert!(
            md.contains("- The first\n  - A part of it\n- The second"),
            "{md}"
        );
        assert!(md.contains("It was the *best* of"), "{md}");
        assert!(md.contains("the **worst** of"), "{md}");
        let text = shown(&md).join("\n");
        assert!(text.contains("Ada Writer"), "{text}");
        assert!(
            text.contains("It was the best of files, it was the worst of files."),
            "{text}"
        );
        assert!(text.contains("1. first\n2. second"), "{text}");
        assert!(text.contains("Loose text\non two lines"), "{text}");
        assert!(text.contains("[image: a map]"), "{text}");
        assert!(
            !text.contains("color"),
            "the style sheet is not text: {text}"
        );
        // The pages come in the spine's order, and the contents page is not read twice.
        let first = md.find("# The first").expect("chapter one");
        let second = md.find("## The second").expect("chapter two");
        assert!(first < second);
        assert_eq!(md.matches("A part of it").count(), 1, "{md}");
        // The table is a table, and a star in a cell stays a star.
        assert!(text.contains("Name") && text.contains("Size"), "{text}");
        assert!(text.contains("1 *2*"), "{text}");
    }

    #[test]
    fn an_epub_2_takes_its_contents_from_the_ncx() {
        let opf = OPF
            .replace(r#" properties="nav""#, "")
            .replace(
                r#"<item id="css""#,
                r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="css""#,
            );
        let ncx = r#"<ncx><navMap>
            <navPoint id="a"><navLabel><text>Chapter One</text></navLabel>
              <navPoint id="b"><navLabel><text>Inside</text></navLabel></navPoint></navPoint>
            </navMap></ncx>"#;
        let bytes = zip(&[
            ("META-INF/container.xml", CONTAINER),
            ("OEBPS/content.opf", &opf),
            ("OEBPS/toc.ncx", ncx),
            ("OEBPS/nav.xhtml", NAV),
            ("OEBPS/text/chapter 1.xhtml", ONE),
            ("OEBPS/text/two.xhtml", TWO),
        ]);
        let md = to_markdown(&mut &bytes[..]).expect("a book");
        assert!(md.contains("- Chapter One\n  - Inside"), "{md}");
    }

    #[test]
    fn an_epub_with_no_page_is_not_a_book() {
        let bytes = zip(&[
            ("META-INF/container.xml", CONTAINER),
            (
                "OEBPS/content.opf",
                "<package><manifest/><spine/></package>",
            ),
        ]);
        assert_eq!(to_markdown(&mut &bytes[..]), Err(DocumentError::Unreadable));
    }

    const FB2: &str = r##"<?xml version="1.0" encoding="utf-8"?>
        <FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0" xmlns:l="http://www.w3.org/1999/xlink">
        <description><title-info>
          <genre>prose</genre>
          <author><first-name>Lev</first-name><last-name>Pisatel</last-name></author>
          <book-title>Long Book</book-title>
          <annotation><p>What it is about.</p></annotation>
          <lang>en</lang>
        </title-info><document-info><program-used>nothing to read</program-used></document-info>
        </description>
        <body>
          <section><title><p>Part One</p></title>
            <section><title><p>Chapter 1</p><p>The start</p></title>
              <epigraph><p>A saying.</p><text-author>Someone</text-author></epigraph>
              <p>Plain <emphasis>slanted</emphasis> and <strong>heavy</strong>.</p>
              <empty-line/>
              <poem><stanza><v>A line of verse</v><v>and another</v></stanza></poem>
              <p>See <a l:href="#n1" type="note">[1]</a>.</p>
            </section>
          </section>
        </body>
        <body name="notes"><section id="n1"><title><p>1</p></title><p>The note.</p></section></body>
        <binary id="cover.jpg" content-type="image/jpeg">QUJDREVGRw==</binary>
        </FictionBook>"##;

    #[test]
    fn a_fictionbook_reads_as_its_title_authors_and_sections() {
        let md = to_markdown(&mut FB2.as_bytes()).expect("a book");
        assert!(md.starts_with("# Long Book\n"), "{md}");
        assert!(md.contains("## Part One"), "{md}");
        assert!(md.contains("### Chapter 1 — The start"), "{md}");
        assert!(md.contains("Plain *slanted* and **heavy**"), "{md}");
        let text = shown(&md).join("\n");
        assert!(text.contains("Lev Pisatel"), "{text}");
        assert!(text.contains("What it is about."), "{text}");
        assert!(
            !text.contains("prose") && !text.contains("nothing to read"),
            "{text}"
        );
        assert!(text.contains("A line of verse\n\nand another"), "{text}");
        assert!(text.contains("Someone"), "{text}");
        assert!(text.contains("The note."), "{text}");
        assert!(
            !md.contains("QUJD"),
            "a picture's bytes are never text: {md}"
        );
    }

    #[test]
    fn a_fictionbook_in_its_own_code_page_is_read_in_it() {
        let text = FB2
            .replace("utf-8", "windows-1251")
            .replace("Long Book", "\u{41a}\u{43d}\u{438}\u{433}\u{430}");
        let (bytes, _, _) = encoding_rs::WINDOWS_1251.encode(&text);
        let md = to_markdown(&mut &bytes[..]).expect("a book");
        assert!(
            md.starts_with("# \u{41a}\u{43d}\u{438}\u{433}\u{430}\n"),
            "{md}"
        );
    }

    #[test]
    fn a_fictionbook_in_a_zip_reads_the_same() {
        let bytes = zip(&[("book.fb2", FB2)]);
        let md = to_markdown(&mut &bytes[..]).expect("a book");
        assert!(md.starts_with("# Long Book\n"), "{md}");
    }

    #[test]
    fn the_names_of_e_books() {
        for name in ["a.epub", "B.EPUB", "c.fb2", "d.fb2.zip", "e.fbz"] {
            assert!(super::super::is_document(name), "{name}");
        }
        assert!(!super::super::is_document("f.zip"));
    }
}
