// The Windows event log in a panel (SPEC 02 §14), against answers written here: no machine
// these tests run on is asked for its events, so what is tested is what the panel does
// with an answer — the logs, a log's events, a refusal — and what its keys ask for.
//
// Included into the application's own test module (see the end of `app.rs`), which is where
// `app_on_disk` and `press` live.

use super::*;
use fcmd_platform::eventlog::{self, EventLogError, LogEvent};

/// Three events of a System log as the system's tool prints them, newest first. Made up.
const SYSTEM: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><Provider Name='Service Control Manager' Guid='{555908d1-a6d7-4695-8e1e-26931d2012f4}'/>\
<EventID Qualifiers='49152'>7034</EventID><Level>2</Level><Task>0</Task><Opcode>0</Opcode>\
<Keywords>0x8080000000000000</Keywords><TimeCreated SystemTime='2026-12-01T08:15:02.1234567Z'/>\
<EventRecordID>48211</EventRecordID><Execution ProcessID='812' ThreadID='4404'/>\
<Channel>System</Channel><Computer>EXAMPLE-PC</Computer><Security/></System>\
<EventData><Data Name='param1'>Print Spooler</Data><Data Name='param2'>1</Data></EventData>\
<RenderingInfo Culture='en-US'><Message>The Print Spooler service terminated unexpectedly.\r\n\
It has done this 1 time(s).</Message><Level>Error</Level><Task></Task><Opcode></Opcode>\
<Keywords><Keyword>Classic</Keyword></Keywords></RenderingInfo></Event>\r\n\
<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><Provider Name='Microsoft-Windows-Time-Service'/><EventID>129</EventID><Level>3</Level>\
<TimeCreated SystemTime='2026-12-01T08:14:40.0000000Z'/><EventRecordID>48210</EventRecordID>\
<Channel>System</Channel><Computer>EXAMPLE-PC</Computer><Security UserID='S-1-5-19'/></System>\
<EventData><Data Name='ErrorMessage'>no peers</Data></EventData>\
<RenderingInfo Culture='en-US'><Message>NtpClient was unable to set a domain peer.</Message>\
<Level>Warning</Level></RenderingInfo></Event>\r\n\
<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><Provider Name='Microsoft-Windows-Kernel-General'/><EventID>16</EventID><Level>4</Level>\
<TimeCreated SystemTime='2026-11-30T23:59:59.0000000Z'/><EventRecordID>48209</EventRecordID>\
<Channel>System</Channel><Computer>EXAMPLE-PC</Computer><Security/></System>\
<EventData/><RenderingInfo Culture='en-US'><Message>The access history was cleared.</Message>\
<Level>Information</Level></RenderingInfo></Event>\r\n";

fn system_events() -> Vec<LogEvent> {
    eventlog::parse_events(SYSTEM)
}

/// The logs a Windows answers with, in the order the platform puts them.
fn the_logs() -> Vec<String> {
    eventlog::order_logs(eventlog::parse_logs(
        "Windows PowerShell\r\nSystem\r\nMicrosoft-Windows-Kernel-PnP/Configuration\r\n\
         Application\r\nSetup\r\nSecurity\r\n",
    ))
}

/// The program in a folder of its own, on a system that has an event log.
fn with_event_log() -> (tempfile::TempDir, App) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_on_disk(dir.path());
    app.ev.available = true;
    (dir, app)
}

/// What was asked of the event log since the last time, and from which panel.
fn asked(app: &mut App) -> Vec<(usize, EvAsk)> {
    app.take_requests()
        .into_iter()
        .filter_map(|r| match r {
            Request::EventLog { side, ask } => Some((side, ask)),
            _ => None,
        })
        .collect()
}

fn answer(app: &mut App, side: usize, done: EvDone) {
    app.handle_event(Event::LogAnswered { side, done });
}

/// The left panel on the list of logs, as `Alt+F1` → Event log leaves it.
fn open(app: &mut App) {
    app.open_events_panel(0);
    assert_eq!(asked(app), vec![(0, EvAsk::Logs)]);
    answer(app, 0, EvDone::Logs(Ok(the_logs())));
    assert_eq!(app.panels[0].temp_origin(), Some(evpanel::ORIGIN));
}

/// The left panel inside the System log.
fn open_system(app: &mut App) {
    open(app);
    cursor_on(app, "System");
    press(app, "Enter");
    assert_eq!(
        asked(app),
        vec![(
            0,
            EvAsk::Events {
                log: "System".into()
            }
        )]
    );
    answer(
        app,
        0,
        EvDone::Events {
            log: "System".into(),
            result: Ok(system_events()),
        },
    );
}

