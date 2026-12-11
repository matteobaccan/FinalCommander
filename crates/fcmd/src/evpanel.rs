//! The Windows event log in a panel (SPEC 02 §14): `Alt+F1` → *Event log*.
//!
//! The logs are folders and the events are rows. The panel opens on the four logs every
//! Windows has — Application, System, Security, Setup — and one folder more, *Other logs*,
//! which holds the several hundred a component each keeps: listed flat they would bury
//! the four one came for. `Enter` on a log lists its latest events, newest first; `Enter`
//! or `F3` on an event shows it whole, `F5` writes it as a text file into the other
//! panel's folder, and `Ctrl+R` asks the log again. Nothing here clears a log or writes
//! to one.
//!
//! **A list panel, as the registry is, and for the same reason**: the rows are not files,
//! and the keys that copy, move and delete files must not be handed them. Where the panel
//! is — the logs, the other logs, or one log — is its title, so a tab, the other side and
//! a swap of the two all keep working without anything here knowing about them.
//!
//! **The log is asked on a worker.** `wevtutil` takes its time over five hundred rendered
//! events, and the panels go on answering while it does: `Enter` queues a
//! [`Request::EventLog`], and the list appears when the [`Event::LogAnswered`] comes back. A
//! log this user may not read — Security, without administrator rights — comes back as a
//! sentence on the status line, and the panel stays where it was.

use std::collections::HashMap;
use std::path::PathBuf;

use fcmd_platform::eventlog::{self, EventLevel, EventLogError, LogEvent};

use super::*;

/// The row of the change-drive dialog this panel is, and what its panels answer to.
pub(super) const ORIGIN: &str = ":events";

/// How many events of a log are listed: its most recent ones. Enough to hold the day one
/// is looking for on a busy System log, and few enough that the tool answers in a moment.
pub(super) const SHOWN: usize = 500;

/// One thing asked about the event log, for the worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvAsk {
    /// The names of the logs.
    Logs,
    /// The latest events of one log.
    Events { log: String },
    /// Write these texts to these files: events, copied out.
    Save { files: Vec<(PathBuf, String)> },
}

/// What came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvDone {
    Logs(Result<Vec<String>, EventLogError>),
    Events {
        log: String,
        result: Result<Vec<LogEvent>, EventLogError>,
    },
    /// How many files were written, or why one was not.
    Saved(Result<usize, String>),
}

/// The work, off the UI thread: the system's own log asked, or the files written.
pub fn perform(ask: EvAsk) -> EvDone {
    match ask {
        EvAsk::Logs => EvDone::Logs(eventlog::logs()),
        EvAsk::Events { log } => {
            let result = eventlog::events(&log, SHOWN);
            EvDone::Events { log, result }
        }
        EvAsk::Save { files } => EvDone::Saved(save(&files)),
    }
}

/// Each text to its file. A name that is taken is not written over: the file gets a
/// number after its name instead, as a second copy of anything does.
fn save(files: &[(PathBuf, String)]) -> Result<usize, String> {
    use std::io::Write;

    for (file, text) in files {
        let stem = file.file_stem().unwrap_or_default().to_string_lossy();
        let mut target = file.clone();
        let mut again = 2;
        let mut out = loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
            {
                Ok(out) => break out,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && again < 1000 => {
                    target = file.with_file_name(format!("{stem}-{again}.txt"));
                    again += 1;
                }
                Err(e) => return Err(format!("{}: {e}", target.display())),
            }
        };
        out.write_all(text.as_bytes())
            .map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(files.len())
}

/// Where an event-log panel is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum EvPlace {
    /// The four logs and the folder of the others.
    Top,
    /// Every other log.
    Others,
    /// One log's events.
    Log(String),
}

/// The row under the cursor of an event-log panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum EvRow {
    Up,
    /// The folder of the other logs.
    Others,
    Log(String),
    /// An event, by its record number in the log the panel is on.
    Event(u64),
}

/// What the session keeps about the event log.
pub(super) struct EvSession {
    /// Whether there is an event log here at all: the row in the drive menu exists only
    /// where there is.
    pub(super) available: bool,
    /// The logs, as last read.
    logs: Vec<String>,
    /// The events of each log that was opened, as last read: what the rows, the card and
    /// `F5` are about.
    events: HashMap<String, Vec<LogEvent>>,
}

impl Default for EvSession {
    fn default() -> Self {
        EvSession {
            available: eventlog::AVAILABLE,
            logs: Vec::new(),
            events: HashMap::new(),
        }
    }
}

