//! A Windows shortcut (`.lnk`) laid out to be read (SPEC 05 §1.19).
//!
//! A shortcut is a small binary file in the format Microsoft documents as MS-SHLLINK: a
//! fixed header with the flags that say which parts follow, the target as the shell's list
//! of items, the target again as a path (*LinkInfo*), a few counted strings — the
//! description, the relative path, the folder to start in, the arguments, the icon — and
//! blocks of extra data, one of which holds the target with its `%variables%` unexpanded.
//! What somebody pressing `F3` on one wants to know is where it leads and how it starts
//! what it leads to, so that is what is written out, as a table of Markdown the viewer lays
//! out the way it lays out a playlist.
//!
//! Nothing in the file is trusted: every offset is checked against the bytes there are, a
//! string stops at the end of the file, and the whole of what is read is the first
//! [`LIMIT`] bytes — a real shortcut is a few kilobytes.

use crate::structure::Cur;

/// How much of a shortcut is read. The format has no part that needs more.
pub const LIMIT: usize = 256 * 1024;

/// The header's size and the class every shortcut names.
const HEADER: u32 = 0x4C;
const CLSID: [u8; 16] = [
    0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];

const HAS_ID_LIST: u32 = 0x1;
const HAS_LINK_INFO: u32 = 0x2;
const HAS_NAME: u32 = 0x4;
const HAS_RELATIVE_PATH: u32 = 0x8;
const HAS_WORKING_DIR: u32 = 0x10;
const HAS_ARGUMENTS: u32 = 0x20;
const HAS_ICON: u32 = 0x40;
const IS_UNICODE: u32 = 0x80;

/// Does this name say "a Windows shortcut"?
pub fn is_shortcut(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".lnk")
}

/// What a shortcut says.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// Where it leads, as a path: from *LinkInfo*, else the `%variable%` one with its
    /// variables as written, else the shell's item list read as far as it is a path.
    pub target: Option<String>,
    /// The target with `%variables%` in it, when the shortcut keeps one.
    pub target_unexpanded: Option<String>,
    pub arguments: Option<String>,
    pub working_dir: Option<String>,
    pub description: Option<String>,
    pub relative_path: Option<String>,
    /// The icon's file and its index in it.
    pub icon: Option<(String, i32)>,
    /// 1 normal, 3 maximised, 7 minimised.
    pub show: u32,
    /// The key that starts it, in the shell's form: a virtual key and the modifiers.
    pub hotkey: u16,
    /// The volume the target was on: its label, its kind and its serial number.
    pub volume: Option<(String, u32, u32)>,
    /// The share, when the target is on one.
    pub share: Option<String>,
    /// The target's size and its last write, as they were when the shortcut was made.
    pub size: u32,
    pub written: u64,
    /// Is the target a folder, by the attributes kept for it?
    pub directory: bool,
}

/// Read a shortcut. `None` when the bytes are not one.
pub fn parse(bytes: &[u8]) -> Option<Shortcut> {
    let bytes = &bytes[..bytes.len().min(LIMIT)];
    let mut c = Cur::new(bytes);
    if c.u32() != HEADER || c.take(16) != CLSID {
        return None;
    }
    let flags = c.u32();
    let attributes = c.u32();
    let _created = c.u64();
    let _accessed = c.u64();
    let written = c.u64();
    let size = c.u32();
    let icon_index = c.u32() as i32;
    let show = c.u32();
    let hotkey = c.u16();
    if c.short {
        return None;
    }
    let mut out = Shortcut {
        show,
        hotkey,
        size,
        written,
        directory: attributes & 0x10 != 0,
        ..Shortcut::default()
    };
    let mut at = HEADER as usize;
    let mut from_items = None;
    if flags & HAS_ID_LIST != 0 {
        let mut c = Cur::new(bytes);
        let len = c.seek(at).u16() as usize;
        from_items = id_list_path(bytes.get(at + 2..(at + 2 + len).min(bytes.len()))?);
        at += 2 + len;
    }
    if flags & HAS_LINK_INFO != 0 {
        let mut c = Cur::new(bytes);
        let len = c.seek(at).u32() as usize;
        if let Some(info) = bytes.get(at..at.saturating_add(len).min(bytes.len())) {
            link_info(info, &mut out);
        }
        at = at.saturating_add(len.max(4));
    }
    let unicode = flags & IS_UNICODE != 0;
    let mut string = |present: u32| -> Option<String> {
        if flags & present == 0 {
            return None;
        }
        let mut c = Cur::new(bytes);
        let count = c.seek(at).u16() as usize;
        let len = if unicode { count * 2 } else { count };
        let raw = bytes.get(at + 2..(at + 2 + len).min(bytes.len()))?;
        at += 2 + len;
        let text = if unicode { utf16(raw) } else { ansi(raw) };
        Some(text).filter(|t| !t.is_empty())
    };
    out.description = string(HAS_NAME);
    out.relative_path = string(HAS_RELATIVE_PATH);
    out.working_dir = string(HAS_WORKING_DIR);
    out.arguments = string(HAS_ARGUMENTS);
    out.icon = string(HAS_ICON).map(|path| (path, icon_index));
    extra_data(bytes.get(at..).unwrap_or(&[]), &mut out);
    if out.target.is_none() {
        out.target = out.target_unexpanded.clone().or(from_items);
    }
    Some(out)
}