fn rows(app: &App) -> Vec<String> {
    let panel = &app.panels[0];
    (0..panel.listing.len())
        .filter_map(|row| panel.listing.row(row))
        .map(|e| e.name_str().into_owned())
        .collect()
}

/// The cursor on the row that holds this.
fn cursor_on(app: &mut App, what: &str) {
    let at = rows(app)
        .iter()
        .position(|name| name.contains(what))
        .unwrap_or_else(|| panic!("no row {what}: {:?}", rows(app)));
    app.panels[0].cursor_to(at);
}

fn title(app: &App) -> String {
    app.panels[0].temp.as_ref().expect("a list").title.clone()
}

#[test]
fn the_row_is_in_the_drive_list_only_where_there_is_an_event_log() {
    let (_dir, mut app) = with_event_log();
    let values = |app: &App| -> Vec<String> {
        app.drive_pick(0, Vec::new())
            .rows
            .iter()
            .map(|r| r.value.clone())
            .collect()
    };
    assert!(values(&app).iter().any(|v| v == evpanel::ORIGIN));
    app.ev.available = false;
    assert!(!values(&app).iter().any(|v| v == evpanel::ORIGIN));
    // And asked for by any other way, it says why it is not there and asks nothing.
    app.open_events_panel(0);
    assert!(app.status_error);
    assert_eq!(app.status, app.i18n.t("ev-not-here"));
    assert!(asked(&mut app).is_empty());
    // The default is the system's own answer: this build has one only on Windows.
    assert_eq!(evpanel::EvSession::default().available, cfg!(windows));
}

#[test]
fn the_four_logs_come_first_and_the_rest_are_a_folder_of_their_own() {
    let (_dir, mut app) = with_event_log();
    open(&mut app);
    let other = app.i18n.t("ev-other-logs");
    assert_eq!(
        rows(&app),
        vec!["Application", "System", "Security", "Setup", other.as_str()]
    );
    assert_eq!(title(&app), "Event log");
    assert!(!app.status_error, "{}", app.status);

    // The folder holds every other log, by name, under a way back.
    cursor_on(&mut app, &other);
    press(&mut app, "Enter");
    assert_eq!(title(&app), other);
    assert_eq!(
        rows(&app),
        vec![
            "..",
            "Microsoft-Windows-Kernel-PnP/Configuration",
            "Windows PowerShell"
        ]
    );
    assert!(asked(&mut app).is_empty(), "the list is already here");

    // A log in it is asked for by its whole name, slash and all.
    cursor_on(&mut app, "Kernel-PnP");
    press(&mut app, "Enter");
    assert_eq!(
        asked(&mut app),
        vec![(
            0,
            EvAsk::Events {
                log: "Microsoft-Windows-Kernel-PnP/Configuration".into()
            }
        )]
    );
    answer(
        &mut app,
        0,
        EvDone::Events {
            log: "Microsoft-Windows-Kernel-PnP/Configuration".into(),
            result: Ok(Vec::new()),
        },
    );
    // A log with nothing in it is a list with nothing in it, and a line that says so.
    assert_eq!(title(&app), "Microsoft-Windows-Kernel-PnP/Configuration");
    assert_eq!(rows(&app), vec![".."]);
    assert!(app.status.contains("Kernel-PnP"), "{}", app.status);
    assert!(!app.status_error);

    // `..` goes back to the folder it was entered from, on the row come out of; and from
    // there to the top, on the folder.
    press(&mut app, "Enter");
    assert_eq!(title(&app), other);
    assert!(app.panels[0]
        .current()
        .is_some_and(|e| e.name_str().contains("Kernel-PnP")));
    app.run(Command::NavParent);
    assert_eq!(title(&app), "Event log");
    assert_eq!(
        app.panels[0].current().map(|e| e.name_str().into_owned()),
        Some(other)
    );
}