/// A row's path in the list: a letter for what it is and its name's bytes in hex, which
/// is a file name on every system whatever the name has in it — a log is called
/// `Microsoft-Windows-Kernel-PnP/Configuration`.
fn row_path(kind: char, name: &str) -> VPath {
    let hex: String = name.bytes().map(|b| format!("{b:02x}")).collect();
    VPath::local(format!("{kind}{hex}"))
}

pub(super) fn row_of(path: &VPath) -> Option<EvRow> {
    let text = path.display_name();
    let mut chars = text.chars();
    let kind = chars.next()?;
    let rest = chars.as_str();
    match kind {
        'o' => Some(EvRow::Others),
        'e' => rest.parse().ok().map(EvRow::Event),
        'l' => {
            let bytes: Vec<u8> = (0..rest.len() / 2)
                .map(|i| u8::from_str_radix(rest.get(i * 2..i * 2 + 2)?, 16).ok())
                .collect::<Option<_>>()?;
            String::from_utf8(bytes).ok().map(EvRow::Log)
        }
        _ => None,
    }
}

/// One line of a panel row: no line ends, no tabs, and not longer than a screen is wide.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(200)
        .collect()
}

fn level_id(level: EventLevel) -> &'static str {
    match level {
        EventLevel::Critical => "ev-level-critical",
        EventLevel::Error => "ev-level-error",
        EventLevel::Warning => "ev-level-warning",
        EventLevel::Information => "ev-level-information",
        EventLevel::Verbose => "ev-level-verbose",
    }
}

/// A log's name as the start of a file name: what is not a letter, a digit, a dot or a
/// dash becomes `_`.
fn file_stem(log: &str) -> String {
    log.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect()
}

impl App {
    /// Whether the event log's row is offered: only where there is an event log.
    pub(super) fn events_here(&self) -> bool {
        self.ev.available
    }

    /// Where the event-log panel on `side` is, and `None` for a panel that is not one. It
    /// is the panel's title: the panel's own name at the top, the folder's name among the
    /// other logs, and a log's name inside it.
    pub(super) fn ev_place(&self, side: usize) -> Option<EvPlace> {
        if self.panels[side].temp_origin() != Some(ORIGIN) {
            return None;
        }
        let title = &self.panels[side].temp.as_ref()?.title;
        Some(if *title == self.plain("drive-events") {
            EvPlace::Top
        } else if *title == self.i18n.t("ev-other-logs") {
            EvPlace::Others
        } else {
            EvPlace::Log(title.clone())
        })
    }

    /// The row under the cursor of the active panel, where that is an event-log panel.
    pub(super) fn ev_row(&self) -> Option<EvRow> {
        let entry = self.panel().current()?;
        if entry.kind == fcmd_core::EntryKind::Parent {
            return Some(EvRow::Up);
        }
        row_of(&self.panel().path_of(entry))
    }

    /// A refusal of the event log's as a sentence that names the log — or the panel, when
    /// it was the list of logs that was refused.
    fn ev_error(&self, log: &str, error: &EventLogError) -> String {
        let log = match log.is_empty() {
            true => self.plain("drive-events"),
            false => log.to_string(),
        };
        match error {
            EventLogError::Unsupported => self.i18n.t("ev-not-here"),
            EventLogError::Denied => self.i18n.t_args("ev-denied", &[("log", log.into())]),
            EventLogError::NotFound => self.i18n.t_args("ev-missing", &[("log", log.into())]),
            EventLogError::Failed(why) => self.i18n.t_args(
                "ev-failed",
                &[("log", log.into()), ("error", why.clone().into())],
            ),
        }
    }

    fn ev_request(&mut self, side: usize, ask: EvAsk) {
        self.requests.push(Request::EventLog { side, ask });
    }

    /// `Alt+F1` → Event log: the logs are asked for, and the panel on `side` becomes
    /// their list when the answer is in.
    pub(super) fn open_events_panel(&mut self, side: usize) {
        if !self.ev.available {
            let m = self.i18n.t("ev-not-here");
            self.set_error(m);
            return;
        }
        let m = self.i18n.t("ev-reading");
        self.set_status(m);
        self.ev_request(side, EvAsk::Logs);
    }

