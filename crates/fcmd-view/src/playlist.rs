//! Playlists — `.m3u`, `.m3u8` and `.pls` — as a list one can read (SPEC 05 §1.17).
//!
//! A playlist is text already, and its text is the wrong way round for a reader: the title
//! and the length sit in a comment above the path in one format and thirty lines below it in
//! the other. Here each entry becomes one numbered item — title, length, then where it is —
//! written as Markdown, so the viewer lays it out with the renderer it already has and `F2`
//! goes back to the file, exactly as it does for an office document.
//!
//! Nothing is played and nothing is changed. The one thing looked at outside the file is
//! whether a local entry exists, and only when the caller says which folder the playlist is
//! in: a playlist read out of an archive or off a server has no folder to look in.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The mark before the path of a local file that is not there.
pub const MISSING: char = '✗';

/// U+2028: the line ends and the list item does not.
const BREAK: char = '\u{2028}';

/// One thing to play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub title: Option<String>,
    /// Its length, when the playlist says one: a stream says `-1`, which is none.
    pub seconds: Option<u64>,
    /// The path or the URL, as written.
    pub target: String,
}

/// A playlist as read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Playlist {
    /// What `#PLAYLIST:` calls it, in the few files that have one.
    pub name: Option<String>,
    pub entries: Vec<Entry>,
}

/// Does this name say "a playlist"?
pub fn is_playlist(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [".m3u", ".m3u8", ".pls"]
        .iter()
        .any(|ext| name.ends_with(ext))
}

/// An `.m3u8` is UTF-8 by definition; the other two are in whatever the program that wrote
/// them was using.
pub fn is_utf8(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".m3u8")
}

/// Read a playlist. The name chooses between the two formats, and a file that opens with
/// `[playlist]` is a `.pls` whatever it is called.
pub fn parse(name: &str, text: &str) -> Playlist {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    if name.to_ascii_lowercase().ends_with(".pls")
        || first.trim().eq_ignore_ascii_case("[playlist]")
    {
        pls(text)
    } else {
        m3u(text)
    }
}

/// M3U: a path per line, with `#EXTINF:<seconds>,<title>` on the line above the ones that
/// have a title. Any other `#` line is a comment or a directive of somebody's player.
fn m3u(text: &str) -> Playlist {
    let mut list = Playlist::default();
    let mut pending: Option<(Option<u64>, Option<String>)> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('#') {
            if let Some(info) = strip_prefix_ignore_case(rest, "EXTINF:") {
                pending = Some(extinf(info));
            } else if let Some(name) = strip_prefix_ignore_case(rest, "PLAYLIST:") {
                let name = name.trim();
                if !name.is_empty() {
                    list.name = Some(name.to_string());
                }
            }
            continue;
        }
        let (seconds, title) = pending.take().unwrap_or((None, None));
        list.entries.push(Entry {
            title,
            seconds,
            target: line.to_string(),
        });
    }
    list
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// What follows `#EXTINF:`: the seconds, then — for the television lists — attributes such
/// as `tvg-id="x"`, then a comma and the title. The comma that matters is the first one
/// outside quotes, because an attribute's value may hold one.
fn extinf(info: &str) -> (Option<u64>, Option<String>) {
    let mut quoted = false;
    let comma = info.char_indices().find_map(|(i, c)| {
        if c == '"' {
            quoted = !quoted;
        }
        (c == ',' && !quoted).then_some(i)
    });
    let (head, title) = match comma {
        Some(i) => (&info[..i], info[i + 1..].trim()),
        None => (info, ""),
    };
    let number = head.split_whitespace().next().unwrap_or("");
    (
        seconds(number),
        (!title.is_empty()).then(|| title.to_string()),
    )
}

/// A length in seconds: a whole number, or the fraction HLS writes. Zero and below are
/// "unknown", which is how a stream is written.
fn seconds(text: &str) -> Option<u64> {
    let value: f64 = text.trim().parse().ok()?;
    (value.is_finite() && value >= 0.5).then(|| value.round() as u64)
}

