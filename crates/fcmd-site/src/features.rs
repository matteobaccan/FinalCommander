//! The features: the help chapters cut into one page per section, with a tree of all of them
//! beside every page and the page before and the page after at its foot.
//!
//! The chapters were one long page each, and a reader who picked a section from the index had
//! to come back to the index for the next one. Here a section is a page of its own, the tree
//! is always there to jump anywhere, and `Next` walks the whole manual in order.
//!
//! A section is what the program's own `F1` calls one: the text under a `#` heading of a help
//! chapter. Its address comes from the English heading, so the Italian page of a section has
//! the same name as the English one with `.it` before `.html`.

use crate::page::escape;

/// One `#` section of a help chapter: its heading and the Markdown under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub body: String,
}

/// A chapter cut at its `#` headings. Text before the first heading belongs to the first
/// section, and a `#` inside a fenced block is code, not a heading.
pub fn split(markdown: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut fence: Option<&str> = None;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        let marker = ["```", "~~~"].into_iter().find(|m| trimmed.starts_with(m));
        match (fence, marker) {
            (None, Some(m)) => fence = Some(m),
            (Some(open), Some(m)) if open == m => fence = None,
            _ => {}
        }
        let heading = fence.is_none()
            && marker.is_none()
            && line.starts_with("# ")
            && !line[2..].trim().is_empty();
        if heading {
            sections.push(Section {
                title: line[2..].trim().to_string(),
                body: String::new(),
            });
            continue;
        }
        if sections.is_empty() {
            sections.push(Section {
                title: String::new(),
                body: String::new(),
            });
        }
        let last = sections.last_mut().expect("one at least");
        last.body.push_str(line);
        last.body.push('\n');
    }
    // Leading text with no heading of its own, then a heading: the text is the start of it.
    if sections.len() > 1 && sections[0].title.is_empty() {
        let first = sections.remove(0);
        sections[0].body = format!("{}{}", first.body, sections[0].body);
    }
    sections
}

/// A heading as a file name: lower-case letters and digits, words joined by `-`, nothing
/// else. `A QR code of the text` is `a-qr-code-of-the-text`; `Tabs, whitespace and the odd
/// key` is `tabs-whitespace-and-the-odd-key`.
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            if gap && !out.is_empty() {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
            gap = false;
        } else {
            gap = true;
        }
    }
    if out.is_empty() {
        out.push_str("section");
    }
    out
}

/// The file names of a chapter's sections, from its English headings: the chapter's own name
/// for the first, `<chapter>-<slug>` for the others, made unique if two headings agree.
pub fn stems(chapter: &str, english: &[Section]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(english.len());
    for (n, section) in english.iter().enumerate() {
        if n == 0 {
            out.push(chapter.to_string());
            continue;
        }
        let base = format!("{chapter}-{}", slug(&section.title));
        let mut stem = base.clone();
        let mut k = 2;
        while out.contains(&stem) {
            stem = format!("{base}-{k}");
            k += 1;
        }
        out.push(stem);
    }
    out
}

/// One page of the features, as the tree and the pager need to know it.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Which chapter, in `HELP_PAGES` order.
    pub chapter: usize,
    /// The file name without the language and `.html`.
    pub stem: String,
    pub title: String,
}

/// A chapter as the tree shows it: its name, and its sections in order.
pub struct Chapter<'a> {
    pub title: &'a str,
    pub entries: Vec<Entry>,
}

