//! The Windows event log, read the way the system's own tool reads it (SPEC 02 §14).
//!
//! Windows keeps what happened on the machine in *logs* — Application, System, Security,
//! Setup and several hundred more, one per component — and each log is a list of events: a
//! moment, a level, the provider that wrote it, a number and a message. This module asks
//! for the list of logs and for the latest events of one.
//!
//! **It is asked through `wevtutil`, as a program.** The event log has an API, and that API
//! wants a handle per query, a handle per event, a handle per publisher to render a message
//! with, and buffers sized by asking twice; `wevtutil` is on every Windows since Vista and
//! does all of that, and it is what an administrator would type. So there is no `unsafe`
//! here and no crate: `wevtutil el` for the logs, and `wevtutil qe <log> /rd:true /c:<n>
//! /f:RenderedXml` for the events — the XML of each event with a `RenderingInfo` element
//! after it, which is where the message is, already put together in the system's language.
//!
//! **Nothing is asked as anybody else.** The Security log is the administrator's, and a
//! program that is not run as one is told *access is denied*: that is reported as what it
//! is, and nothing here reaches for elevation.
//!
//! Only running the tool is Windows': what it prints is read by code that is the same
//! everywhere, which is how it is tested on a machine that has no event log.

use std::fmt;
use std::time::{Duration, SystemTime};

// The names the rest of the workspace knows these by, as the services have theirs.
pub use Error as EventLogError;
pub use Level as EventLevel;

/// Whether this system has an event log to show: the panel's row is there only where it is.
pub const AVAILABLE: bool = cfg!(windows);

/// The logs every Windows has and every administrator opens first, in the order the Event
/// Viewer's *Windows Logs* are thought of: what programs say, what the system says, who
/// logged on, and what setup did.
pub const CLASSIC: [&str; 4] = ["Application", "System", "Security", "Setup"];

/// How serious an event is, in the five words the Event Viewer uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Level {
    Critical,
    Error,
    Warning,
    /// The default: level 4, and level 0 too — *log always*, which is what the audit
    /// events of the Security log carry and what the Event Viewer shows as information.
    #[default]
    Information,
    Verbose,
}

impl Level {
    /// The level a number of the event's `Level` element stands for.
    pub fn from_number(n: u32) -> Level {
        match n {
            1 => Level::Critical,
            2 => Level::Error,
            3 => Level::Warning,
            5 => Level::Verbose,
            _ => Level::Information,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Level::Critical => "critical",
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Information => "information",
            Level::Verbose => "verbose",
        }
    }
}

/// One event, as the log has it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogEvent {
    /// Its number in its log, which is what tells two events apart. `0` when the log did
    /// not say.
    pub record: u64,
    /// When, as a moment; `None` when the log's own text for it could not be read.
    pub time: Option<SystemTime>,
    /// The same as the log wrote it (`2026-12-01T08:15:02.1234567Z`), for the card.
    pub time_text: String,
    pub level: Level,
    /// Who wrote it: the provider's name.
    pub provider: String,
    /// The event's number, which with the provider is what one searches for.
    pub id: u32,
    /// The log it is in.
    pub channel: String,
    pub computer: String,
    /// The account it happened as, as a SID, where the event names one.
    pub user: String,
    /// The task, the opcode and the keywords: in words where the system rendered them,
    /// and as the numbers the event carries where it did not.
    pub task: String,
    pub opcode: String,
    pub keywords: String,
    pub process: Option<u32>,
    pub thread: Option<u32>,
    /// The message, whole, with `\n` between its lines. Empty when the system could not
    /// put one together — the provider is gone, or its message file is.
    pub message: String,
    /// What the event carries besides: the named values of its `EventData`, or the leaves
    /// of its `UserData`, in the order they are written.
    pub data: Vec<(String, String)>,
}

impl LogEvent {
    /// What a row says of the event: the first line of its message, and for an event with
    /// no message the values it carries, which is all there is to tell it by.
    pub fn summary(&self) -> String {
        if let Some(line) = self.message.lines().map(str::trim).find(|l| !l.is_empty()) {
            return line.to_string();
        }
        self.data
            .iter()
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Why a log, or the list of them, could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// There is no event log on this system, or no `wevtutil` to ask it with.
    Unsupported,
    /// The system refused: the log is the administrator's.
    Denied,
    /// There is no log by that name.
    NotFound,
    /// Anything else, in the tool's own words.
    Failed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unsupported => write!(f, "no event log here"),
            Error::Denied => write!(f, "access denied"),
            Error::NotFound => write!(f, "no such log"),
            Error::Failed(what) => write!(f, "{what}"),
        }
    }
}