    /// The answer to something asked of the event log.
    pub(super) fn ev_done(&mut self, side: usize, done: EvDone) {
        match done {
            EvDone::Logs(Ok(logs)) => {
                self.ev.logs = logs;
                self.set_status(String::new());
                // A re-read of the other logs stays among them; anything else is the top.
                let others = self.ev_place(side) == Some(EvPlace::Others);
                self.ev_show_logs(side, others, None);
                self.active = side;
            }
            EvDone::Logs(Err(error)) => {
                let m = self.ev_error("", &error);
                self.set_error(m);
            }
            EvDone::Events {
                log,
                result: Ok(events),
            } => {
                // The answer is for a panel that asked from the event log; one that has
                // gone somewhere else since does not want it any more.
                if self.ev_place(side).is_none() {
                    return;
                }
                let m = if events.is_empty() {
                    self.i18n.t_args("ev-empty", &[("log", log.clone().into())])
                } else {
                    String::new()
                };
                self.set_status(m);
                self.ev.events.insert(log.clone(), events);
                self.ev_show_events(side, &log);
            }
            EvDone::Events {
                log,
                result: Err(error),
            } => {
                let m = self.ev_error(&log, &error);
                self.set_error(m);
            }
            EvDone::Saved(Ok(count)) => {
                let m = self
                    .i18n
                    .t_args("ev-saved", &[("count", (count as i64).into())]);
                self.set_status(m);
                // The files went into a folder a panel may be showing.
                for panel in 0..self.panels.len() {
                    if self.panels[panel].temp.is_none() {
                        self.read_panel(panel);
                    }
                }
            }
            EvDone::Saved(Err(why)) => {
                let m = self.i18n.t_args("ev-save-failed", &[("error", why.into())]);
                self.set_error(m);
            }
        }
    }

    /// The rows become the panel on `side`, under `title`, in the order given: the panel's
    /// sort is put aside, as it is for a git log, because the order *is* the content — the
    /// four logs first, the newest event first.
    fn ev_list(
        &mut self,
        side: usize,
        title: String,
        items: Vec<(VPath, fcmd_core::Entry)>,
        focus: Option<&EvRow>,
    ) {
        let generation = self.panels[side].generation + 1;
        self.panels[side].generation = generation;
        self.panels[side].set_temp(title, items, generation);
        self.panels[side].set_temp_origin(ORIGIN);
        self.panels[side].sort.key = fcmd_core::SortKey::Unsorted;
        self.panels[side].rebuild();
        let at = focus.and_then(|want| {
            let panel = &self.panels[side];
            (0..panel.listing.len()).find(|row| {
                panel
                    .listing
                    .row(*row)
                    .is_some_and(|e| row_of(&panel.path_of(e)).as_ref() == Some(want))
            })
        });
        self.panels[side].cursor_to(at.unwrap_or(0));
    }

    /// The logs on the panel on `side`: the four and the folder of the others, or — for
    /// `others` — every other one.
    fn ev_show_logs(&mut self, side: usize, others: bool, focus: Option<&EvRow>) {
        use fcmd_core::{Entry, EntryFlags, EntryId, EntryKind};

        let folder = |name: String| Entry {
            name: name.into(),
            kind: EntryKind::Dir,
            size: 0,
            mtime: None,
            btime: None,
            atime: None,
            flags: EntryFlags::empty(),
            id: EntryId::Name(0),
            link_target: None,
        };
        let mut items: Vec<(VPath, Entry)> = Vec::new();
        let (classic, rest): (Vec<&String>, Vec<&String>) = self
            .ev
            .logs
            .iter()
            .partition(|log| eventlog::is_classic(log));
        if others {
            items.push((VPath::local(".."), Entry::parent_entry()));
            for log in rest {
                items.push((row_path('l', log), folder(log.clone())));
            }
        } else {
            for log in classic {
                items.push((row_path('l', log), folder(log.clone())));
            }
            if !rest.is_empty() {
                items.push((row_path('o', ""), folder(self.i18n.t("ev-other-logs"))));
            }
        }
        let title = if others {
            self.i18n.t("ev-other-logs")
        } else {
            self.plain("drive-events")
        };
        self.ev_list(side, title, items, focus);
    }