#[test]
fn a_log_lists_its_events_newest_first_with_what_each_is() {
    let (_dir, mut app) = with_event_log();
    open_system(&mut app);
    assert_eq!(title(&app), "System");
    let rows = rows(&app);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert_eq!(rows[0], "..");
    // The order is the log's, newest first, whatever the panel was sorted by.
    assert!(rows[1].contains("7034"), "{rows:?}");
    assert!(rows[2].contains("129"), "{rows:?}");
    assert!(rows[3].contains("16"), "{rows:?}");
    // A row: when, in this machine's own clock; how serious; who; its number; and the
    // first line of the message, and only the first.
    let when = fcmd_ui::format_stamp(system_events()[0].time.expect("a time"));
    assert!(rows[1].starts_with(&when), "{rows:?}");
    assert!(rows[1].contains(&app.i18n.t("ev-level-error")));
    assert!(rows[1].contains("Service Control Manager"));
    assert!(rows[1].ends_with("The Print Spooler service terminated unexpectedly."));
    assert!(rows[2].contains(&app.i18n.t("ev-level-warning")));
    assert!(rows[3].contains(&app.i18n.t("ev-level-information")));
    // The columns line up: the source starts at the same place in every row.
    let at = |row: &str, what: &str| row.find(what).expect("the source");
    assert_eq!(
        at(&rows[1], "Service Control Manager"),
        at(&rows[2], "Microsoft-Windows-Time-Service")
    );

    // An error is marked for the colour the theme keeps for what is broken; the rest not.
    let panel = &app.panels[0];
    let flagged: Vec<bool> = (1..4)
        .map(|row| {
            panel
                .listing
                .row(row)
                .expect("a row")
                .flags
                .contains(fcmd_core::EntryFlags::BROKEN_LINK)
        })
        .collect();
    assert_eq!(flagged, vec![true, false, false]);
    // And each row's date is the event's.
    assert_eq!(
        panel.listing.row(1).expect("a row").mtime,
        system_events()[0].time
    );

    // The bar says what the keys do here: read and save, and nothing that deletes.
    let bar = app.keybar();
    let says = |key: u8| bar.iter().find(|(k, _)| *k == key).map(|(_, l)| l.clone());
    assert_eq!(says(3), Some(app.i18n.t("key-view")));
    assert_eq!(says(5), Some(app.i18n.t("key-ev-save")));
    assert_eq!(says(8), Some(String::new()));
}

#[test]
fn f3_shows_the_whole_event_as_text() {
    let (_dir, mut app) = with_event_log();
    open_system(&mut app);
    cursor_on(&mut app, "7034");
    let text = app.ev_text(&system_events()[0]);
    for want in [
        "Service Control Manager",
        "7034",
        "48211",
        "EXAMPLE-PC",
        "2026-12-01T08:15:02.1234567Z",
        "Classic",
        "812",
        "4404",
        "  The Print Spooler service terminated unexpectedly.\n  It has done this 1 time(s).",
        "  param1 = Print Spooler",
        "  param2 = 1",
    ] {
        assert!(text.contains(want), "no {want:?} in:\n{text}");
    }
    assert!(text.contains(&app.i18n.t("ev-level-error")));
    // A field the event does not have is not a line with nothing after it.
    assert!(!text.contains(&app.i18n.t("ev-card-user")), "{text}");
    // The quick view shows the same.
    let entry = app.panels[0].current().cloned().expect("a row");
    assert_eq!(app.quick_card(0, &entry), Some(text));

    press(&mut app, "F3");
    assert!(app.mode.viewer().is_some(), "the viewer is open");
    press(&mut app, "Esc");
    // `Enter` on an event reads it too.
    press(&mut app, "Enter");
    assert!(app.mode.viewer().is_some());
    press(&mut app, "Esc");
    assert!(asked(&mut app).is_empty());

    // On a log there is no event to read, and the line says what the row is; the quick
    // view names the log rather than looking for a folder on the disk.
    app.run(Command::NavParent);
    cursor_on(&mut app, "Security");
    let entry = app.panels[0].current().cloned().expect("a row");
    assert_eq!(app.quick_card(0, &entry), Some("Security".to_string()));
    press(&mut app, "F3");
    assert!(app.mode.viewer().is_none());
    assert_eq!(app.status, app.i18n.t("ev-not-an-event"));
    assert!(app.status_error);
}

#[test]
fn a_log_this_user_may_not_read_says_so_and_the_panel_stays() {
    let (_dir, mut app) = with_event_log();
    open(&mut app);
    cursor_on(&mut app, "Security");
    press(&mut app, "Enter");
    assert_eq!(
        asked(&mut app),
        vec![(
            0,
            EvAsk::Events {
                log: "Security".into()
            }
        )]
    );
    // What the system's tool answers without administrator rights.
    let refused = eventlog::refusal(
        Some(5),
        "Failed to read events from event log Security.\r\nAccess is denied.\r\n",
    );
    assert_eq!(refused, EventLogError::Denied);
    answer(
        &mut app,
        0,
        EvDone::Events {
            log: "Security".into(),
            result: Err(refused),
        },
    );
    assert!(app.status_error);
    assert_eq!(
        app.status,
        app.i18n.t_args("ev-denied", &[("log", "Security".into())])
    );
    assert_eq!(title(&app), "Event log", "still on the list of logs");
    assert_eq!(
        app.panels[0].current().map(|e| e.name_str().into_owned()),
        Some("Security".to_string())
    );

    // Any other refusal is said in the tool's own words, with the log's name.
    answer(
        &mut app,
        0,
        EvDone::Events {
            log: "Setup".into(),
            result: Err(EventLogError::Failed("The data is invalid.".into())),
        },
    );
    assert!(app.status_error);
    assert!(
        app.status.contains("Setup") && app.status.contains("The data is invalid."),
        "{}",
        app.status
    );
    // And a list of logs that could not be had leaves the panel what it was.
    let mut fresh = with_event_log().1;
    fresh.open_events_panel(0);
    answer(
        &mut fresh,
        0,
        EvDone::Logs(Err(EventLogError::Unsupported)),
    );
    assert!(fresh.status_error);
    assert_eq!(fresh.panels[0].temp_origin(), None);
}