/// Where a shortcut leads, for `Enter` on it.
pub fn target(bytes: &[u8]) -> Option<String> {
    parse(bytes)?.target
}

/// *LinkInfo*: the target as a local path on a volume, or as a path on a share.
fn link_info(info: &[u8], out: &mut Shortcut) {
    let mut c = Cur::new(info);
    let _size = c.u32();
    let header = c.u32() as usize;
    let flags = c.u32();
    let volume = c.u32() as usize;
    let base = c.u32() as usize;
    let network = c.u32() as usize;
    let suffix = c.u32() as usize;
    let (base_w, suffix_w) = if header >= 0x24 {
        (c.u32() as usize, c.u32() as usize)
    } else {
        (0, 0)
    };
    if c.short {
        return;
    }
    let suffix = if suffix_w != 0 {
        utf16_z(info, suffix_w)
    } else {
        ansi_z(info, suffix)
    };
    if flags & 1 != 0 {
        let base = if base_w != 0 {
            utf16_z(info, base_w)
        } else {
            ansi_z(info, base)
        };
        if !base.is_empty() {
            out.target = Some(join(&base, &suffix));
        }
        let mut v = Cur::new(info);
        v.seek(volume);
        let _len = v.u32();
        let kind = v.u32();
        let serial = v.u32();
        let label_at = v.u32() as usize;
        if !v.short {
            let label = if label_at == 0x14 {
                let mut w = Cur::new(info);
                let at = w.seek(volume + 0x10).u32() as usize;
                utf16_z(info, volume + at)
            } else {
                ansi_z(info, volume + label_at)
            };
            out.volume = Some((label, kind, serial));
        }
    }
    if flags & 2 != 0 {
        let mut n = Cur::new(info);
        n.seek(network);
        let _len = n.u32();
        let _flags = n.u32();
        let name_at = n.u32() as usize;
        if !n.short {
            let share = ansi_z(info, network + name_at);
            if !share.is_empty() {
                if out.target.is_none() {
                    out.target = Some(join(&share, &suffix));
                }
                out.share = Some(share);
            }
        }
    }
}

/// A base and a suffix, with one backslash between them.
fn join(base: &str, suffix: &str) -> String {
    if suffix.is_empty() {
        return base.to_string();
    }
    if base.ends_with('\\') {
        format!("{base}{suffix}")
    } else {
        format!("{base}\\{suffix}")
    }
}

/// The blocks of extra data: the one wanted is the target with its variables.
fn extra_data(bytes: &[u8], out: &mut Shortcut) {
    let mut at = 0usize;
    for _ in 0..64 {
        let mut c = Cur::new(bytes);
        let size = c.seek(at).u32() as usize;
        let signature = c.u32();
        if c.short || size < 8 {
            return;
        }
        if signature == 0xA000_0001 && size >= 0x314 {
            let block = &bytes[at..(at + size).min(bytes.len())];
            let wide = utf16_z(block, 8 + 260);
            let text = if wide.is_empty() {
                ansi_z(block, 8)
            } else {
                wide
            };
            if !text.is_empty() {
                out.target_unexpanded = Some(text);
            }
        }
        at = at.saturating_add(size);
    }
}