    /// The events of `log`, as last read, on the panel on `side`: when, how serious, who
    /// wrote it, its number and the first line of what it says.
    fn ev_show_events(&mut self, side: usize, log: &str) {
        use fcmd_core::{Entry, EntryFlags, EntryId, EntryKind};

        let events = self.ev.events.get(log).cloned().unwrap_or_default();
        let width = |text: &str| unicode_width::UnicodeWidthStr::width(text);
        // The level is a word of the language in use: its column is as wide as the longest
        // of the five, so the rows line up whichever of them a log happens to hold.
        let level_w = [
            EventLevel::Critical,
            EventLevel::Error,
            EventLevel::Warning,
            EventLevel::Information,
            EventLevel::Verbose,
        ]
        .iter()
        .map(|level| width(&self.i18n.t(level_id(*level))))
        .max()
        .unwrap_or(0);
        let source_w = events
            .iter()
            .map(|e| width(&one_line(&e.provider)))
            .max()
            .unwrap_or(0)
            .min(36);
        let id_w = events
            .iter()
            .map(|e| e.id.to_string().len())
            .max()
            .unwrap_or(0);
        let mut items: Vec<(VPath, Entry)> = vec![(VPath::local(".."), Entry::parent_entry())];
        for (i, event) in events.iter().enumerate() {
            let when = match event.time {
                Some(time) => fcmd_ui::format_stamp(time),
                None => event.time_text.clone(),
            };
            let label = format!(
                "{when}  {}  {}  {:>id_w$}  {}",
                pad_to(&self.i18n.t(level_id(event.level)), level_w),
                pad_to(&one_line(&event.provider), source_w),
                event.id,
                one_line(&event.summary())
            );
            // An error is drawn in the colour the theme keeps for what is broken, which
            // is red in every theme that ships: the rows one opens this panel to find.
            let flags = match event.level {
                EventLevel::Critical | EventLevel::Error => EntryFlags::BROKEN_LINK,
                _ => EntryFlags::empty(),
            };
            let entry = Entry {
                name: label.trim_end().into(),
                kind: EntryKind::File,
                size: 0,
                // The moment is the row's date too, so the panel's own date column and
                // its sort by time say and do what one expects.
                mtime: event.time,
                btime: None,
                atime: None,
                flags,
                id: EntryId::Name(i as u64),
                link_target: None,
            };
            items.push((VPath::local(format!("e{}", event.record)), entry));
        }
        self.ev_list(side, log.to_string(), items, None);
    }

    /// `Enter`: into the log under the cursor, out on `..`, and the event whole.
    pub(super) fn ev_enter(&mut self) {
        let side = self.active;
        match self.ev_row() {
            Some(EvRow::Up) => self.ev_up(),
            Some(EvRow::Others) => self.ev_show_logs(side, true, None),
            Some(EvRow::Log(log)) => {
                let m = self
                    .i18n
                    .t_args("ev-reading-log", &[("log", log.clone().into())]);
                self.set_status(m);
                self.ev_request(side, EvAsk::Events { log });
            }
            Some(EvRow::Event(_)) => self.ev_view(),
            None => {}
        }
    }

    /// `..` and `Ctrl+PgUp`: the list the log was entered from, with the cursor
    /// on the row come out of.
    pub(super) fn ev_up(&mut self) {
        let side = self.active;
        match self.ev_place(side) {
            Some(EvPlace::Others) => self.ev_show_logs(side, false, Some(&EvRow::Others)),
            Some(EvPlace::Log(log)) => {
                let others = !eventlog::is_classic(&log);
                self.ev_show_logs(side, others, Some(&EvRow::Log(log)));
            }
            Some(EvPlace::Top) | None => {}
        }
    }

    /// `Ctrl+\`: the four logs.
    pub(super) fn ev_top(&mut self) {
        if self.ev_place(self.active).is_some() {
            self.ev_show_logs(self.active, false, None);
        }
    }

    /// `Ctrl+R`: the same list asked for again — a log's events, or the logs.
    pub(super) fn ev_reread(&mut self) {
        let side = self.active;
        match self.ev_place(side) {
            Some(EvPlace::Log(log)) => {
                let m = self
                    .i18n
                    .t_args("ev-reading-log", &[("log", log.clone().into())]);
                self.set_status(m);
                self.ev_request(side, EvAsk::Events { log });
            }
            Some(_) => self.open_events_panel(side),
            None => {}
        }
    }

    /// The event a row of the panel on `side` stands for.
    fn ev_event(&self, side: usize, row: &EvRow) -> Option<&LogEvent> {
        let (EvPlace::Log(log), EvRow::Event(record)) = (self.ev_place(side)?, row) else {
            return None;
        };
        self.ev
            .events
            .get(&log)?
            .iter()
            .find(|e| e.record == *record)
    }