/// The tree of every chapter and section, with `current` (a stem) marked and its chapter
/// open. All the pages are in one directory, so the links are bare file names.
pub fn tree(chapters: &[Chapter<'_>], current: Option<&str>, suffix: &str, top: &str) -> String {
    let mut out = String::from("<nav class=\"tree\">\n");
    out.push_str(&format!(
        "<a class=\"top{}\" href=\"index{suffix}.html\">{}</a>\n",
        if current.is_none() { " here" } else { "" },
        escape(top)
    ));
    for chapter in chapters {
        let open = chapter
            .entries
            .iter()
            .any(|e| Some(e.stem.as_str()) == current);
        let Some(first) = chapter.entries.first() else {
            continue;
        };
        out.push_str(&format!(
            "<details{}><summary><a href=\"{}{suffix}.html\"{}>{}</a></summary>\n<ul>\n",
            if open { " open" } else { "" },
            first.stem,
            if Some(first.stem.as_str()) == current {
                " class=\"here\""
            } else {
                ""
            },
            escape(chapter.title)
        ));
        for entry in chapter.entries.iter().skip(1) {
            out.push_str(&format!(
                "<li><a href=\"{}{suffix}.html\"{}>{}</a></li>\n",
                entry.stem,
                if Some(entry.stem.as_str()) == current {
                    " class=\"here\""
                } else {
                    ""
                },
                escape(&entry.title)
            ));
        }
        out.push_str("</ul></details>\n");
    }
    out.push_str("</nav>\n");
    out
}

/// A page laid out beside the tree: the tree on the left on a wide screen, folded into a
/// `Contents` box above the text on a narrow one.
pub fn layout(tree: &str, contents: &str, article: &str) -> String {
    format!(
        "<div class=\"docs\">\n<aside class=\"side\">{tree}</aside>\n<article>\n\
         <details class=\"toc\"><summary>{}</summary>\n{tree}</details>\n{article}</article>\n</div>\n",
        escape(contents)
    )
}

/// The links to the page before and the page after, by stem and title.
pub fn pager(
    prev: Option<(&str, &str)>,
    next: Option<(&str, &str)>,
    suffix: &str,
    words: (&str, &str),
) -> String {
    let mut out = String::from("<nav class=\"pager\">");
    match prev {
        Some((stem, title)) => out.push_str(&format!(
            "<a rel=\"prev\" href=\"{stem}{suffix}.html\"><small>← {}</small>{}</a>",
            escape(words.0),
            escape(title)
        )),
        None => out.push_str("<span></span>"),
    }
    if let Some((stem, title)) = next {
        out.push_str(&format!(
            "<a rel=\"next\" href=\"{stem}{suffix}.html\"><small>{} →</small>{}</a>",
            escape(words.1),
            escape(title)
        ));
    }
    out.push_str("</nav>\n");
    out
}

/// A page that sends the reader on to where its content lives now. No script: the refresh is
/// the browser's own, and the link is there for one that does not follow it.
pub fn redirect(lang: &str, target: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"refresh\" content=\"0; url={target}\">\n\
         <link rel=\"canonical\" href=\"{target}\">\n<title>FinalCommander</title>\n</head>\n\
         <body><p><a href=\"{target}\">{target}</a></p></body>\n</html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_is_cut_at_its_headings_and_not_inside_code() {
        let text = "intro line\n# The viewer (F3)\nfirst\n```sh\n# a comment\n```\n# Markdown\nsecond\n#hashtag\n";
        let sections = split(text);
        assert_eq!(sections.len(), 2, "{sections:#?}");
        assert_eq!(sections[0].title, "The viewer (F3)");
        assert!(
            sections[0].body.starts_with("intro line\n"),
            "{sections:#?}"
        );
        assert!(sections[0].body.contains("# a comment"), "{sections:#?}");
        assert_eq!(sections[1].title, "Markdown");
        assert!(sections[1].body.contains("#hashtag"));
    }

    #[test]
    fn a_heading_makes_a_plain_file_name_unique_in_its_chapter() {
        assert_eq!(slug("A QR code of the text"), "a-qr-code-of-the-text");
        assert_eq!(
            slug("Tabs, whitespace and the odd key"),
            "tabs-whitespace-and-the-odd-key"
        );
        assert_eq!(
            slug("A QR code of the block (`Ctrl+Alt+Q`)"),
            "a-qr-code-of-the-block-ctrl-alt-q"
        );
        assert_eq!(slug("—"), "section");
        let sections = split("# One\n# Two\n# Two\n");
        assert_eq!(
            stems("viewer", &sections),
            ["viewer", "viewer-two", "viewer-two-2"]
        );
    }

    #[test]
    fn the_tree_opens_the_chapter_of_the_page_it_is_on_and_marks_the_page() {
        let entry = |chapter, stem: &str, title: &str| Entry {
            chapter,
            stem: stem.into(),
            title: title.into(),
        };
        let chapters = [
            Chapter {
                title: "Panels",
                entries: vec![
                    entry(0, "panels", "The two panels"),
                    entry(0, "panels-tabs", "Tabs"),
                ],
            },
            Chapter {
                title: "Viewer",
                entries: vec![
                    entry(1, "viewer", "The viewer"),
                    entry(1, "viewer-markdown", "Markdown"),
                ],
            },
        ];
        let html = tree(&chapters, Some("viewer-markdown"), ".it", "Funzionalità");
        assert!(
            html.contains("<details><summary><a href=\"panels.it.html\">Panels</a>"),
            "{html}"
        );
        assert!(
            html.contains("<details open><summary><a href=\"viewer.it.html\">Viewer</a>"),
            "{html}"
        );
        assert!(
            html.contains("<a href=\"viewer-markdown.it.html\" class=\"here\">Markdown</a>"),
            "{html}"
        );
        assert!(
            html.contains("<a class=\"top\" href=\"index.it.html\">"),
            "{html}"
        );
        let pager = pager(
            Some(("viewer", "The viewer")),
            None,
            ".it",
            ("Precedente", "Successivo"),
        );
        assert!(
            pager.contains("rel=\"prev\" href=\"viewer.it.html\""),
            "{pager}"
        );
        assert!(!pager.contains("rel=\"next\""), "{pager}");
    }
}