/// Every log the system has, in the order [`order_logs`] puts them.
pub fn logs() -> Result<Vec<String>, Error> {
    #[cfg(windows)]
    {
        Ok(order_logs(parse_logs(&run(&["el"])?)))
    }
    #[cfg(not(windows))]
    {
        Err(Error::Unsupported)
    }
}

/// The `count` most recent events of `log`, newest first.
pub fn events(log: &str, count: usize) -> Result<Vec<LogEvent>, Error> {
    // The name goes to a program as an argument of its own — no shell reads it — but a
    // name that starts like an option would be taken for one, and no log is called that.
    if !ok_log_name(log) {
        return Err(Error::NotFound);
    }
    #[cfg(windows)]
    {
        let count = format!("/c:{}", count.max(1));
        let text = run(&["qe", log, "/rd:true", &count, "/f:RenderedXml"])?;
        Ok(parse_events(&text))
    }
    #[cfg(not(windows))]
    {
        let _ = count;
        Err(Error::Unsupported)
    }
}

/// A log's name as `wevtutil el` prints one: `System`, `Windows PowerShell`,
/// `Microsoft-Windows-Kernel-PnP/Configuration`.
pub fn ok_log_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(['/', '-'])
        && !name.chars().any(|c| c.is_control() || c == '"')
}

/// Run `wevtutil` and read what it printed.
///
/// It is asked for Unicode (`/uni:true`), because without it the answer is in the
/// console's code page and a message in any language but English loses its accents. A
/// `wevtutil` that will not take the option is asked once more without it.
#[cfg(windows)]
fn run(args: &[&str]) -> Result<String, Error> {
    match run_once(args, true) {
        Err(Error::Failed(_)) => run_once(args, false),
        answer => answer,
    }
}

#[cfg(windows)]
fn run_once(args: &[&str], unicode: bool) -> Result<String, Error> {
    use std::process::{Command, Stdio};

    let mut command = Command::new("wevtutil");
    command.args(args).stdin(Stdio::null());
    if unicode {
        command.arg("/uni:true");
    }
    let out = match command.output() {
        Ok(out) => out,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(Error::Unsupported),
        Err(e) => return Err(Error::Failed(e.to_string())),
    };
    if out.status.success() {
        return Ok(decode(&out.stdout));
    }
    // What went wrong is on `stderr`, and on `stdout` for the versions that say it there.
    let mut said = decode(&out.stderr);
    if said.trim().is_empty() {
        said = decode(&out.stdout);
    }
    Err(refusal(out.status.code(), &said))
}

/// What a failed `wevtutil` meant, from the code it ended with and what it said.
///
/// The code is the system's own error number — 5 is *access is denied*, 15007 *the
/// specified channel could not be found* — and is asked first, because the words are in
/// the system's language and the number is not.
pub fn refusal(code: Option<i32>, said: &str) -> Error {
    let lower = said.to_lowercase();
    if code == Some(5) || lower.contains("access is denied") {
        return Error::Denied;
    }
    if matches!(code, Some(2) | Some(15007)) || lower.contains("could not be found") {
        return Error::NotFound;
    }
    let line = said.lines().map(str::trim).find(|l| !l.is_empty());
    Error::Failed(match (line, code) {
        (Some(line), _) => line.to_string(),
        (None, Some(code)) => format!("wevtutil ended with {code}"),
        (None, None) => "wevtutil was stopped".to_string(),
    })
}

/// What `wevtutil` printed, as text: UTF-16 where it was asked for Unicode and gave it —
/// with a byte order mark, or told by the zero that is every other byte of such text —
/// and otherwise read as UTF-8, with whatever is not UTF-8 replaced.
pub fn decode(bytes: &[u8]) -> String {
    let wide = |bytes: &[u8]| -> String {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    };
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return wide(rest);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    // Text that is mostly Latin has a zero in every second byte when it is UTF-16, and
    // none at all when it is anything else.
    let head = &bytes[..bytes.len().min(512)];
    let zeros = head
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| pair[1] == 0)
        .count();
    if head.len() >= 2 && zeros * 4 >= head.len() {
        return wide(bytes);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// The names `wevtutil el` prints, one a line.
pub fn parse_logs(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| line.trim().trim_start_matches('\u{feff}'))
        .filter(|line| ok_log_name(line))
        .map(str::to_string)
        .collect()
}