    /// An event as text: every field the log has for it, one a line under its name, then
    /// the message whole, then what the event carries. What `F3` shows and `F5` writes.
    pub(super) fn ev_text(&self, event: &LogEvent) -> String {
        let when = match event.time {
            Some(time) => format!(
                "{}  ({})",
                fcmd_ui::format_stamp(time),
                event.time_text.trim()
            ),
            None => event.time_text.clone(),
        };
        let number = |n: Option<u32>| n.map(|n| n.to_string()).unwrap_or_default();
        let fields = [
            ("ev-card-log", event.channel.clone()),
            ("ev-card-source", event.provider.clone()),
            ("ev-card-id", event.id.to_string()),
            ("ev-card-level", self.i18n.t(level_id(event.level))),
            ("ev-card-time", when),
            ("ev-card-record", event.record.to_string()),
            ("ev-card-task", event.task.clone()),
            ("ev-card-opcode", event.opcode.clone()),
            ("ev-card-keywords", event.keywords.clone()),
            ("ev-card-user", event.user.clone()),
            ("ev-card-computer", event.computer.clone()),
            ("ev-card-process", number(event.process)),
            ("ev-card-thread", number(event.thread)),
        ];
        let named: Vec<(String, String)> = fields
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(id, value)| (self.i18n.t(id), value))
            .collect();
        let name_w = named
            .iter()
            .map(|(name, _)| unicode_width::UnicodeWidthStr::width(name.as_str()))
            .max()
            .unwrap_or(0);
        let mut lines: Vec<String> = named
            .iter()
            .map(|(name, value)| format!("{}  {value}", pad_to(name, name_w)))
            .collect();
        lines.push(String::new());
        lines.push(self.i18n.t("ev-card-message"));
        if event.message.is_empty() {
            lines.push(format!("  {}", self.i18n.t("ev-no-message")));
        } else {
            lines.extend(event.message.lines().map(|line| format!("  {line}")));
        }
        if !event.data.is_empty() {
            lines.push(String::new());
            lines.push(self.i18n.t("ev-card-data"));
            for (i, (name, value)) in event.data.iter().enumerate() {
                // A value with no name is told by its place, as `%1`, `%2` are in the
                // message that uses it.
                let name = match name.is_empty() {
                    true => format!("%{}", i + 1),
                    false => name.clone(),
                };
                let mut value_lines = value.lines();
                lines.push(format!("  {name} = {}", value_lines.next().unwrap_or("")));
                lines.extend(value_lines.map(|line| format!("      {line}")));
            }
        }
        let mut text = lines.join("\n");
        text.push('\n');
        text
    }

    /// What the quick view shows of a row: an event whole, and of a log its name — a log
    /// is a folder only in the panel, and there is nothing on a disk to measure.
    pub(super) fn ev_card(&self, side: usize, row: &EvRow) -> Option<String> {
        match row {
            EvRow::Up => None,
            EvRow::Others => Some(self.i18n.t("ev-other-logs")),
            EvRow::Log(log) => Some(log.clone()),
            EvRow::Event(_) => self.ev_event(side, row).map(|event| self.ev_text(event)),
        }
    }

    /// `F3`: the event under the cursor, whole, in the viewer.
    pub(super) fn ev_view(&mut self) {
        let side = self.active;
        let Some(event) = self.ev_row().and_then(|row| self.ev_event(side, &row)) else {
            // A log is a folder: there is nothing of it to read but what is in it.
            let m = self.i18n.t("ev-not-an-event");
            self.set_error(m);
            return;
        };
        let text = self.ev_text(event);
        // What the viewer's frame says it is showing: a label, not a file.
        let shown = VPath::local(format!(
            "{}: {} {}",
            self.i18n.t("ev-card"),
            event.provider,
            event.id
        ));
        self.open_viewer_on_text(text, shown);
    }

    /// `F5`: the selected events — or the one under the cursor — written as text files
    /// into the other panel's folder, one each, named after the log and the record.
    pub(super) fn ev_save(&mut self) {
        let side = self.active;
        let Some(EvPlace::Log(log)) = self.ev_place(side) else {
            let m = self.i18n.t("ev-not-an-event");
            self.set_error(m);
            return;
        };
        let other = &self.panels[1 - side];
        if other.temp.is_some() || !other.cwd.is_local() {
            let m = self.i18n.t("ev-save-nowhere");
            self.set_error(m);
            return;
        }
        let dir = other.cwd.as_path().to_path_buf();
        let stem = file_stem(&log);
        let files: Vec<(PathBuf, String)> = self
            .job_sources()
            .iter()
            .filter_map(row_of)
            .filter_map(|row| self.ev_event(side, &row))
            .map(|event| {
                (
                    dir.join(format!("{stem}-{}.txt", event.record)),
                    self.ev_text(event),
                )
            })
            .collect();
        if files.is_empty() {
            let m = self.i18n.t("ev-not-an-event");
            self.set_error(m);
            return;
        }
        self.ev_request(side, EvAsk::Save { files });
    }
}