/// The shell's item list read as a path, as far as it is one: a drive, then folders and a
/// file by name. A list that starts anywhere else — the control panel, a phone — is not a
/// path, and gives `None`.
fn id_list_path(list: &[u8]) -> Option<String> {
    let mut at = 0usize;
    let mut path = String::new();
    for _ in 0..64 {
        let mut c = Cur::new(list);
        let size = c.seek(at).u16() as usize;
        if size < 3 || c.short {
            break;
        }
        let item = list.get(at..(at + size).min(list.len()))?;
        let kind = *item.get(2)?;
        match kind & 0x70 {
            // My Computer and the like: the root, nothing of the path.
            0x10 => {}
            0x20 => path = ansi_z(item, 3),
            0x30 => {
                let name = file_entry_name(item);
                if name.is_empty() || path.is_empty() {
                    return None;
                }
                if !path.ends_with('\\') {
                    path.push('\\');
                }
                path.push_str(&name);
            }
            _ => return None,
        }
        at += size;
    }
    Some(path).filter(|p| !p.is_empty())
}

/// A file entry's name: the long one from its extension block when it can be told, else the
/// short 8.3 one.
fn file_entry_name(item: &[u8]) -> String {
    let short = ansi_z(item, 0x0E);
    // The extension block follows the short name, which is padded to an even length.
    let after = 0x0E + short.len() + 1;
    let after = after + (after & 1);
    let Some(block) = item.get(after..) else {
        return short;
    };
    if block.len() < 8 || block[4..8] != [0x04, 0x00, 0xEF, 0xBE] {
        return short;
    }
    // Where the long name starts differs with the block's version; it is the first string
    // there that could be the name the short one was made from.
    let stem: String = short
        .split(['~', '.'])
        .next()
        .unwrap_or("")
        .chars()
        .take(6)
        .collect();
    for offset in (0x12..0x40).step_by(2) {
        let name = utf16_z(block, offset);
        if name.is_empty() || name.chars().any(char::is_control) {
            continue;
        }
        let folded: String = name
            .chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_uppercase)
            .collect();
        if folded.starts_with(&stem) {
            return name;
        }
    }
    short
}

fn utf16(raw: &[u8]) -> String {
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    String::from_utf16_lossy(&units)
}