/// The logs in the order the panel shows them: the [`CLASSIC`] four first, in their own
/// order, then every other by name, capitals and small letters together. A name written
/// twice is kept once.
pub fn order_logs(mut logs: Vec<String>) -> Vec<String> {
    let rank = |name: &str| {
        CLASSIC
            .iter()
            .position(|c| c.eq_ignore_ascii_case(name))
            .unwrap_or(CLASSIC.len())
    };
    logs.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| a.to_lowercase().cmp(&b.to_lowercase()))
            .then_with(|| a.cmp(b))
    });
    logs.dedup();
    logs
}

/// Whether a log is one of the [`CLASSIC`] four.
pub fn is_classic(log: &str) -> bool {
    CLASSIC.iter().any(|c| c.eq_ignore_ascii_case(log))
}

// ── the XML ─────────────────────────────────────────────────────────────────────────────

/// One piece of an XML text: a tag that opens, one that closes, or the text between.
#[derive(Debug, PartialEq, Eq)]
enum Piece<'a> {
    /// `<Name attributes>`; `empty` for `<Name/>`, which opens and closes at once.
    Open {
        name: &'a str,
        attrs: &'a str,
        empty: bool,
    },
    Close(&'a str),
    /// Text as it is written, entities and all; `raw` for a `CDATA` section, which has
    /// none.
    Text {
        text: &'a str,
        raw: bool,
    },
}

/// A name without its namespace prefix.
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// The pieces of an XML text, in order. Comments, processing instructions and the
/// document type are passed over, and a text that stops in the middle of a tag ends
/// there: what was read before it is still what it was.
fn pieces(xml: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = xml;
    while !rest.is_empty() {
        let Some(at) = rest.find('<') else {
            out.push(Piece::Text {
                text: rest,
                raw: false,
            });
            break;
        };
        if at > 0 {
            out.push(Piece::Text {
                text: &rest[..at],
                raw: false,
            });
        }
        rest = &rest[at..];
        if let Some(body) = rest.strip_prefix("<![CDATA[") {
            let Some(end) = body.find("]]>") else { break };
            out.push(Piece::Text {
                text: &body[..end],
                raw: true,
            });
            rest = &body[end + 3..];
        } else if let Some(body) = rest.strip_prefix("<!--") {
            let Some(end) = body.find("-->") else { break };
            rest = &body[end + 3..];
        } else if rest.starts_with("<?") || rest.starts_with("<!") {
            let Some(end) = rest.find('>') else { break };
            rest = &rest[end + 1..];
        } else {
            // The end of the tag is the first `>` that is not inside a quoted value.
            let mut quote = None;
            let end = rest.char_indices().find_map(|(i, c)| match quote {
                Some(q) if c == q => {
                    quote = None;
                    None
                }
                Some(_) => None,
                None if c == '"' || c == '\'' => {
                    quote = Some(c);
                    None
                }
                None if c == '>' => Some(i),
                None => None,
            });
            let Some(end) = end else { break };
            let tag = &rest[1..end];
            rest = &rest[end + 1..];
            if let Some(name) = tag.strip_prefix('/') {
                out.push(Piece::Close(local(name.trim())));
            } else {
                let (tag, empty) = match tag.strip_suffix('/') {
                    Some(tag) => (tag, true),
                    None => (tag, false),
                };
                let split = tag.find(char::is_whitespace).unwrap_or(tag.len());
                out.push(Piece::Open {
                    name: local(&tag[..split]),
                    attrs: &tag[split..],
                    empty,
                });
            }
        }
    }
    out
}

/// One attribute of a tag, by name: `Name='value'` or `Name="value"`.
fn attr(attrs: &str, want: &str) -> Option<String> {
    let mut rest = attrs.trim_start();
    while !rest.is_empty() {
        let eq = rest.find('=')?;
        let name = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let body = &after[1..];
        let end = body.find(quote)?;
        if local(name) == want {
            return Some(unescape(&body[..end]));
        }
        rest = body[end + 1..].trim_start();
    }
    None
}