/// PLS: an INI file whose keys carry the number of the entry — `File3`, `Title3`,
/// `Length3` — in any order.
fn pls(text: &str) -> Playlist {
    #[derive(Default)]
    struct Slot {
        file: Option<String>,
        title: Option<String>,
        seconds: Option<u64>,
    }
    let mut slots: BTreeMap<u32, Slot> = BTreeMap::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        let field = key.trim_end_matches(|c: char| c.is_ascii_digit());
        let Ok(number) = key[field.len()..].parse::<u32>() else {
            continue;
        };
        let slot = slots.entry(number).or_default();
        match field {
            "file" if !value.is_empty() => slot.file = Some(value.to_string()),
            "title" if !value.is_empty() => slot.title = Some(value.to_string()),
            "length" => slot.seconds = seconds(value),
            _ => {}
        }
    }
    Playlist {
        name: None,
        entries: slots
            .into_values()
            .filter_map(|slot| {
                Some(Entry {
                    target: slot.file?,
                    title: slot.title,
                    seconds: slot.seconds,
                })
            })
            .collect(),
    }
}

/// A length as a player shows it: `3:07`, and `1:02:05` from an hour up.
pub fn length(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Is this entry an address rather than a file: `http://…`, `rtsp://…`, `file://…`?
pub fn is_url(target: &str) -> bool {
    let Some((scheme, _)) = target.split_once("://") else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Is the local file an entry names there? Relative to `dir`, the playlist's own folder.
/// A playlist written on Windows separates with backslashes; off Windows those are tried
/// as separators when the name as written is not a file.
pub fn exists(dir: &Path, target: &str) -> bool {
    let at = |target: &str| -> PathBuf {
        let path = Path::new(target);
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            dir.join(path)
        }
    };
    if at(target).exists() {
        return true;
    }
    !cfg!(windows) && target.contains('\\') && at(&target.replace('\\', "/")).exists()
}

/// Text of the playlist's own, with every mark Markdown would read taken as itself: a
/// title is `Artist - Song [live]`, not a link, and `my_song_(1).mp3` is not emphasis.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        match c {
            '\n' | '\r' | '\u{2028}' | '\u{2029}' => out.push(' '),
            c if c.is_ascii_punctuation() => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

/// The playlist as Markdown, and how many of its local files are not there.
///
/// `dir` is the folder the playlist is in when it is a file on this disk; without one
/// nothing is looked for and nothing is marked.
pub fn to_markdown(list: &Playlist, dir: Option<&Path>) -> (String, usize) {
    let mut out = String::new();
    let mut missing = 0usize;
    if let Some(name) = &list.name {
        out.push_str(&format!("# {}\n\n", escape(name)));
    }
    for (n, entry) in list.entries.iter().enumerate() {
        let gone = dir.is_some_and(|dir| !is_url(&entry.target) && !exists(dir, &entry.target));
        if gone {
            missing += 1;
        }
        let mark = if gone {
            format!("{MISSING} ")
        } else {
            String::new()
        };
        let target = escape(&entry.target);
        let time = entry
            .seconds
            .map(|s| format!(" ({})", length(s)))
            .unwrap_or_default();
        // The number is the entry's place in the list; nine digits is what the renderer
        // takes for a list item, and a playlist under the size limit cannot reach them.
        let number = n + 1;
        match &entry.title {
            Some(title) => out.push_str(&format!(
                "{number}. **{}**{time}{BREAK}{mark}{target}\n",
                escape(title)
            )),
            None => out.push_str(&format!("{number}. {mark}{target}{time}\n")),
        }
    }
    (out, missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(text: &str, width: usize) -> Vec<String> {
        crate::markdown::render(text, width)
            .into_iter()
            .map(|l| l.text)
            .collect()
    }

    #[test]
    fn the_names_that_are_playlists() {
        assert!(is_playlist("mix.m3u"));
        assert!(is_playlist("MIX.M3U8"));
        assert!(is_playlist("radio.pls"));
        assert!(!is_playlist("notes.txt"));
        assert!(!is_playlist("m3u"));
        assert!(is_utf8("a.m3u8") && !is_utf8("a.m3u"));
    }

    #[test]
    fn an_extended_m3u_gives_titles_and_lengths_and_a_plain_one_gives_paths() {
        let text = "\u{feff}#EXTM3U\r\n#PLAYLIST:Road trip\r\n\r\n\
                    #EXTINF:187,First Band - Opening\r\nmusic/opening.mp3\r\n\
                    # a comment\r\n\
                    #extinf:-1 tvg-id=\"a,b\" group-title=\"News\",Radio One\r\n\
                    http://radio.example/stream\r\n\
                    bare.ogg\r\n\
                    #EXTINF:9.6,\r\nsegment.ts\r\n";
        let list = parse("trip.m3u", text);
        assert_eq!(list.name.as_deref(), Some("Road trip"));
        assert_eq!(
            list.entries,
            vec![
                Entry {
                    title: Some("First Band - Opening".into()),
                    seconds: Some(187),
                    target: "music/opening.mp3".into(),
                },
                Entry {
                    title: Some("Radio One".into()),
                    seconds: None,
                    target: "http://radio.example/stream".into(),
                },
                Entry {
                    title: None,
                    seconds: None,
                    target: "bare.ogg".into(),
                },
                Entry {
                    title: None,
                    seconds: Some(10),
                    target: "segment.ts".into(),
                },
            ]
        );
    }

    #[test]
    fn a_pls_is_read_by_its_numbered_keys_in_any_order() {
        let text = "[playlist]\nNumberOfEntries=3\n\
                    Title2=Second\nFile2=b.mp3\nLength2=65\n\
                    file1=http://radio.example/a\nTITLE1=Station\nLength1=-1\n\
                    Title7=No file for this one\n\
                    File10=c.mp3\nVersion=2\n";
        let list = parse("radio.pls", text);
        assert_eq!(
            list.entries,
            vec![
                Entry {
                    title: Some("Station".into()),
                    seconds: None,
                    target: "http://radio.example/a".into(),
                },
                Entry {
                    title: Some("Second".into()),
                    seconds: Some(65),
                    target: "b.mp3".into(),
                },
                Entry {
                    title: None,
                    seconds: None,
                    target: "c.mp3".into(),
                },
            ]
        );
        // The first line says what it is, whatever the name does.
        assert_eq!(parse("radio.m3u", text).entries.len(), 3);
    }

    #[test]
    fn a_length_reads_as_a_player_shows_it() {
        assert_eq!(length(7), "0:07");
        assert_eq!(length(187), "3:07");
        assert_eq!(length(3600), "1:00:00");
        assert_eq!(length(3725), "1:02:05");
    }

    #[test]
    fn an_address_is_told_from_a_path() {
        assert!(is_url("http://radio.example/stream"));
        assert!(is_url("rtsp://camera.example/1"));
        assert!(is_url("file:///music/a.mp3"));
        assert!(!is_url("C:\\Music\\a.mp3"));
        assert!(!is_url("music/a.mp3"));
        assert!(!is_url("what is ://this"));
    }

    #[test]
    fn the_list_is_numbered_with_title_length_and_place_and_the_missing_marked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("music")).unwrap();
        std::fs::write(dir.path().join("music").join("here.mp3"), b"x").unwrap();
        let text = "#EXTM3U\n\
                    #EXTINF:187,Band - Here [live]\nmusic/here.mp3\n\
                    #EXTINF:65,Gone *away*\nmusic/gone_for_good.mp3\n\
                    #EXTINF:-1,Radio\nhttp://radio.example/stream\n\
                    music\\here.mp3\n";
        let list = parse("mix.m3u", text);
        let (markdown, missing) = to_markdown(&list, Some(dir.path()));
        // The backslashed path is a file off Windows and on it.
        assert_eq!(missing, 1);
        assert_eq!(
            rendered(&markdown, 60),
            [
                "1. Band - Here [live] (3:07)",
                "   music/here.mp3",
                "2. Gone *away* (1:05)",
                "   ✗ music/gone_for_good.mp3",
                "3. Radio",
                "   http://radio.example/stream",
                "4. music\\here.mp3",
            ]
        );
        // With no folder to look in, nothing is looked for.
        let (markdown, missing) = to_markdown(&list, None);
        assert_eq!(missing, 0);
        assert!(!markdown.contains(MISSING));
    }

    #[test]
    fn a_name_of_its_own_is_the_heading_and_an_empty_list_is_nothing() {
        let list = parse("a.m3u", "#PLAYLIST:Sunday #1\nsong.mp3\n");
        let (markdown, _) = to_markdown(&list, None);
        let rows = rendered(&markdown, 40);
        assert_eq!(rows[0], "Sunday #1");
        assert_eq!(rows.last().map(String::as_str), Some("1. song.mp3"));
        assert_eq!(to_markdown(&parse("a.m3u", "#EXTM3U\n"), None).0, "");
    }
}