#[test]
fn f5_writes_the_event_as_a_text_file_into_the_other_panel() {
    let (dir, mut app) = with_event_log();
    open_system(&mut app);
    app.active = 0;
    cursor_on(&mut app, "7034");
    press(&mut app, "F5");
    let mut asks = asked(&mut app);
    assert_eq!(asks.len(), 1);
    let (side, ask) = asks.remove(0);
    let EvAsk::Save { files } = &ask else {
        panic!("not a save: {ask:?}")
    };
    // One file, in the other panel's folder, named after the log and the record.
    let target = app.panels[1].cwd.as_path().join("System-48211.txt");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, target);
    assert_eq!(files[0].1, app.ev_text(&system_events()[0]));

    // The worker's part, done here: the file is written, and written beside — not over —
    // one that has the name already.
    let done = evpanel::perform(ask.clone());
    assert_eq!(done, EvDone::Saved(Ok(1)));
    let written = std::fs::read_to_string(&target).unwrap();
    assert!(written.contains("The Print Spooler service terminated unexpectedly."));
    assert_eq!(evpanel::perform(ask), EvDone::Saved(Ok(1)));
    assert!(dir.path().join("System-48211-2.txt").exists());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), written);

    answer(&mut app, side, done);
    assert!(!app.status_error, "{}", app.status);
    assert_eq!(
        app.status,
        app.i18n.t_args("ev-saved", &[("count", 1i64.into())])
    );

    // A folder that is not there is a sentence, not a silence.
    let nowhere = dir.path().join("gone").join("System-1.txt");
    let done = evpanel::perform(EvAsk::Save {
        files: vec![(nowhere, "text".into())],
    });
    assert!(matches!(done, EvDone::Saved(Err(_))), "{done:?}");
    answer(&mut app, 0, done);
    assert!(app.status_error);

    // With the other panel on a list of its own there is nowhere to write to.
    app.open_events_panel(1);
    asked(&mut app);
    answer(&mut app, 1, EvDone::Logs(Ok(the_logs())));
    app.active = 0;
    press(&mut app, "F5");
    assert!(asked(&mut app).is_empty());
    assert_eq!(app.status, app.i18n.t("ev-save-nowhere"));
}

#[test]
fn nothing_in_the_event_log_is_deleted_moved_or_edited() {
    let (_dir, mut app) = with_event_log();
    open_system(&mut app);
    cursor_on(&mut app, "7034");
    for key in ["F8", "Shift+F8", "F6", "F4"] {
        app.status.clear();
        press(&mut app, key);
        assert!(app.mode.is_normal(), "{key} opened {:?}", app.mode);
        assert_eq!(app.status, app.i18n.t("temp-not-a-file"), "{key}");
        assert!(app.take_requests().is_empty(), "{key} asked for something");
    }
    assert_eq!(rows(&app).len(), 4);
}

#[test]
fn ctrl_r_asks_the_log_again_and_a_late_answer_is_not_forced_on_a_panel_that_left() {
    let (dir, mut app) = with_event_log();
    open_system(&mut app);
    press(&mut app, "Ctrl+R");
    assert_eq!(
        asked(&mut app),
        vec![(
            0,
            EvAsk::Events {
                log: "System".into()
            }
        )]
    );
    // One more event has been written since.
    let mut events = system_events();
    let mut newest = events[0].clone();
    newest.record = 48212;
    newest.id = 7036;
    events.insert(0, newest);
    answer(
        &mut app,
        0,
        EvDone::Events {
            log: "System".into(),
            result: Ok(events),
        },
    );
    assert_eq!(rows(&app).len(), 5);
    assert!(rows(&app)[1].contains("7036"));

    // On the list of logs it is the list that is asked for again.
    app.run(Command::NavParent);
    press(&mut app, "Ctrl+R");
    assert_eq!(asked(&mut app), vec![(0, EvAsk::Logs)]);

    // The panel goes back to a folder while a log is being read: the answer is dropped.
    app.goto(VPath::local(dir.path()));
    app.take_requests();
    answer(
        &mut app,
        0,
        EvDone::Events {
            log: "System".into(),
            result: Ok(system_events()),
        },
    );
    assert_eq!(app.panels[0].temp_origin(), None);
}