/// Text with its entities read: the five XML has, and a character by its number.
fn unescape(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let known = rest.find(';').filter(|end| *end <= 10).and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => {
                    let number = name.strip_prefix('#')?;
                    let code = match number.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => number.parse().ok()?,
                    };
                    char::from_u32(code)
                }
            };
            c.map(|c| (c, end))
        });
        match known {
            Some((c, end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            // An ampersand that starts nothing is an ampersand.
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A message as the panel and the card keep it: `\n` between its lines whatever the log
/// had there, and nothing at either end.
fn tidy(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .to_string()
}

/// A moment the log wrote as `2026-12-01T08:15:02.1234567Z` — always in UTC, to a tenth of
/// a microsecond. `None` for anything that is not that.
pub fn parse_time(text: &str) -> Option<SystemTime> {
    let text = text.trim().trim_end_matches('Z');
    let (date, clock) = text.split_once('T')?;
    let mut ymd = date.split('-').map(|p| p.parse::<i64>().ok());
    let (year, month, day) = (ymd.next()??, ymd.next()??, ymd.next()??);
    let (clock, fraction) = clock.split_once('.').unwrap_or((clock, ""));
    let mut hms = clock.split(':').map(|p| p.parse::<u64>().ok());
    let (hour, minute, second) = (hms.next()??, hms.next()??, hms.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    // Days since 1970 from a date of the Gregorian calendar, by the count of whole
    // 400-year eras: the arithmetic every such conversion comes down to.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    let days = u64::try_from(days).ok()?;
    let digits: String = fraction.chars().take(9).collect();
    let nanos = match digits.is_empty() {
        true => 0,
        false => digits.parse::<u32>().ok()? * 10u32.pow(9 - digits.len() as u32),
    };
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    Some(SystemTime::UNIX_EPOCH + Duration::new(seconds, nanos))
}

/// The events in what `wevtutil qe … /f:RenderedXml` printed, in the order they are there.
///
/// Each is an `Event` element — one after another, with no element around them unless
/// one was asked for — holding `System` (who, when, how serious), `EventData` or
/// `UserData` (what it carries) and `RenderingInfo` (the message and the names of its
/// level, task, opcode and keywords, in the system's language). Plain `/f:xml` is the
/// same without the last, and is read as an event with no message.
pub fn parse_events(xml: &str) -> Vec<LogEvent> {
    let mut events = Vec::new();
    // The elements we are inside of, from `Event` down, and the text of the innermost.
    let mut path: Vec<&str> = Vec::new();
    let mut text = String::new();
    let mut event: Option<LogEvent> = None;
    // The `Name` of the `Data` element being read.
    let mut data_name: Option<String> = None;
    // The names the system rendered, which replace the numbers where they are there.
    let mut rendered_keywords: Vec<String> = Vec::new();

    for piece in pieces(xml) {
        match piece {
            Piece::Text { text: t, raw } => {
                if event.is_some() {
                    if raw {
                        text.push_str(t);
                    } else {
                        text.push_str(&unescape(t));
                    }
                }
            }
            Piece::Open { name, attrs, empty } => {
                if event.is_none() {
                    if name != "Event" {
                        continue;
                    }
                    event = Some(LogEvent::default());
                    path.clear();
                    rendered_keywords.clear();
                }
                path.push(name);
                text.clear();
                let Some(e) = event.as_mut() else { continue };
                match path.as_slice() {
                    ["Event", "System", "Provider"] => {
                        e.provider = attr(attrs, "Name")
                            .or_else(|| attr(attrs, "EventSourceName"))
                            .unwrap_or_default();
                    }
                    ["Event", "System", "TimeCreated"] => {
                        e.time_text = attr(attrs, "SystemTime").unwrap_or_default();
                        e.time = parse_time(&e.time_text);
                    }
                    ["Event", "System", "Execution"] => {
                        e.process = attr(attrs, "ProcessID").and_then(|v| v.parse().ok());
                        e.thread = attr(attrs, "ThreadID").and_then(|v| v.parse().ok());
                    }
                    ["Event", "System", "Security"] => {
                        e.user = attr(attrs, "UserID").unwrap_or_default();
                    }
                    ["Event", "EventData", "Data"] => {
                        data_name = Some(attr(attrs, "Name").unwrap_or_default());
                    }
                    _ => {}
                }
                if empty {
                    close(
                        &mut path,
                        &mut text,
                        &mut event,
                        &mut data_name,
                        &mut rendered_keywords,
                        &mut events,
                    );
                }
            }
            Piece::Close(name) => {
                // A closing tag that closes nothing we opened is not ours to act on.
                if event.is_none() || path.last() != Some(&name) {
                    continue;
                }
                close(
                    &mut path,
                    &mut text,
                    &mut event,
                    &mut data_name,
                    &mut rendered_keywords,
                    &mut events,
                );
            }
        }
    }
    events
}

/// The innermost element ends: what it held goes where its place in the event says.
fn close(
    path: &mut Vec<&str>,
    text: &mut String,
    event: &mut Option<LogEvent>,
    data_name: &mut Option<String>,
    rendered_keywords: &mut Vec<String>,
    events: &mut Vec<LogEvent>,
) {
    let held = std::mem::take(text);
    let Some(e) = event.as_mut() else { return };
    let value = held.trim();
    match path.as_slice() {
        ["Event"] => {
            if !rendered_keywords.is_empty() {
                e.keywords = rendered_keywords.join(", ");
            }
            events.extend(event.take());
            path.clear();
            return;
        }
        ["Event", "System", "EventID"] => e.id = value.parse().unwrap_or(0),
        ["Event", "System", "Level"] => {
            e.level = Level::from_number(value.parse().unwrap_or(4));
        }
        ["Event", "System", "Task"] => e.task = value.to_string(),
        ["Event", "System", "Opcode"] => e.opcode = value.to_string(),
        ["Event", "System", "Keywords"] => e.keywords = value.to_string(),
        ["Event", "System", "EventRecordID"] => e.record = value.parse().unwrap_or(0),
        ["Event", "System", "Channel"] => e.channel = value.to_string(),
        ["Event", "System", "Computer"] => e.computer = value.to_string(),
        ["Event", "EventData", "Data"] => {
            let name = data_name.take().unwrap_or_default();
            e.data.push((name, tidy(&held)));
        }
        ["Event", "EventData", "Binary"] if !value.is_empty() => {
            e.data.push(("Binary".to_string(), value.to_string()));
        }
        // `UserData` is the provider's own element with its own children: each one that
        // holds text is a value by the name of its tag.
        ["Event", "UserData", _, .., leaf] if !value.is_empty() => {
            e.data.push((leaf.to_string(), tidy(&held)));
        }
        ["Event", "RenderingInfo", "Message"] => e.message = tidy(&held),
        // The names replace the numbers only where the system had a name to give.
        ["Event", "RenderingInfo", "Task"] if !value.is_empty() => e.task = value.to_string(),
        ["Event", "RenderingInfo", "Opcode"] if !value.is_empty() => {
            e.opcode = value.to_string();
        }
        ["Event", "RenderingInfo", "Keywords", "Keyword"] if !value.is_empty() => {
            rendered_keywords.push(value.to_string());
        }
        _ => {}
    }
    path.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three events as `wevtutil qe System /rd:true /c:3 /f:RenderedXml` prints them: one
    /// after another on a line each, single quotes around the attributes, the message in
    /// `RenderingInfo`. The names and numbers are made up; the shape is the tool's.
    const RENDERED: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><Provider Name='Service Control Manager' Guid='{555908d1-a6d7-4695-8e1e-26931d2012f4}' \
EventSourceName='Service Control Manager'/><EventID Qualifiers='49152'>7034</EventID>\
<Version>0</Version><Level>2</Level><Task>0</Task><Opcode>0</Opcode>\
<Keywords>0x8080000000000000</Keywords><TimeCreated SystemTime='2026-12-01T08:15:02.1234567Z'/>\
<EventRecordID>48211</EventRecordID><Correlation/><Execution ProcessID='812' ThreadID='4404'/>\
<Channel>System</Channel><Computer>EXAMPLE-PC</Computer><Security/></System>\
<EventData><Data Name='param1'>Print Spooler</Data><Data Name='param2'>1</Data>\
<Binary>530070006F006F006C00650072000000</Binary></EventData>\
<RenderingInfo Culture='en-US'><Message>The Print Spooler service terminated unexpectedly.  \
It has done this 1 time(s).</Message><Level>Error</Level><Task></Task><Opcode></Opcode>\
<Channel></Channel><Provider>Microsoft-Windows-Service Control Manager</Provider>\
<Keywords><Keyword>Classic</Keyword></Keywords></RenderingInfo></Event>\r\n\
<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><Provider Name='Microsoft-Windows-Kernel-General' \
Guid='{a68ca8b7-004f-d7b6-a698-07e2de0f1f5d}'/><EventID>16</EventID><Version>0</Version>\
<Level>4</Level><Task>0</Task><Opcode>0</Opcode><Keywords>0x8000000000000000</Keywords>\
<TimeCreated SystemTime='2026-12-01T08:14:40.0000000Z'/><EventRecordID>48210</EventRecordID>\
<Correlation/><Execution ProcessID='4' ThreadID='372'/><Channel>System</Channel>\
<Computer>EXAMPLE-PC</Computer><Security UserID='S-1-5-18'/></System>\
<EventData><Data Name='HiveNameLength'>31</Data>\
<Data Name='HiveName'>\\??\\C:\\Users\\example\\ntuser.dat</Data><Data Name='Empty'/>\
</EventData><RenderingInfo Culture='en-US'><Message>The access history in hive \
\\??\\C:\\Users\\example\\ntuser.dat was cleared updating 12 keys &amp; creating 3 &lt;modified&gt; pages.\r\n\
\r\nSecond paragraph.</Message><Level>Information</Level><Task>None</Task><Opcode>Info</Opcode>\
<Channel>System</Channel><Provider>Microsoft-Windows-Kernel-General</Provider>\
<Keywords></Keywords></RenderingInfo></Event>\r\n\
<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><Provider Name='ExampleLegacySource'/><EventID Qualifiers='0'>1000</EventID>\
<Level>3</Level><Task>2</Task><Keywords>0x80000000000000</Keywords>\
<TimeCreated SystemTime='2026-11-30T23:59:59.0000000Z'/><EventRecordID>48209</EventRecordID>\
<Channel>System</Channel><Computer>EXAMPLE-PC</Computer><Security/></System>\
<EventData><Data>first string</Data><Data>second string</Data></EventData></Event>\r\n";

    #[test]
    fn rendered_xml_is_read_into_events_newest_first_as_it_was_written() {
        let events = parse_events(RENDERED);
        assert_eq!(events.len(), 3);
        let first = &events[0];
        assert_eq!(first.record, 48211);
        assert_eq!(first.provider, "Service Control Manager");
        assert_eq!(first.id, 7034);
        assert_eq!(first.level, Level::Error);
        assert_eq!(first.channel, "System");
        assert_eq!(first.computer, "EXAMPLE-PC");
        assert_eq!(first.user, "");
        assert_eq!(first.process, Some(812));
        assert_eq!(first.thread, Some(4404));
        assert_eq!(first.time_text, "2026-12-01T08:15:02.1234567Z");
        assert_eq!(
            first.message,
            "The Print Spooler service terminated unexpectedly.  It has done this 1 time(s)."
        );
        // The rendered keyword replaces the number; the task and the opcode were rendered
        // as nothing, so their numbers stay.
        assert_eq!(first.keywords, "Classic");
        assert_eq!(first.task, "0");
        assert_eq!(first.opcode, "0");
        assert_eq!(
            first.data,
            vec![
                ("param1".to_string(), "Print Spooler".to_string()),
                ("param2".to_string(), "1".to_string()),
                (
                    "Binary".to_string(),
                    "530070006F006F006C00650072000000".to_string()
                ),
            ]
        );
    }

    #[test]
    fn a_message_keeps_its_lines_and_loses_its_entities() {
        let events = parse_events(RENDERED);
        let second = &events[1];
        assert_eq!(second.level, Level::Information);
        assert_eq!(second.user, "S-1-5-18");
        assert_eq!(second.task, "None");
        assert_eq!(second.opcode, "Info");
        // No keyword was rendered: the number the event carries is what there is.
        assert_eq!(second.keywords, "0x8000000000000000");
        assert_eq!(
            second.message,
            "The access history in hive \\??\\C:\\Users\\example\\ntuser.dat was cleared \
             updating 12 keys & creating 3 <modified> pages.\n\nSecond paragraph."
        );
        assert_eq!(
            second.summary(),
            "The access history in hive \\??\\C:\\Users\\example\\ntuser.dat was cleared \
             updating 12 keys & creating 3 <modified> pages."
        );
        // A value written as an empty element is a value that is empty.
        assert_eq!(second.data[2], ("Empty".to_string(), String::new()));
    }

    #[test]
    fn an_event_nobody_could_render_is_told_by_what_it_carries() {
        let events = parse_events(RENDERED);
        let third = &events[2];
        assert_eq!(third.level, Level::Warning);
        assert_eq!(third.provider, "ExampleLegacySource");
        assert_eq!(third.message, "");
        assert_eq!(third.summary(), "first string, second string");
        assert_eq!(third.process, None);
    }

    #[test]
    fn user_data_and_a_root_element_and_double_quotes_are_read_too() {
        // What `/e:Events` puts around the events, an XML declaration, attributes in
        // double quotes and a provider that writes `UserData` instead of `EventData`.
        let xml = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<Events>\n\
<Event xmlns=\"http://schemas.microsoft.com/win/2004/08/events/event\"><System>\
<Provider Name=\"Microsoft-Windows-Eventlog\" Guid=\"{fc65ddd8-d6ef-4962-83d5-6e5cfe9ce148}\"/>\
<EventID>104</EventID><Level>4</Level><TimeCreated SystemTime=\"2026-12-01T10:00:00.5Z\"/>\
<EventRecordID>7</EventRecordID><Channel>System</Channel><Computer>EXAMPLE-PC</Computer>\
<Security UserID=\"S-1-5-21-1-2-3-1001\"/></System>\
<UserData><LogFileCleared xmlns=\"http://manifests.microsoft.com/win/2004/08/windows/eventlog\">\
<SubjectUserName>example</SubjectUserName><Channel>Setup</Channel><BackupPath></BackupPath>\
</LogFileCleared></UserData>\
<RenderingInfo Culture=\"en-US\"><Message><![CDATA[The Setup log file was cleared <now>.]]></Message>\
<Level>Information</Level></RenderingInfo></Event>\n</Events>\n";
        let events = parse_events(xml);
        assert_eq!(events.len(), 1);
        let e = &events[0];
        assert_eq!(e.provider, "Microsoft-Windows-Eventlog");
        assert_eq!(e.id, 104);
        assert_eq!(e.message, "The Setup log file was cleared <now>.");
        assert_eq!(
            e.data,
            vec![
                ("SubjectUserName".to_string(), "example".to_string()),
                ("Channel".to_string(), "Setup".to_string()),
            ]
        );
        // The channel of the event is the one `System` names, not the one in its data.
        assert_eq!(e.channel, "System");
    }

    #[test]
    fn the_levels_are_the_five_the_event_viewer_has() {
        assert_eq!(Level::from_number(1), Level::Critical);
        assert_eq!(Level::from_number(2), Level::Error);
        assert_eq!(Level::from_number(3), Level::Warning);
        assert_eq!(Level::from_number(4), Level::Information);
        assert_eq!(Level::from_number(5), Level::Verbose);
        // The audit events of the Security log are level 0, shown as information.
        assert_eq!(Level::from_number(0), Level::Information);
    }

    #[test]
    fn what_is_cut_short_or_not_xml_gives_what_was_whole() {
        assert!(parse_events("").is_empty());
        assert!(parse_events("Access is denied.\r\n").is_empty());
        // The second event stops in the middle of a tag: the first is still there.
        let cut = &RENDERED[..RENDERED.find("</Event>").unwrap() + 8 + 40];
        let events = parse_events(cut);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, 7034);
        // A `>` inside a quoted value does not end the tag.
        let tricky = "<Event><System><Provider Name='a>b'/><EventID>1</EventID></System></Event>";
        assert_eq!(parse_events(tricky)[0].provider, "a>b");
    }

    #[test]
    fn the_time_of_an_event_is_a_moment_in_utc() {
        let at = |text: &str| {
            parse_time(text).map(|t| {
                t.duration_since(SystemTime::UNIX_EPOCH)
                    .expect("after 1970")
            })
        };
        assert_eq!(at("1970-01-01T00:00:00Z"), Some(Duration::ZERO));
        assert_eq!(
            at("2000-03-01T00:00:00.0000000Z"),
            Some(Duration::from_secs(951_868_800))
        );
        // A leap day, and the fraction to the hundred nanoseconds the log keeps.
        assert_eq!(
            at("2024-02-29T12:34:56.1234567Z"),
            Some(Duration::new(1_709_210_096, 123_456_700))
        );
        assert_eq!(
            at("2026-12-01T08:15:02.1234567Z"),
            Some(Duration::new(1_796_112_902, 123_456_700))
        );
        assert_eq!(at("yesterday"), None);
        assert_eq!(at("2026-13-01T00:00:00Z"), None);
        assert_eq!(at(""), None);
    }

    #[test]
    fn the_list_of_logs_puts_the_four_everybody_opens_first() {
        let printed = "\u{feff}Windows PowerShell\r\nSystem\r\nMicrosoft-Windows-Kernel-PnP/Configuration\r\n\
Application\r\nHardwareEvents\r\nSetup\r\nSecurity\r\n\r\nInternet Explorer\r\nSystem\r\n";
        let logs = order_logs(parse_logs(printed));
        assert_eq!(
            logs,
            vec![
                "Application",
                "System",
                "Security",
                "Setup",
                "HardwareEvents",
                "Internet Explorer",
                "Microsoft-Windows-Kernel-PnP/Configuration",
                "Windows PowerShell",
            ]
        );
        assert!(is_classic("Security"));
        assert!(!is_classic("HardwareEvents"));
    }

    #[test]
    fn a_name_that_would_be_read_as_an_option_is_not_a_log() {
        assert!(ok_log_name("Microsoft-Windows-TaskScheduler/Operational"));
        assert!(ok_log_name("Key Management Service"));
        assert!(!ok_log_name(""));
        assert!(!ok_log_name("/c:1"));
        assert!(!ok_log_name("-x"));
        assert!(!ok_log_name("a\"b"));
        assert_eq!(events("/rd:true", 5), Err(Error::NotFound));
    }

    #[test]
    fn a_refusal_is_told_by_its_number_before_its_words() {
        // The Security log, asked for without administrator rights.
        assert_eq!(
            refusal(
                Some(5),
                "Failed to read events from event log Security.\r\nAccess is denied.\r\n"
            ),
            Error::Denied
        );
        // The same in a system whose words are not English: the number says it.
        assert_eq!(refusal(Some(5), "Accesso negato.\r\n"), Error::Denied);
        // And where only the words are left to go by.
        assert_eq!(refusal(Some(1), "Access is denied."), Error::Denied);
        assert_eq!(
            refusal(
                Some(15007),
                "Failed to open event query.\r\nThe specified channel could not be found.\r\n"
            ),
            Error::NotFound
        );
        assert_eq!(
            refusal(Some(87), "\r\nInvalid option uni.\r\n"),
            Error::Failed("Invalid option uni.".to_string())
        );
        assert_eq!(
            refusal(Some(13), ""),
            Error::Failed("wevtutil ended with 13".to_string())
        );
    }

    #[test]
    fn unicode_output_is_read_with_or_without_its_mark() {
        let wide = |text: &str, mark: bool| -> Vec<u8> {
            let mut out = if mark { vec![0xFF, 0xFE] } else { Vec::new() };
            for unit in text.encode_utf16() {
                out.extend(unit.to_le_bytes());
            }
            out
        };
        let text = "Application\r\nSistema è pronto\r\n";
        assert_eq!(decode(&wide(text, true)), text);
        assert_eq!(decode(&wide(text, false)), text);
        assert_eq!(decode(text.as_bytes()), text);
        assert_eq!(decode(b"\xEF\xBB\xBFSystem\r\n"), "System\r\n");
        assert_eq!(decode(b""), "");
        // The whole way: what the tool printed in UTF-16 becomes events.
        let events = parse_events(&decode(&wide(RENDERED, true)));
        assert_eq!(events.len(), 3);
    }

    #[test]
    fn where_there_is_no_event_log_the_answer_says_so() {
        if AVAILABLE {
            return;
        }
        assert_eq!(logs(), Err(Error::Unsupported));
        assert_eq!(events("System", 10), Err(Error::Unsupported));
    }
}