/// A NUL-ended UTF-16 string at `at`, or nothing when it runs off the end.
fn utf16_z(bytes: &[u8], at: usize) -> String {
    let Some(rest) = bytes.get(at..) else {
        return String::new();
    };
    let units: Vec<u16> = rest
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .take_while(|u| *u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

/// Text in the machine's ANSI code page, which a shortcut does not name: Windows-1252 is the
/// guess that is right most often, and every byte is some character in it.
fn ansi(raw: &[u8]) -> String {
    encoding_rs::WINDOWS_1252
        .decode_without_bom_handling(raw)
        .0
        .into_owned()
}

fn ansi_z(bytes: &[u8], at: usize) -> String {
    let Some(rest) = bytes.get(at..) else {
        return String::new();
    };
    let end = rest.iter().position(|b| *b == 0).unwrap_or(rest.len());
    ansi(&rest[..end])
}

/// Text of the shortcut's own, with every mark Markdown would read taken as itself.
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

/// The key that starts the shortcut, as it is written on a menu.
fn hotkey_name(key: u16) -> Option<String> {
    let vk = (key & 0xFF) as u8;
    if vk == 0 {
        return None;
    }
    let mods = (key >> 8) as u8;
    let mut name = String::new();
    if mods & 2 != 0 {
        name.push_str("Ctrl+");
    }
    if mods & 4 != 0 {
        name.push_str("Alt+");
    }
    if mods & 1 != 0 {
        name.push_str("Shift+");
    }
    match vk {
        b'0'..=b'9' | b'A'..=b'Z' => name.push(vk as char),
        0x70..=0x87 => name.push_str(&format!("F{}", vk - 0x6F)),
        0x90 => name.push_str("NumLock"),
        0x91 => name.push_str("ScrollLock"),
        vk => name.push_str(&format!("0x{vk:02X}")),
    }
    Some(name)
}

/// A FILETIME — hundreds of nanoseconds since 1601 — as a date and a time in UTC.
fn filetime(ft: u64) -> Option<String> {
    let secs = (ft / 10_000_000).checked_sub(11_644_473_600)?;
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    // Days since 1970 to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    Some(format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    ))
}

/// The shortcut as Markdown: a title and a table of what it says, in the order the shell's
/// own *Properties* sheet asks it.
pub fn to_markdown(link: &Shortcut) -> String {
    let mut rows: Vec<(&str, String)> = Vec::new();
    let mut row = |name: &'static str, value: Option<String>| {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            rows.push((name, value));
        }
    };
    let kind = if link.directory { "folder" } else { "file" };
    row(
        "Target",
        link.target.as_ref().map(|t| format!("{t} ({kind})")),
    );
    if link.target_unexpanded != link.target {
        row("Target as written", link.target_unexpanded.clone());
    }
    row("Arguments", link.arguments.clone());
    row("Start in", link.working_dir.clone());
    row("Comment", link.description.clone());
    row("Relative path", link.relative_path.clone());
    row(
        "Icon",
        link.icon
            .as_ref()
            .map(|(path, index)| format!("{path}, {index}")),
    );
    row(
        "Run",
        Some(
            match link.show {
                3 => "maximised",
                7 => "minimised",
                _ => "normal window",
            }
            .to_string(),
        ),
    );
    row("Shortcut key", hotkey_name(link.hotkey));
    row(
        "Volume",
        link.volume.as_ref().map(|(label, kind, serial)| {
            let kind = match kind {
                2 => "removable",
                3 => "fixed",
                4 => "network",
                5 => "CD-ROM",
                6 => "RAM disk",
                _ => "unknown kind",
            };
            let label = if label.is_empty() { "no label" } else { label };
            format!(
                "{label} ({kind}, serial {:04X}-{:04X})",
                serial >> 16,
                serial & 0xFFFF
            )
        }),
    );
    row("Share", link.share.clone());
    if !link.directory && link.size > 0 {
        row("Target size", Some(format!("{} bytes", link.size)));
    }
    row("Target written", filetime(link.written));

    let mut out = String::from("# Shortcut\n\n| Property | Value |\n| --- | --- |\n");
    for (name, value) in rows {
        out.push_str(&format!("| {name} | {} |\n", escape(&value)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide_z(s: &str) -> Vec<u8> {
        let mut out: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
        out.extend([0, 0]);
        out
    }

    fn counted(s: &str) -> Vec<u8> {
        let mut out = (s.encode_utf16().count() as u16).to_le_bytes().to_vec();
        out.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
        out
    }

    /// A shortcut as Windows writes one to a program: header, an item list that names the
    /// same file, LinkInfo with the path on drive C, the strings, the variables block.
    fn sample(with_info: bool) -> Vec<u8> {
        let mut flags = HAS_ID_LIST | HAS_WORKING_DIR | HAS_ARGUMENTS | HAS_ICON | IS_UNICODE;
        flags |= HAS_NAME;
        if with_info {
            flags |= HAS_LINK_INFO;
        }
        let mut b = Vec::new();
        b.extend(HEADER.to_le_bytes());
        b.extend(CLSID);
        b.extend(flags.to_le_bytes());
        b.extend(0x20u32.to_le_bytes()); // an archive file
        b.extend(0u64.to_le_bytes());
        b.extend(0u64.to_le_bytes());
        // 2026-06-15 10:00:00 UTC
        let written = (1_781_517_600u64 + 11_644_473_600) * 10_000_000;
        b.extend(written.to_le_bytes());
        b.extend(12_345u32.to_le_bytes());
        b.extend(2i32.to_le_bytes());
        b.extend(3u32.to_le_bytes()); // maximised
        b.extend(((0x02u16 | 0x04) << 8 | u16::from(b'E')).to_le_bytes());
        b.extend([0u8; 10]);
        assert_eq!(b.len(), 0x4C);

        // Item list: My Computer, C:\, a folder with an extension block, the file.
        let mut items = Vec::new();
        let root = [0x14u8, 0x00, 0x1F, 0x50]
            .into_iter()
            .chain([0u8; 16])
            .collect::<Vec<_>>();
        items.extend(root);
        let mut drive = vec![0u8, 0, 0x2F];
        drive.extend(b"C:\\\0");
        drive.resize(25, 0);
        drive[0] = drive.len() as u8;
        items.extend(drive);
        let entry = |short: &str, long: &str, dir: bool| {
            let mut e = vec![0u8, 0, if dir { 0x31 } else { 0x32 }, 0];
            e.extend([0u8; 10]);
            e.extend(short.as_bytes());
            e.push(0);
            if e.len() % 2 == 1 {
                e.push(0);
            }
            let mut block = vec![0u8, 0, 9, 0, 0x04, 0x00, 0xEF, 0xBE];
            block.extend([0u8; 0x2E - 8]);
            block.extend(wide_z(long));
            block.extend([0u8; 2]);
            let n = block.len() as u16;
            block[..2].copy_from_slice(&n.to_le_bytes());
            e.extend(block);
            let n = e.len() as u16;
            e[..2].copy_from_slice(&n.to_le_bytes());
            e
        };
        items.extend(entry("PROGRA~1", "Program Files", true));
        items.extend(entry("TOOL~1.EXE", "Tool App.exe", false));
        items.extend([0, 0]);
        b.extend((items.len() as u16).to_le_bytes());
        b.extend(items);

        if with_info {
            let mut info = Vec::new();
            let header = 0x1Cu32;
            let volume_at = header;
            let mut volume = Vec::new();
            volume.extend(0u32.to_le_bytes());
            volume.extend(3u32.to_le_bytes());
            volume.extend(0x1234_ABCDu32.to_le_bytes());
            volume.extend(0x10u32.to_le_bytes());
            volume.extend(b"SYSTEM\0");
            let n = volume.len() as u32;
            volume[..4].copy_from_slice(&n.to_le_bytes());
            let base_at = volume_at + volume.len() as u32;
            let base = b"C:\\Program Files\\Tool App.exe\0";
            let suffix_at = base_at + base.len() as u32;
            info.extend(0u32.to_le_bytes());
            info.extend(header.to_le_bytes());
            info.extend(1u32.to_le_bytes());
            info.extend(volume_at.to_le_bytes());
            info.extend(base_at.to_le_bytes());
            info.extend(0u32.to_le_bytes());
            info.extend(suffix_at.to_le_bytes());
            info.extend(volume);
            info.extend(base);
            info.push(0);
            let n = info.len() as u32;
            info[..4].copy_from_slice(&n.to_le_bytes());
            b.extend(info);
        }
        b.extend(counted("Starts the tool"));
        b.extend(counted("C:\\Work"));
        b.extend(counted("--fast *.txt"));
        b.extend(counted("%SystemRoot%\\icons.dll"));
        b.extend(0u32.to_le_bytes());
        b
    }

    #[test]
    fn a_shortcut_says_where_it_leads_and_how() {
        let link = parse(&sample(true)).expect("a shortcut");
        assert_eq!(
            link.target.as_deref(),
            Some("C:\\Program Files\\Tool App.exe")
        );
        assert_eq!(link.arguments.as_deref(), Some("--fast *.txt"));
        assert_eq!(link.working_dir.as_deref(), Some("C:\\Work"));
        assert_eq!(link.description.as_deref(), Some("Starts the tool"));
        assert_eq!(link.icon, Some(("%SystemRoot%\\icons.dll".to_string(), 2)));
        assert_eq!(link.volume, Some(("SYSTEM".into(), 3, 0x1234_ABCD)));
        let md = to_markdown(&link);
        let text = crate::markdown::render(&md, 100)
            .into_iter()
            .map(|l| l.text)
            .collect::<Vec<_>>()
            .join("\n");
        for want in [
            "C:\\Program Files\\Tool App.exe (file)",
            "--fast *.txt",
            "maximised",
            "Ctrl+Alt+E",
            "SYSTEM (fixed, serial 1234-ABCD)",
            "12345 bytes",
            "2026-06-15 10:00:00 UTC",
        ] {
            assert!(text.contains(want), "{want} in\n{text}");
        }
    }

    #[test]
    fn without_link_info_the_item_list_is_the_target() {
        let link = parse(&sample(false)).expect("a shortcut");
        assert_eq!(
            link.target.as_deref(),
            Some("C:\\Program Files\\Tool App.exe")
        );
        assert_eq!(link.arguments.as_deref(), Some("--fast *.txt"));
    }

    #[test]
    fn what_is_not_a_shortcut_is_not_read() {
        assert_eq!(
            parse(b"not a shortcut at all, but long enough to be read"),
            None
        );
        let mut cut = sample(true);
        cut.truncate(0x30);
        assert_eq!(parse(&cut), None);
        // Cut anywhere after the header, it reads what is there and does not panic.
        let whole = sample(true);
        for len in 0x4C..whole.len() {
            let _ = parse(&whole[..len]);
        }
        assert!(is_shortcut("Tool.LNK"));
        assert!(!is_shortcut("tool.lnkx"));
    }
}
