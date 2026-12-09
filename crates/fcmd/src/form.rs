//! The settings dialogs and the choose-one lists behind the menu (SPEC 10 §3, §4).
//!
//! A form row carries the configuration key it edits, so applying a form is the same code
//! path as `--set key=value` on the command line: one place decides what a setting means.

use fcmd_config::Config;
use fcmd_i18n::I18n;
use fcmd_ui::widgets::FormRow;
use unicode_width::UnicodeWidthStr;

use crate::menu::{FormKind, PickKind};

/// One row of a settings dialog.
#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    /// `[x] Label`, bound to a boolean configuration key.
    Toggle {
        key: &'static str,
        label: String,
        on: bool,
    },
    /// `Label: value`, cycling through the values of a configuration key.
    Choice {
        key: &'static str,
        label: String,
        /// (value written to the config, label shown)
        options: Vec<(String, String)>,
        chosen: usize,
    },
    /// A line of text. `Label: value` with a cursor while the row has the focus.
    Text {
        key: &'static str,
        label: String,
        value: String,
        /// Where the caret is, in characters.
        caret: usize,
        /// Shown instead of the characters, for a secret.
        secret: bool,
        /// `Ctrl+A`: the whole value is selected, and what is typed or pasted next takes its
        /// place.
        all: bool,
    },
    /// `(•) Label`: one row of a group of which exactly one is chosen (SPEC 10 §3).
    ///
    /// A choice row cycles through its values in place, which is right for a long list —
    /// thirty code pages do not belong on the screen at once — and wrong for a short one:
    /// *overwrite / skip / rename* read as three answers to one question, and a reader who
    /// cannot see the other two has to press a key to find out what they are. FAR draws
    /// those as a column of round boxes, and so does this: every row of the group carries
    /// the same configuration key and the value it stands for, and `Space` or `→` on a row
    /// is what picks it.
    Radio {
        key: &'static str,
        label: String,
        /// What the group writes when this is the row that is chosen.
        value: String,
        on: bool,
    },
    /// `[?] Label`: a box asked of several files that do not agree about it (SPEC 03 §7).
    ///
    /// `Space` walks three states rather than two — on, off, and *leave each file as it is* —
    /// because the one thing a dialog over a mixed selection must not do is make them agree
    /// by accident. A box that starts at `[?]` and is never touched changes nothing.
    Tri {
        key: &'static str,
        label: String,
        state: Option<bool>,
    },
    /// In the dialog for completeness; not settable yet. Drawn as an unticked box, because
    /// that is what it is: a setting FAR has and this does not.
    Dim(String),
    /// A line that says something rather than asking something — a name, what a file is now.
    /// Not a setting, so not a box: a box nobody can tick is a worse lie than no box.
    Note(String),
    Separator,
}

impl Field {
    fn toggle(key: &'static str, label: impl Into<String>, on: bool) -> Field {
        Field::Toggle {
            key,
            label: label.into(),
            on,
        }
    }

    fn text(key: &'static str, label: impl Into<String>, value: impl Into<String>) -> Field {
        let value: String = value.into();
        Field::Text {
            key,
            label: label.into(),
            caret: value.chars().count(),
            value,
            secret: false,
            all: false,
        }
    }

    /// A box over several files that do not agree about it.
    fn tri(key: &'static str, label: impl Into<String>, state: Option<bool>) -> Field {
        Field::Tri {
            key,
            label: label.into(),
            state,
        }
    }

    /// Can the cursor stop here?
    fn selectable(&self) -> bool {
        matches!(
            self,
            Field::Toggle { .. }
                | Field::Choice { .. }
                | Field::Text { .. }
                | Field::Tri { .. }
                | Field::Radio { .. }
        )
    }
}

/// What a key does inside a text row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEdit {
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
}

/// One page of a dialog that holds more than one screenful of a subject.
///
/// FAR's session editor has six of them along the top and so has this one: a dialog with
/// twenty rows in it is a dialog nobody reads, and the pages say what a row is *about*
/// before it is read. A page that does not apply to what is being edited — the SFTP page of
/// an FTP session — is drawn grey and skipped, rather than offering settings that would do
/// nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub label: String,
    /// The fields it holds, as a half-open range into [`Form::fields`].
    pub from: usize,
    pub to: usize,
    pub enabled: bool,
}

/// A settings dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    pub kind: FormKind,
    pub title: String,
    pub fields: Vec<Field>,
    /// The pages the fields are divided into, or empty for a dialog that is one page — which
    /// is every dialog but the session editor.
    pub pages: Vec<Page>,
    /// Which page is on screen.
    pub page: usize,
    pub cursor: usize,
    /// For the session editor: which `[[site]]` this edits, or `None` for a new one.
    pub site: Option<usize>,
    /// Which button the cursor is on; `None` while it is in the rows. The last button is
    /// always the one that closes the dialog without doing anything.
    pub button: Option<usize>,
    /// What the buttons say. Most dialogs answer OK or Cancel; a search has three answers,
    /// because *next* and *previous* are the same question asked in two directions.
    pub buttons: Vec<String>,
}

fn choice(key: &'static str, label: String, options: &[(&str, String)], current: &str) -> Field {
    let options: Vec<(String, String)> = options
        .iter()
        .map(|(v, l)| ((*v).to_string(), l.clone()))
        .collect();
    let chosen = options
        .iter()
        .position(|(v, _)| v == current)
        .unwrap_or_default();
    Field::Choice {
        key,
        label,
        options,
        chosen,
    }
}

/// A group of round boxes for one key: one row per value, the one that matches `current`
/// already chosen. A value nothing matches leaves the group with nothing picked, which is
/// what it should look like rather than quietly picking the first row.
fn radios(key: &'static str, options: &[(&str, String)], current: &str) -> Vec<Field> {
    options
        .iter()
        .map(|(value, label)| Field::Radio {
            key,
            label: label.clone(),
            value: (*value).to_string(),
            on: *value == current,
        })
        .collect()
}

/// A message with a menu label's `&` marker taken off.
fn plain(i18n: &I18n, id: &str) -> String {
    fcmd_ui::mnemonic(&i18n.t(id)).0
}

/// What the attributes dialog is opened about: one file, or a selection of them.
#[derive(Debug, Clone, Default)]
pub struct AttrFacts {
    /// The name shown at the top, which is the file under the cursor.
    pub what: String,
    /// How many were selected; one is a name, more is a count.
    pub count: usize,
    /// The Unix mode of the file under the cursor, where there is one.
    pub mode: Option<u32>,
    pub flags: fcmd_core::EntryFlags,
    pub times: Times,
    /// Who it belongs to, as `user:group`.
    pub owner: Option<String>,
    /// Is a directory among them? Then the dialog offers to go down into them.
    pub directories: bool,
    /// Windows' own attribute word for the file under the cursor, read with the same `stat`
    /// as the times. Zero everywhere else, where there is no such word.
    pub win_attributes: u32,
    /// These are entries inside an archive. Every format here keeps a Unix mode and one
    /// time, whatever platform the program is running on, and keeps nothing else — so the
    /// dialog offers those and says what changing them costs.
    pub in_archive: bool,
    /// Which permission bits the selected files do *not* agree about (SPEC 03 §7). Each one
    /// becomes a three-state box, so pressing `OK` leaves it as each file has it instead of
    /// making a hundred files agree with whichever one the cursor happened to be on. Zero
    /// for one file, where there is nothing to disagree.
    pub mixed_mode: u32,
    /// The same for Windows' own attribute word, and for the read-only box both platforms
    /// have — which on Unix is the write bits, so it is mixed when they are.
    pub mixed_attributes: u32,
    pub mixed_readonly: bool,
}

/// The four times a file carries, as the attributes dialog shows them. Each is `None` where
/// the platform does not keep it: Linux has no creation time before ext4, and nothing but
/// Windows lets one be written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Times {
    pub mtime: Option<std::time::SystemTime>,
    pub atime: Option<std::time::SystemTime>,
    pub btime: Option<std::time::SystemTime>,
    pub ctime: Option<std::time::SystemTime>,
}

/// Which of the three buttons under the times was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFill {
    /// What the file carries now.
    Original,
    /// This moment.
    Current,
    /// Nothing, which is how a row says "leave this one alone".
    Blank,
}

impl Form {
    /// Build a dialog from the configuration as it stands.
    pub fn build(kind: FormKind, cfg: &Config, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = match kind {
            // The session editor is built by `Form::site`, the find dialog by `Form::find`,
            // the replace dialog by `Form::replace` and the two archive dialogs by
            // `Form::pack` and `Form::unpack`: each needs more than the configuration.
            FormKind::Site
            | FormKind::Find
            | FormKind::Replace
            | FormKind::Pack
            | FormKind::MultiRename
            | FormKind::Unpack
            | FormKind::Attributes
            | FormKind::Copy
            | FormKind::Checksum
            | FormKind::Split
            | FormKind::Encode
            | FormKind::Dupes
            | FormKind::AiService
            | FormKind::Recode
            | FormKind::Compare
            | FormKind::Drives
            | FormKind::Sync
            | FormKind::Link
            | FormKind::Mkdir
            | FormKind::Highlight
            | FormKind::FilterSet
            | FormKind::SortGroup
            | FormKind::MaskGroup
            | FormKind::EditorReplace
            | FormKind::HexReplace
            | FormKind::HexReplaceAsk
            | FormKind::Search => Vec::new(),
            #[cfg(any(fcmd_registry, all(test, feature = "registry")))]
            FormKind::Registry => Vec::new(),
            FormKind::EditorSettings => vec![
                choice(
                    "editor.tabs",
                    t("opt-editor-tabs"),
                    &[
                        ("keep", t("opt-editor-tabs-keep")),
                        ("typed", t("opt-editor-tabs-typed")),
                        ("all", t("opt-editor-tabs-all")),
                    ],
                    &cfg.editor.tabs,
                ),
                choice(
                    "editor.tab_width",
                    t("opt-editor-tab-width"),
                    &[("2", "2".into()), ("4", "4".into()), ("8", "8".into())],
                    &cfg.editor.tab_width.to_string(),
                ),
                Field::toggle(
                    "editor.auto_indent",
                    t("opt-editor-auto-indent"),
                    cfg.editor.auto_indent,
                ),
                Field::Separator,
                Field::toggle(
                    "editor.show_whitespace",
                    t("opt-editor-whitespace"),
                    cfg.editor.show_whitespace,
                ),
                Field::toggle(
                    "editor.line_numbers",
                    t("opt-editor-line-numbers"),
                    cfg.editor.line_numbers,
                ),
                Field::toggle(
                    "editor.remember",
                    t("opt-editor-remember"),
                    cfg.editor.remember,
                ),
                Field::toggle(
                    "editor.cursor_after_match",
                    t("opt-editor-cursor-after"),
                    cfg.editor.cursor_after_match,
                ),
                Field::Separator,
                Field::toggle(
                    "editor.beyond_eol",
                    t("opt-editor-beyond-eol"),
                    cfg.editor.beyond_eol,
                ),
                Field::toggle(
                    "editor.trim_trailing",
                    t("opt-editor-trim-trailing"),
                    cfg.editor.trim_trailing,
                ),
                // The editor that is not this one, and FAR's switch for which of the two
                // `F4` means.
                Field::Separator,
                Field::text(
                    "editor.external",
                    t("opt-editor-external"),
                    cfg.editor.external.clone(),
                ),
                Field::toggle(
                    "editor.use_external",
                    t("opt-editor-use-external"),
                    cfg.editor.use_external,
                ),
            ],
            FormKind::ViewerSettings => vec![
                // The three rows of chrome, in the order they are drawn: the top line, the
                // bar down the side, the key bar at the foot. Each is also a key inside the
                // viewer, and that key changes nothing here: the setting is what a file opens
                // with, the key is what this reader wants of the file in front of them.
                Field::toggle(
                    "viewer.status_line",
                    t("opt-viewer-status-line"),
                    cfg.viewer.status_line,
                ),
                Field::toggle(
                    "viewer.scrollbar",
                    t("opt-viewer-scrollbar"),
                    cfg.viewer.scrollbar,
                ),
                Field::toggle(
                    "viewer.key_bar",
                    t("opt-viewer-key-bar"),
                    cfg.viewer.key_bar,
                ),
                Field::Separator,
                choice(
                    "viewer.wrap",
                    t("opt-viewer-wrap"),
                    &[
                        ("off", t("opt-viewer-wrap-off")),
                        ("char", t("opt-viewer-wrap-char")),
                        ("word", t("opt-viewer-wrap-word")),
                    ],
                    cfg.viewer.wrap_kind(),
                ),
                choice(
                    "viewer.tab_width",
                    t("opt-viewer-tab-width"),
                    &[("2", "2".into()), ("4", "4".into()), ("8", "8".into())],
                    &cfg.viewer.tab_width.to_string(),
                ),
                // How a picture is drawn. `auto` is the terminal's own answer, read from its
                // environment; the names are for one the environment cannot vouch for.
                choice(
                    "viewer.pixels",
                    t("opt-viewer-pixels"),
                    &[
                        ("auto", t("opt-viewer-pixels-auto")),
                        ("kitty", t("opt-viewer-pixels-kitty")),
                        ("iterm", t("opt-viewer-pixels-iterm")),
                        ("sixel", t("opt-viewer-pixels-sixel")),
                        ("off", t("opt-viewer-pixels-off")),
                    ],
                    cfg.viewer.pixels_kind(),
                ),
                Field::Separator,
                Field::toggle(
                    "viewer.remember",
                    t("opt-viewer-remember"),
                    cfg.viewer.remember,
                ),
                Field::Separator,
                Field::text(
                    "viewer.external",
                    t("opt-viewer-external"),
                    cfg.viewer.external.clone(),
                ),
                Field::toggle(
                    "viewer.use_external",
                    t("opt-viewer-use-external"),
                    cfg.viewer.use_external,
                ),
            ],
            FormKind::System => vec![
                Field::toggle(
                    "panel.natural_sort",
                    t("opt-natural-sort"),
                    cfg.panel.natural_sort,
                ),
                // Three answers, so a row that cycles: `auto` is the platform's own habit, and
                // a box could only say yes or no.
                choice(
                    "panel.sort_case",
                    t("opt-sort-case"),
                    &[
                        ("auto", t("opt-sort-case-auto")),
                        ("yes", t("opt-sort-case-yes")),
                        ("no", t("opt-sort-case-no")),
                    ],
                    match cfg.panel.sort_case.trim() {
                        "yes" => "yes",
                        "no" => "no",
                        _ => "auto",
                    },
                ),
                Field::toggle(
                    "panel.allow_reverse_sort",
                    t("opt-allow-reverse"),
                    cfg.panel.allow_reverse_sort,
                ),
                Field::toggle(
                    "panel.select_folders",
                    t("opt-select-folders"),
                    cfg.panel.select_folders,
                ),
                Field::toggle(
                    "panel.size_one_filesystem",
                    t("opt-size-one-filesystem"),
                    cfg.panel.size_one_filesystem,
                ),
                Field::Separator,
                Field::toggle("general.use_trash", t("opt-trash"), cfg.general.use_trash),
                Field::toggle(
                    "general.system_copy",
                    t("opt-system-copy"),
                    cfg.general.system_copy,
                ),
                Field::toggle(
                    "general.update_check",
                    t("opt-update-check"),
                    cfg.general.update_check,
                ),
                Field::Dim(t("opt-save-history")),
                // How long a history line nobody has pinned is kept after its last use, which
                // is FAR's own setting and the reason its default is ninety days.
                choice(
                    "ui.history_lifetime",
                    t("opt-history-lifetime"),
                    &[
                        ("0", t("opt-forever")),
                        ("30", "30".into()),
                        ("90", "90".into()),
                        ("365", "365".into()),
                    ],
                    &cfg.ui.history_lifetime.to_string(),
                ),
                Field::Separator,
                choice(
                    "net.fetch_limit_mb",
                    t("opt-fetch-limit"),
                    &[
                        ("64", "64 MB".into()),
                        ("256", "256 MB".into()),
                        ("512", "512 MB".into()),
                        ("2048", "2 GB".into()),
                    ],
                    &cfg.net.fetch_limit_mb.to_string(),
                ),
                choice(
                    "net.keepalive_secs",
                    t("opt-keepalive"),
                    &[
                        ("0", t("opt-off")),
                        ("15", "15 s".into()),
                        ("30", "30 s".into()),
                        ("60", "60 s".into()),
                    ],
                    &cfg.net.keepalive_secs.to_string(),
                ),
            ],
            FormKind::Panel => vec![
                Field::toggle(
                    "panel.show_hidden",
                    t("opt-show-hidden"),
                    cfg.panel.show_hidden,
                ),
                Field::toggle(
                    "panel.dirs_first",
                    t("opt-dirs-first"),
                    cfg.panel.dirs_first,
                ),
                Field::toggle(
                    "panel.selected_first",
                    t("opt-selected-first"),
                    cfg.panel.selected_first,
                ),
                Field::toggle("panel.reverse", t("opt-reverse"), cfg.panel.reverse),
                Field::Separator,
                Field::toggle(
                    "panel.column_titles",
                    t("opt-column-titles"),
                    cfg.panel.column_titles,
                ),
                Field::toggle(
                    "panel.status_line",
                    t("opt-status-line"),
                    cfg.panel.status_line,
                ),
                Field::toggle("panel.scrollbar", t("opt-scrollbar"), cfg.panel.scrollbar),
                Field::toggle(
                    "panel.free_space",
                    t("opt-free-space"),
                    cfg.panel.free_space,
                ),
                Field::toggle(
                    "panel.auto_refresh",
                    t("opt-auto-refresh"),
                    cfg.panel.auto_refresh,
                ),
                Field::toggle(
                    "panel.mark_openable",
                    t("opt-mark-openable"),
                    cfg.panel.mark_openable,
                ),
                // FAR's issue #389: each folder keeps the view and the sort it was given.
                Field::toggle(
                    "panel.remember_view",
                    t("opt-remember-view"),
                    cfg.panel.remember_view,
                ),
                Field::Separator,
                choice(
                    "panel.view",
                    t("opt-view"),
                    &[
                        // The same words as the menu rows, without the `&` that marks a
                        // menu row's key: a dialog row is not a menu row.
                        ("brief", plain(i18n, "menu-brief")),
                        ("full", plain(i18n, "menu-full")),
                        ("detail", plain(i18n, "menu-detailed")),
                        ("wide", plain(i18n, "menu-wide")),
                    ],
                    &cfg.panel.view,
                ),
                choice(
                    "panel.sort",
                    t("opt-sort"),
                    &[
                        ("name", t("sort-name")),
                        ("ext", t("sort-ext")),
                        ("size", t("sort-size")),
                        ("mtime", t("sort-mtime")),
                        ("none", t("sort-none")),
                    ],
                    &cfg.panel.sort,
                ),
                choice(
                    "panel.quick_search",
                    t("opt-quick-search"),
                    &[
                        ("alt", t("opt-quick-alt")),
                        ("plain", t("opt-quick-plain")),
                        ("off", t("opt-off")),
                    ],
                    match cfg.panel.quick_search {
                        fcmd_config::QuickSearch::Alt => "alt",
                        fcmd_config::QuickSearch::Plain => "plain",
                        fcmd_config::QuickSearch::Off => "off",
                    },
                ),
            ],
            FormKind::Interface => vec![
                Field::toggle("ui.key_bar", t("opt-key-bar"), cfg.ui.key_bar),
                Field::toggle("ui.status_bar", t("opt-status-bar"), cfg.ui.status_bar),
                Field::toggle("ui.syntax", t("opt-syntax"), cfg.ui.syntax),
                Field::toggle("ui.markdown", t("opt-markdown"), cfg.ui.markdown),
                Field::toggle("ui.table", t("opt-table"), cfg.ui.table),
                Field::Separator,
                choice(
                    "ui.keymap",
                    t("opt-keymap"),
                    &[("far", "far".into()), ("mc", "mc".into())],
                    &cfg.ui.keymap,
                ),
                Field::toggle("ui.mouse", t("opt-mouse"), cfg.ui.mouse),
                Field::toggle("ui.clipboard", t("opt-clipboard"), cfg.ui.clipboard),
                Field::toggle(
                    "ui.command_screen",
                    t("opt-command-screen"),
                    cfg.ui.command_screen,
                ),
                Field::Separator,
                Field::toggle("ui.menu_bar", t("opt-menu-always"), cfg.ui.menu_bar),
                Field::toggle(
                    "ui.save_setup_on_exit",
                    t("opt-save-exit"),
                    cfg.ui.save_setup_on_exit,
                ),
                Field::toggle("ui.clock", t("opt-clock"), cfg.ui.clock),
                Field::toggle(
                    "ui.window_title",
                    t("opt-window-title"),
                    cfg.ui.window_title,
                ),
            ],
            FormKind::Confirmations => vec![
                Field::toggle(
                    "general.confirm_delete",
                    t("opt-confirm-delete"),
                    cfg.general.confirm_delete,
                ),
                Field::toggle(
                    "general.confirm_overwrite",
                    t("opt-confirm-overwrite"),
                    cfg.general.confirm_overwrite,
                ),
                Field::toggle(
                    "general.confirm_exit",
                    t("opt-confirm-exit"),
                    cfg.general.confirm_exit,
                ),
                Field::Separator,
                Field::Dim(t("opt-confirm-editor")),
            ],
        };
        // Five of these titles are menu labels, and a menu label carries the `&` that marks
        // its key: a dialog's frame is not a menu row, so the marker comes off here.
        let title = fcmd_ui::mnemonic(&i18n.t(match kind {
            FormKind::Site => "site-new",
            FormKind::Find => "find-title",
            FormKind::Replace => "replace-title",
            FormKind::Pack => "pack-title",
            FormKind::MultiRename => "rename-title",
            FormKind::Unpack => "unpack-title",
            FormKind::Attributes => "attr-title",
            FormKind::Copy => "copy-title",
            FormKind::Checksum => "sum-title",
            FormKind::Split => "split-title",
            FormKind::Encode => "encode-title",
            FormKind::Dupes => "dupes-title",
            FormKind::AiService => "ai-service-title",
            FormKind::Recode => "recode-title",
            FormKind::Compare => "cmp-title",
            FormKind::Drives => "drives-title",
            FormKind::Sync => "sync-title",
            FormKind::Search => "search-title",
            FormKind::EditorReplace => "editor-replace-title",
            FormKind::HexReplace | FormKind::HexReplaceAsk => "hex-replace-title",
            FormKind::Link => "link-title",
            FormKind::Mkdir => "menu-mkdir",
            #[cfg(any(fcmd_registry, all(test, feature = "registry")))]
            FormKind::Registry => "drive-registry",
            FormKind::Highlight => "hl-new",
            FormKind::FilterSet => "filter-new",
            FormKind::SortGroup => "sg-title",
            FormKind::MaskGroup => "mg-title",
            FormKind::EditorSettings => "menu-editor-settings",
            FormKind::ViewerSettings => "menu-viewer-settings",
            FormKind::System => "menu-system-settings",
            FormKind::Panel => "menu-panel-settings",
            FormKind::Interface => "menu-interface-settings",
            FormKind::Confirmations => "menu-confirmations",
        }))
        .0;
        let cursor = fields.iter().position(Field::selectable).unwrap_or(0);
        Form {
            pages: Vec::new(),
            page: 0,
            kind,
            title,
            fields,
            cursor,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// The session editor: a stored connection, or a new one when `site` is `None`
    /// (SPEC 10 §3.5).
    pub fn site(site: Option<(usize, &fcmd_config::SiteCfg)>, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let blank = fcmd_config::SiteCfg::default();
        let (index, cfg) = match site {
            Some((index, cfg)) => (Some(index), cfg),
            None => (None, &blank),
        };
        let auth = cfg.auth.clone().unwrap_or_else(|| "agent".to_string());
        let (auth_kind, key_path) = match auth.split_once(':') {
            Some(("key", path)) => ("key", path.to_string()),
            _ => (auth.as_str(), String::new()),
        };
        let scheme = match fcmd_core::Scheme::parse(&cfg.scheme) {
            Some(known) if known.is_remote() => known.as_str().to_string(),
            // A `[[site]]` with a scheme this build does not know is shown as what it is
            // closest to rather than silently turned into something else; the dialog's own
            // validation then says so when OK is pressed.
            _ => "sftp".to_string(),
        };
        // Four pages, in FAR's own order and under FAR's own names: the session itself, the
        // environment it runs in, the directories it starts in, and the page for the
        // protocol. The protocol page is the one that changes with the protocol, so the one
        // that does not apply is drawn grey — an SFTP key file on an FTP session is a
        // setting that would do nothing.
        let sftp = scheme == "sftp";
        let fields = vec![
            // Session
            Field::text("site.id", t("site-name"), cfg.id.clone()),
            choice(
                "site.scheme",
                t("site-protocol"),
                &[
                    ("sftp", t("site-protocol-sftp")),
                    ("ftp", t("site-protocol-ftp")),
                    ("ftps", t("site-protocol-ftps")),
                    ("dav", t("site-protocol-dav")),
                    ("davs", t("site-protocol-davs")),
                    ("imap", t("site-protocol-imap")),
                    ("imaps", t("site-protocol-imaps")),
                    ("link", t("site-protocol-link")),
                ],
                &scheme,
            ),
            Field::text("site.host", t("site-host"), cfg.host.clone()),
            // The two rows mean something else for a Link site, and the dialog says so
            // rather than growing a second set of them.
            Field::Note(t("site-link-note")),
            Field::text(
                "site.port",
                t("site-port"),
                cfg.port.map(|p| p.to_string()).unwrap_or_default(),
            ),
            Field::text(
                "site.user",
                t("site-user"),
                cfg.user.clone().unwrap_or_default(),
            ),
            Field::Separator,
            choice(
                "site.auth",
                t("site-auth"),
                // FTP has no agent and no keys: it reads `ask`, and a user called
                // `anonymous` or `ftp` logs in without being asked at all.
                &[
                    ("agent", t("site-auth-agent")),
                    ("key", t("site-auth-key")),
                    ("ask", t("site-auth-ask")),
                ],
                auth_kind,
            ),
            // No password row, and that is deliberate: a password in a configuration file is
            // a password in everybody's backups. `ask` is answered at the moment of
            // connecting and kept for as long as the connection is.
            Field::Note(t("site-password-note")),
            // Environment
            Field::text(
                "site.keepalive_secs",
                t("site-keepalive"),
                cfg.keepalive_secs
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
            ),
            Field::toggle(
                "site.compress",
                t("site-compress"),
                cfg.compress == Some(true),
            ),
            Field::text(
                "site.max_kbps",
                t("site-max-kbps"),
                cfg.max_kbps.map(|k| k.to_string()).unwrap_or_default(),
            ),
            Field::Dim(t("site-env-eol")),
            Field::Dim(t("site-env-utf8")),
            // Directories
            Field::text(
                "site.start_dir",
                t("site-start-dir"),
                cfg.start_dir.clone().unwrap_or_default(),
            ),
            Field::text(
                "site.group",
                t("site-group"),
                cfg.group.clone().unwrap_or_default(),
            ),
            // The protocol's own page.
            Field::text("site.key", t("site-key-file"), key_path),
            Field::text(
                "site.jump",
                t("site-jump"),
                cfg.jump.clone().unwrap_or_default(),
            ),
            Field::Note(t("site-jump-note")),
            Field::Dim(t("site-sftp-ciphers")),
        ];
        let pages = vec![
            Page {
                label: t("site-page-session"),
                from: 0,
                to: 9,
                enabled: true,
            },
            Page {
                label: t("site-page-environment"),
                from: 9,
                to: 14,
                enabled: true,
            },
            Page {
                label: t("site-page-directories"),
                from: 14,
                to: 16,
                enabled: true,
            },
            Page {
                label: t("site-page-sftp"),
                from: 16,
                to: 20,
                enabled: sftp,
            },
        ];
        Form {
            pages,
            page: 0,
            kind: FormKind::Site,
            title: i18n.t(if index.is_some() {
                "site-edit"
            } else {
                "site-new"
            }),
            fields,
            cursor: 0,
            site: index,
            button: None,
            // Three answers, as FAR's own session editor has: keep it, keep it and go there
            // now, or leave it alone.
            buttons: vec![
                i18n.t("btn-ok"),
                i18n.t("btn-connect"),
                i18n.t("btn-cancel"),
            ],
        }
    }

    /// One colour group (SPEC 10 §3.11), or a new one when `group` is `None`.
    ///
    /// Every row is the same word the configuration file takes, because it is the same
    /// condition set: somebody who learned the dialog can write the file, and the other way
    /// round. The two inks take a colour or the name of a theme colour, which is why they are
    /// text rows rather than a palette.
    /// One `[[mask_group]]`: the name a mask field writes between angle brackets, and the
    /// masks it stands for (SPEC 02 §5b).
    pub fn mask_group(group: Option<&fcmd_config::MaskGroupCfg>, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let blank = fcmd_config::MaskGroupCfg::default();
        let g = group.unwrap_or(&blank);
        let fields = vec![
            Field::text("mg.name", t("mg-name"), g.name.clone()),
            Field::Separator,
            Field::text("mg.mask", t("mg-mask"), g.mask.clone()),
            Field::Separator,
            Field::Dim(t("mg-hint")),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::MaskGroup,
            title: t("mg-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// One `[[sort_group]]` band: what to call it, what falls into it, and which side of the
    /// ungrouped files it sits on (SPEC 02 §4).
    pub fn sort_group(group: Option<&fcmd_config::SortGroupCfg>, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let blank = fcmd_config::SortGroupCfg::default();
        let g = group.unwrap_or(&blank);
        let fields = vec![
            Field::text("sg.name", t("sg-name"), g.name.clone()),
            Field::Separator,
            Field::text("sg.mask", t("sg-mask"), g.mask.clone()),
            choice(
                "sg.place",
                t("sg-place"),
                &[("front", t("sg-place-front")), ("back", t("sg-place-back"))],
                if g.place == "back" { "back" } else { "front" },
            ),
            Field::Separator,
            Field::Dim(t("sg-hint")),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::SortGroup,
            title: t("sg-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    pub fn highlight(group: Option<&fcmd_config::HighlightCfg>, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let blank = fcmd_config::HighlightCfg::default();
        let g = group.unwrap_or(&blank);
        let fields = vec![
            Field::text("hl.name", t("hl-name"), g.name.clone()),
            Field::Separator,
            Field::text("hl.mask", t("hl-mask"), g.mask.clone()),
            choice(
                "hl.kind",
                t("hl-kind"),
                &[
                    ("", t("hl-kind-both")),
                    ("file", t("hl-kind-file")),
                    ("dir", t("hl-kind-dir")),
                ],
                &g.kind,
            ),
            Field::text("hl.size", t("hl-size"), g.size.clone()),
            Field::text("hl.age", t("hl-age"), g.age.clone()),
            choice(
                "hl.date_field",
                t("hl-date-field"),
                &[
                    ("write", t("col-modified")),
                    ("create", t("col-created")),
                    ("access", t("col-accessed")),
                ],
                if g.date_field.is_empty() {
                    "write"
                } else {
                    &g.date_field
                },
            ),
            Field::text("hl.attrs", t("hl-attrs"), g.attrs.clone()),
            Field::Separator,
            Field::text("hl.fg", t("hl-fg"), g.fg.clone()),
            Field::text("hl.bg", t("hl-bg"), g.bg.clone()),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Highlight,
            title: t(if group.is_some() { "hl-edit" } else { "hl-new" }),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// One named filter, or a new one: the highlight group's conditions in its own words,
    /// without the inks — the two are one condition set (SPEC 02 §5).
    pub fn filter_set(filter: Option<&fcmd_config::FilterCfg>, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let blank = fcmd_config::FilterCfg::default();
        let f = filter.unwrap_or(&blank);
        let fields = vec![
            Field::text("fl.name", t("hl-name"), f.name.clone()),
            Field::Note(t("filter-name-hint")),
            Field::Separator,
            Field::text("fl.mask", t("hl-mask"), f.mask.clone()),
            choice(
                "fl.kind",
                t("hl-kind"),
                &[
                    ("", t("hl-kind-both")),
                    ("file", t("hl-kind-file")),
                    ("dir", t("hl-kind-dir")),
                ],
                &f.kind,
            ),
            Field::text("fl.size", t("hl-size"), f.size.clone()),
            Field::text("fl.age", t("hl-age"), f.age.clone()),
            choice(
                "fl.date_field",
                t("hl-date-field"),
                &[
                    ("write", t("col-modified")),
                    ("create", t("col-created")),
                    ("access", t("col-accessed")),
                ],
                if f.date_field.is_empty() {
                    "write"
                } else {
                    &f.date_field
                },
            ),
            Field::text("fl.attrs", t("hl-attrs"), f.attrs.clone()),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::FilterSet,
            title: t(if filter.is_some() {
                "filter-edit"
            } else {
                "filter-new"
            }),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// Find file (SPEC 06 §1), filled in with what was searched for last — a search is very
    /// often the same one again with one thing changed.
    ///
    /// `words` is whether a language model is set up: the row that names the key for
    /// saying the search in words is only there when the key would do something.
    pub fn find(last: &crate::app::FindSpec, index: bool, words: bool, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let mut fields = vec![
            Field::text("find.mask", t("find-mask"), last.mask.clone()),
            // Right under the row it changes the meaning of.
            Field::toggle("find.fuzzy", t("find-fuzzy"), last.fuzzy),
            Field::text("find.size", t("find-size"), last.size.clone()),
            Field::text("find.age", t("find-age"), last.age.clone()),
            Field::text("find.meta", t("find-meta"), last.meta.clone()),
            Field::text("find.text", t("find-text"), last.text.clone()),
            Field::toggle("find.case", t("find-case"), last.case_sensitive),
            Field::toggle("find.words", t("find-words"), last.whole_words),
            Field::toggle("find.hex", t("find-hex"), last.hex),
            Field::toggle("find.not", t("find-not"), last.not_containing),
            Field::Separator,
            choice(
                "find.scope",
                t("find-scope"),
                &[
                    ("tree", t("find-scope-tree")),
                    ("panel", t("find-scope-panel")),
                    ("selection", t("find-scope-selection")),
                    ("root", t("find-scope-root")),
                    ("other", t("find-scope-other")),
                ],
                last.scope.as_str(),
            ),
            Field::toggle("find.links", t("find-links"), last.follow_links),
            Field::toggle("find.dirs", t("find-dirs"), last.directories),
            // Off unless asked for: opening every container of a whole drive is a search of a
            // different size, and one nobody should start by accident.
            Field::toggle("find.archives", t("find-archives"), last.in_archives),
        ];
        // Asking the index is a row only where the configuration has not ruled it out; a
        // dialog without the row answers "no" for it, which is the same thing.
        if index {
            fields.push(Field::toggle("find.index", t("find-index"), last.index));
        }
        fields.push(Field::Separator);
        // The two keys nothing else on the dialog would tell one about (SPEC 06 §1c).
        fields.push(Field::Dim(t("find-keys")));
        if words {
            fields.push(Field::Dim(t("find-keys-ai")));
        }
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Find,
            title: t("find-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// Whether a toggle row is on, by key. `false` when there is no such row, which is what a
    /// dialog that does not offer the option should mean.
    /// Is the cursor on the row with this key?
    pub fn on_key(&self, want: &str) -> bool {
        matches!(
            self.fields.get(self.cursor),
            Some(
                Field::Toggle { key, .. }
                    | Field::Text { key, .. }
                    | Field::Choice { key, .. }
                    | Field::Tri { key, .. }
            ) if *key == want
        )
    }

    pub fn toggle_value(&self, want: &str) -> bool {
        self.fields
            .iter()
            .any(|f| matches!(f, Field::Toggle { key, on, .. } if *key == want && *on))
    }

    /// What a box answered, where "nothing" is one of the answers: `Some` from an ordinary
    /// box and from a three-state one that was given a value, `None` from a three-state box
    /// left at `[?]` and from a row this dialog does not have at all. Both of those mean the
    /// same thing to whoever applies it — leave this alone — which is why they are one value.
    pub fn tri_value(&self, want: &str) -> Option<bool> {
        self.fields.iter().find_map(|f| match f {
            Field::Toggle { key, on, .. } if *key == want => Some(*on),
            Field::Tri { key, state, .. } if *key == want => *state,
            _ => None,
        })
    }

    /// The value a choice row is on, by key — or the one its group of round boxes is on,
    /// which is the same question asked of a control that happens to be drawn as rows.
    pub fn choice_value(&self, want: &str) -> String {
        for field in &self.fields {
            match field {
                Field::Choice {
                    key,
                    options,
                    chosen,
                    ..
                } if *key == want => {
                    return options
                        .get(*chosen)
                        .map(|(v, _)| v.clone())
                        .unwrap_or_default();
                }
                Field::Radio { key, value, on, .. } if *key == want && *on => return value.clone(),
                _ => {}
            }
        }
        String::new()
    }

    /// Replace across files. `files` is how many are selected, which the dialog says out loud
    /// because the one thing a user must not get wrong here is *what* it will rewrite.
    pub fn replace(last: &fcmd_jobs::ReplaceOptions, files: usize, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::text("replace.needle", t("replace-needle"), last.needle.clone()),
            Field::text("replace.with", t("replace-with"), last.replacement.clone()),
            Field::toggle("replace.case", t("replace-case"), last.case_sensitive),
            Field::toggle("replace.words", t("replace-words"), last.whole_words),
            Field::toggle("replace.pattern", t("replace-pattern"), last.pattern),
            Field::toggle("replace.hex", t("replace-hex"), last.hex),
            Field::Separator,
            Field::Dim(i18n.t_args("replace-scope", &[("count", (files as i64).into())])),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Replace,
            title: t("replace-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `Shift+F1`: the archive to build, out of what is selected.
    pub fn pack(
        name: String,
        format: fcmd_arc::Format,
        solid: bool,
        files: usize,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        // The writable ones, not every one this program reads: a list that offered `ar` would
        // be promising a `.deb` it cannot make.
        let formats: Vec<(&str, String)> = fcmd_arc::Format::writable_formats()
            .into_iter()
            .map(|f| (f.extension(), f.label().to_string()))
            .collect();
        let levels = [
            ("normal", t("pack-level-normal")),
            ("fast", t("pack-level-fast")),
            ("best", t("pack-level-best")),
        ];
        let fields = vec![
            Field::text("pack.name", t("pack-name"), name),
            choice(
                "pack.format",
                t("pack-format"),
                &formats,
                format.extension(),
            ),
            choice("pack.level", t("pack-level"), &levels, "normal"),
            // 7-Zip's *solid*, and only a 7z does anything with it: the files share one
            // compressed stream, which is smaller and makes reading one of them decode
            // everything in front of it. A tar is solid anyway and a zip cannot be.
            Field::toggle("pack.solid", t("pack-solid"), solid),
            // FAR's `Delete files after archiving`. Off, and it stays off between dialogs:
            // an archiver that quietly removes the originals is a bad surprise once.
            Field::toggle("pack.delete", t("pack-delete-after"), false),
            Field::Separator,
            Field::Dim(i18n.t_args("pack-scope", &[("count", (files as i64).into())])),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Pack,
            title: t("pack-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// The multi-rename dialog (SPEC 03 §8): the masks, a search, the case and the counter,
    /// and under them the preview, which [`Form::set_preview`] writes after every key.
    pub fn multi_rename(opts: &fcmd_core::rename::Options, i18n: &I18n) -> Form {
        use fcmd_core::rename::Case;
        let t = |id: &str| i18n.t(id);
        let case = match opts.case {
            Case::Unchanged => "same",
            Case::Lower => "lower",
            Case::Upper => "upper",
            Case::Title => "title",
            Case::Sentence => "sentence",
        };
        let cases = [
            ("same", t("rename-case-same")),
            ("lower", t("rename-case-lower")),
            ("upper", t("rename-case-upper")),
            ("title", t("rename-case-title")),
            ("sentence", t("rename-case-sentence")),
        ];
        let fields = vec![
            Field::text("ren.name", t("rename-name"), opts.name.clone()),
            Field::text("ren.ext", t("rename-ext"), opts.ext.clone()),
            Field::text("ren.search", t("rename-search"), opts.search.clone()),
            Field::text("ren.replace", t("rename-replace"), opts.replace.clone()),
            Field::toggle("ren.regex", t("rename-regex"), opts.regex),
            choice("ren.case", t("rename-case"), &cases, case),
            Field::text(
                "ren.counter",
                t("rename-counter"),
                format!(
                    "{},{},{}",
                    opts.counter_start, opts.counter_step, opts.counter_width
                ),
            ),
            Field::Note(t("rename-fields")),
            Field::Separator,
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::MultiRename,
            title: t("rename-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// Replace the lines under the dialog's last separator: the multi-rename preview, which
    /// changes with every key and is not a row anybody can stand on.
    pub fn set_preview(&mut self, lines: Vec<String>) {
        if let Some(at) = self.fields.iter().rposition(|f| *f == Field::Separator) {
            self.fields.truncate(at + 1);
        }
        self.fields.extend(lines.into_iter().map(Field::Note));
    }

    /// `F5` and `F6`: where it goes, and under what rules.
    ///
    /// It replaces a one-line prompt, and every row below the first is something the engine
    /// could already do and the prompt had no way to ask for. The defaults are the prompt's
    /// behaviour exactly, so somebody who types a path and presses Enter gets what they got
    /// before and need not read the rest.
    #[allow(clippy::too_many_arguments)]
    pub fn copy(
        target: String,
        moving: bool,
        what: String,
        conflict: &str,
        only_newer: bool,
        follow_links: bool,
        verify: bool,
        filter: &str,
        on_error: &str,
        keep: fcmd_jobs::Preserve,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        let errors = [
            ("ask", t("copy-error-ask")),
            ("skip", t("copy-error-skip")),
            ("stop", t("copy-error-stop")),
        ];
        let policies = [
            ("ask", t("copy-conflict-ask")),
            ("overwrite", t("copy-conflict-overwrite")),
            ("newer", t("copy-conflict-newer")),
            ("size", t("copy-conflict-size")),
            ("skip", t("copy-conflict-skip")),
            ("rename", t("copy-conflict-rename")),
            ("append", t("copy-conflict-append")),
        ];
        let mut fields = vec![
            Field::Note(what),
            Field::text("copy.target", t("copy-target"), target),
            Field::Separator,
            // FAR asks this as a column of round boxes rather than as one row that cycles,
            // and six answers to "what if it is already there" are worth seeing at once:
            // *rename* and *append* are the two nobody finds by pressing `→` hopefully.
            Field::Note(t("copy-conflict")),
        ];
        fields.extend(radios("copy.conflict", &policies, conflict));
        fields.extend([
            Field::Separator,
            // FAR has this as a box of its own as well as a policy, and the two are not the
            // same: the box holds even when the policy says to overwrite, or when the user
            // has already answered "overwrite all" to a question.
            Field::toggle("copy.only_newer", t("copy-only-newer"), only_newer),
            // One row that cycles rather than three more round boxes: the answer is chosen
            // once, before the copy, so a long one left alone does not stop on the first
            // file it cannot write (FAR's issue #597).
            choice("copy.on_error", t("copy-on-error"), &errors, on_error),
            Field::Separator,
            Field::text("copy.filter", t("copy-filter"), filter.to_string()),
            Field::Separator,
            // Off, and FAR's default too: a copy that silently turned links into copies of
            // what they point at would duplicate a tree the first time somebody tried it.
            Field::toggle("copy.follow_links", t("copy-follow-links"), follow_links),
            // The three start as `operations.preserve` says, which is all three unless the
            // configuration was told otherwise.
            Field::toggle("copy.times", t("copy-keep-times"), keep.mtime),
            Field::toggle("copy.mode", t("copy-keep-mode"), keep.mode),
            // The tags and labels a desktop keeps beside the bytes. A destination with
            // nowhere to put them takes the file without them and the copy says nothing:
            // it is a courtesy, like the other two.
            Field::toggle("copy.xattrs", t("copy-keep-xattrs"), keep.xattrs),
            // Every file read back and compared before it counts — and before a move takes
            // the original away. Off by default: it reads everything twice.
            Field::toggle("copy.verify", t("copy-verify"), verify),
        ]);
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Copy,
            title: t(if moving {
                "copy-title-move"
            } else {
                "copy-title"
            }),
            fields,
            cursor: 1,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// Which way to synchronise two directories, and what counts as the same (SPEC 03 §10).
    ///
    /// Every row here changes what the *table* will say, not what will happen: the table is
    /// the question, and this is only how it is worked out. So the defaults are the two that
    /// cannot lose anything — walk the trees, leave extras alone — and the two that can are
    /// off until somebody ticks them.
    pub fn sync(
        left: String,
        right: String,
        options: &fcmd_jobs::sync::Options,
        name: String,
        report: String,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::Note(i18n.t_args(
                "sync-between",
                &[("left", left.into()), ("right", right.into())],
            )),
            Field::toggle("sync.recursive", t("sync-recursive"), options.recursive),
            Field::Separator,
            // Off: one way, the left panel being the source, which is what a backup is and
            // what somebody who has not thought about it expects.
            Field::toggle("sync.both_ways", t("sync-both-ways"), options.both_ways),
            Field::toggle(
                "sync.delete_extra",
                t("sync-delete-extra"),
                options.delete_extra,
            ),
            Field::Separator,
            // Off: the size and the time answer it for almost nothing, and reading every byte
            // of both trees to be sure is a choice somebody should make deliberately.
            Field::toggle("sync.by_content", t("sync-by-content"), options.by_content),
            Field::text(
                "sync.filter",
                t("sync-filter"),
                options
                    .filter
                    .as_ref()
                    .map(|f| f.source().to_string())
                    .unwrap_or_default(),
            ),
            Field::Separator,
            // Empty, both of them, for the run nobody will want again: a report is written
            // only where one was asked for, and a pair is kept only under a name.
            Field::text("sync.report", t("sync-report"), report),
            Field::text("sync.name", t("sync-name"), name),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Sync,
            title: t("sync-title"),
            fields,
            cursor: 1,
            site: None,
            button: None,
            // The middle one opens the list of what has been saved: the dialog is where one
            // goes to synchronise, so it is where the saved ones should be on offer.
            buttons: vec![
                i18n.t("btn-ok"),
                i18n.t("sync-saved-button"),
                i18n.t("btn-cancel"),
            ],
        }
    }

    /// `Files → Encode`: which encoding, how long a line, and whether the result is cut
    /// into parts (SPEC 03 §9a).
    ///
    /// Three rows, and only the first has to be looked at. The line length and the part
    /// size are empty for "what the format usually has" and "one file", because those are
    /// what one wants nine times in ten and a number already in the field would have to be
    /// read and agreed with every time.
    pub fn encode(what: String, format: &str, line: String, part: String, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        // The names of the formats are names: the same in every language.
        let formats: Vec<(&str, String)> = fcmd_core::codec::Format::FILES
            .iter()
            .map(|format| (format.id(), format.name().to_string()))
            .collect();
        let fields = vec![
            Field::Note(what),
            choice("encode.format", t("encode-format"), &formats, format),
            Field::Separator,
            Field::text("encode.line", t("encode-line"), line),
            Field::Note(t("encode-line-hint")),
            Field::text("encode.part", t("encode-part"), part),
            Field::Note(t("encode-part-hint")),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Encode,
            title: t("encode-title"),
            fields,
            cursor: 1,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `Files → Split file`: where the pieces go and how big each one is.
    pub fn split(what: String, target: String, size: String, count: String, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::Note(what),
            Field::text("split.target", t("split-target"), target),
            // Total Commander's sizes are a list; ours is the size grammar of the filters, so
            // `1440K`, `700M` and `4G` are all one row.
            Field::text("split.size", t("split-size"), size),
            Field::Note(t("split-size-hint")),
            // Double Commander's other way of asking: how many, rather than how big. Filled
            // in, it decides, and the size row above is not read.
            Field::text("split.count", t("split-count"), count),
            Field::Note(t("split-count-hint")),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Split,
            title: t("split-title"),
            fields,
            cursor: 2,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `Commands → Find duplicate files`: where, how small a file still counts, and whether
    /// the copies come back selected (SPEC 06 §13).
    pub fn dupes(what: String, min_size: String, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::Note(what),
            Field::toggle("dupes.recursive", t("dupes-recursive"), true),
            Field::text("dupes.min_size", t("dupes-min-size"), min_size),
            Field::Note(t("dupes-min-size-hint")),
            Field::toggle("dupes.select", t("dupes-select"), true),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Dupes,
            title: t("dupes-title"),
            fields,
            cursor: 1,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-search"), i18n.t("btn-cancel")],
        }
    }

    /// One AI service, as the session dialog is one server: what it is called, which
    /// protocol it speaks, where, which model, and where its key is.
    pub fn ai_service(cfg: &fcmd_config::AiCfg, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let apis = [
            ("openai", t("ai-api-openai")),
            ("anthropic", t("ai-api-anthropic")),
            ("ollama", t("ai-api-ollama")),
        ];
        let fields = vec![
            Field::text("ai.name", t("ai-field-name"), cfg.name.clone()),
            choice("ai.api", t("ai-field-api"), &apis, &cfg.api),
            Field::text("ai.url", t("ai-field-url"), cfg.url.clone()),
            Field::text("ai.model", t("ai-field-model"), cfg.model.clone()),
            Field::text(
                "ai.token_env",
                t("ai-field-token-env"),
                cfg.token_env.clone(),
            ),
            Field::Note(t("ai-field-token-note")),
            Field::text("ai.system", t("ai-field-system"), cfg.system.clone()),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::AiService,
            title: t("ai-service-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// What to hash, with what, and where the list goes (SPEC 03 §9).
    ///
    /// The name is offered rather than fixed because the two conventions disagree and both are
    /// right: a commander writes `project.sha256` beside the directory it is about, and a
    /// Linux release writes `SHA256SUMS`. Either is read by `sha256sum -c`.
    pub fn checksum(
        what: String,
        algorithm: fcmd_jobs::Algorithm,
        name: String,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        let algorithms = [
            ("sha256", "SHA-256".to_string()),
            ("sha1", "SHA-1".to_string()),
            ("md5", "MD5".to_string()),
            // Last, and on purpose: it is an error check and not a hash, and a list of these
            // is written as a `.sfv` rather than in the shape the other three share.
            ("crc32", "CRC32 (.sfv)".to_string()),
        ];
        let fields = vec![
            Field::Note(what),
            choice(
                "sum.algorithm",
                t("sum-algorithm"),
                &algorithms,
                algorithm.as_str(),
            ),
            Field::Separator,
            // On: one list for the lot is what `sha256sum * > SHA256SUMS` gives and what the
            // tool that checks it expects to be handed.
            Field::toggle("sum.one_file", t("sum-one-file"), true),
            Field::text("sum.name", t("sum-name"), name),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Checksum,
            title: t("sum-title"),
            fields,
            cursor: 1,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// What to write the selected files as: a code page, and line endings (SPEC 03 §13).
    ///
    /// Three questions, and the first of them is the one that matters: *what are they now*.
    /// A file's code page is not written down anywhere, so the honest default is to work it
    /// out per file and say so, and the other rows exist for the file that was guessed wrong
    /// — a `.txt` of nothing but ASCII looks like every page at once.
    pub fn recode(i18n: &I18n, count: usize) -> Form {
        let t = |id: &str| i18n.t(id);
        let mut pages: Vec<(&str, String)> = vec![("auto", t("recode-auto"))];
        for page in fcmd_view::Codepage::ALL {
            pages.push((page.id(), page.name().to_string()));
        }
        let targets: Vec<(&str, String)> = fcmd_view::Codepage::ALL
            .iter()
            .map(|page| (page.id(), page.name().to_string()))
            .collect();
        let endings = [
            ("keep", t("recode-eol-keep")),
            ("lf", "LF (Unix)".to_string()),
            ("crlf", "CRLF (DOS)".to_string()),
        ];
        let fields = vec![
            Field::Note(i18n.t_args("recode-what", &[("count", (count as i64).into())])),
            choice("recode.from", t("recode-from"), &pages, "auto"),
            choice("recode.to", t("recode-to"), &targets, "utf8"),
            Field::Separator,
            choice("recode.eol", t("recode-eol"), &endings, "keep"),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Recode,
            title: t("recode-title"),
            fields,
            cursor: 1,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// What counts as the same file, before the two panels are compared (SPEC 03 §11).
    ///
    /// FAR has this as a plugin with a dialog of its own, and the dialog is the point: the
    /// answer to "are these two folders the same" depends entirely on what one means by the
    /// same, and that changes with the job. A tree copied by something that dropped the
    /// timestamps has to be compared by its bytes; two checkouts of one repository differ in
    /// every line ending and in nothing else; a memory stick keeps the time to the nearest
    /// two seconds. Every row here is one of those.
    pub fn compare(cfg: &fcmd_config::CompareCfg, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::toggle("compare.case", t("cmp-case"), cfg.case),
            Field::Separator,
            Field::toggle("compare.size", t("cmp-size"), cfg.size),
            Field::toggle("compare.time", t("cmp-time"), cfg.time),
            Field::text("compare.seconds", t("cmp-seconds"), cfg.seconds.to_string()),
            Field::Separator,
            Field::toggle("compare.contents", t("cmp-contents"), cfg.contents),
            Field::toggle(
                "compare.when_time_differs",
                t("cmp-when-time"),
                cfg.when_time_differs,
            ),
            Field::text(
                "compare.fragment_kb",
                t("cmp-fragment"),
                cfg.fragment_kb.to_string(),
            ),
            Field::toggle("compare.ignore_eol", t("cmp-ignore-eol"), cfg.ignore_eol),
            Field::Separator,
            Field::toggle("compare.subdirs", t("cmp-subdirs"), cfg.subdirs),
            Field::text("compare.depth", t("cmp-depth"), cfg.depth.to_string()),
            Field::Separator,
            Field::toggle(
                "compare.selected_only",
                t("cmp-selected"),
                cfg.selected_only,
            ),
            Field::toggle("compare.stop_on_first", t("cmp-stop"), cfg.stop_on_first),
            Field::toggle("compare.newer_only", t("cmp-newer"), cfg.newer_only),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Compare,
            title: t("cmp-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `F9` inside the change-drive dialog: the same switches its `Ctrl`-and-a-digit keys
    /// work, as a dialog of boxes — which is what FAR's own `F9` there opens.
    ///
    /// The keys are faster for somebody who knows them and this is how anybody finds out
    /// they exist, so each row says which key it is.
    pub fn drives(cfg: &fcmd_config::DrivesCfg, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        // The digit each row answers to, in front of its label: the dialog is also the list
        // of the keys.
        let row = |key: &'static str, digit: char, id: &str, on: bool| -> Field {
            Field::toggle(key, format!("Ctrl+{digit}  {}", t(id)), on)
        };
        let fields = vec![
            row("drives.show_type", '1', "drives-col-type", cfg.show_type),
            row(
                "drives.show_device",
                '2',
                "drives-col-device",
                cfg.show_device,
            ),
            row("drives.show_label", '3', "drives-col-label", cfg.show_label),
            row("drives.show_fs", '4', "drives-col-fs", cfg.show_fs),
            row("drives.show_size", '5', "drives-col-size", cfg.show_size),
            Field::Separator,
            row(
                "drives.show_removable",
                '6',
                "drives-col-removable",
                cfg.show_removable,
            ),
            row(
                "drives.show_panels",
                '7',
                "drives-col-panels",
                cfg.show_panels,
            ),
            row(
                "drives.show_optical",
                '8',
                "drives-col-optical",
                cfg.show_optical,
            ),
            row(
                "drives.show_network",
                '9',
                "drives-col-network",
                cfg.show_network,
            ),
            Field::Separator,
            // One box per panel, so the list holds what this machine is used for.
            Field::toggle("drives.panels.netbox", t("drive-netbox"), cfg.panels.netbox),
            Field::toggle(
                "drives.panels.processes",
                t("drive-processes"),
                cfg.panels.processes,
            ),
            Field::toggle(
                "drives.panels.sockets",
                t("drive-sockets"),
                cfg.panels.sockets,
            ),
            Field::toggle(
                "drives.panels.programs",
                t("drive-programs"),
                cfg.panels.programs,
            ),
            Field::toggle(
                "drives.panels.services",
                t("drive-services"),
                cfg.panels.services,
            ),
            Field::toggle(
                "drives.panels.startup",
                t("drive-startup"),
                cfg.panels.startup,
            ),
            Field::toggle("drives.panels.tools", t("drive-tools"), cfg.panels.tools),
            Field::toggle("drives.panels.temp", t("drive-temp"), cfg.panels.temp),
            Field::toggle("drives.panels.trash", t("drive-trash"), cfg.panels.trash),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Drives,
            title: t("drives-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `Alt+F6`: a link to the file under the cursor.
    ///
    /// Three kinds, and which one to use is a real choice rather than a detail. A **relative**
    /// symbolic link survives the whole tree being moved, copied or mounted somewhere else,
    /// because it says "the file next to me"; an **absolute** one survives the link alone
    /// being moved to another directory, because it says where the file is; a **hard** link is
    /// not a pointer at all but a second name for the same bytes, which survives the original
    /// name being deleted and cannot cross a filesystem or name a directory.
    pub fn link(what: String, name: String, kind: fcmd_jobs::LinkKind, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let kinds = [
            ("symlink-relative", t("link-kind-relative")),
            ("symlink-absolute", t("link-kind-absolute")),
            ("hard", t("link-kind-hard")),
        ];
        let fields = vec![
            Field::Note(what),
            Field::text("link.name", t("link-name"), name),
            Field::Separator,
            choice("link.kind", t("link-kind"), &kinds, kind.as_str()),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Link,
            title: t("link-title"),
            fields,
            // On the name: it is the one field anybody edits, and the kind is remembered from
            // the last time.
            cursor: 1,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `F7`: the folder to make, and a box for going into it.
    ///
    /// It was a one-line prompt, and still reads as one: the cursor is on the name and
    /// `Enter` answers. The box is what the prompt had no room for — `mkdir x && cd x`, which
    /// is what a folder is made for more often than not — and it starts as it was last left.
    pub fn mkdir(enter: bool, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::text("mkdir.name", t("mkdir-name"), ""),
            Field::Separator,
            Field::toggle("mkdir.enter", t("mkdir-enter"), enter),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Mkdir,
            // The menu's own words for it, without the `&` that marks the menu's key.
            title: fcmd_ui::mnemonic(&t("menu-mkdir")).0,
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// `Ctrl+A`: what a file *is*, rather than what is in it.
    ///
    /// The rows are what the platform has. Unix has a mode and two timestamps; Windows has
    /// four attribute bits and the same timestamps; a file on a server has a mode and a
    /// modification time. They overlap in one place — read-only, which on Unix is the write
    /// bits — so that is offered everywhere and the rest where it exists.
    ///
    /// A row left alone changes nothing. That is why the mode's boxes start from what the
    /// file has and the times start empty: a blank time field means "leave it", and a time
    /// typed in means that time, for every path the dialog was opened on.
    pub fn attributes(facts: &AttrFacts, i18n: &I18n) -> Form {
        let AttrFacts {
            what,
            count,
            mode,
            flags,
            times,
            owner,
            directories,
            win_attributes,
            in_archive,
            mixed_mode: _,
            mixed_attributes: _,
            mixed_readonly: _,
        } = facts;
        let (count, mode, flags, directories) = (*count, *mode, *flags, *directories);
        let in_archive = *in_archive;
        let win_attributes = *win_attributes;
        let owner = owner.as_deref();
        let t = |id: &str| i18n.t(id);
        let bits = fcmd_jobs::Mode::of(mode.unwrap_or(0o644));
        let mut fields = vec![Field::Note(if count == 1 {
            what.to_string()
        } else {
            i18n.t_args("attr-count", &[("count", (count as i64).into())])
        })];
        // Whose it is, as `user:group`, and on Unix a row to type a different answer in —
        // `chown`, which is what Midnight Commander's own dialog does. Either half may be a
        // name or a number, and a half left empty leaves that half alone.
        //
        // What the kernel refuses comes back named: giving a file away needs a privilege an
        // ordinary user has not got, and a group can only be set to one the user is in. The
        // dialog does not ask for a password over it — `sudo` is one line away in the command
        // line under the panels, where the user can see what it is for.
        //
        // On Windows the row stays a line to read. Ownership there is an entry in a security
        // descriptor, not a pair of numbers, and the shell's own property sheet is the place
        // that asks for the privilege properly.
        if let Some(owner) = owner {
            if cfg!(unix) {
                fields.push(Field::text(
                    "attr.owner",
                    t("attr-owner"),
                    owner.to_string(),
                ));
            } else {
                fields.push(Field::Note(
                    i18n.t_args("attr-owner-is", &[("who", owner.to_string().into())]),
                ));
            }
        }
        if let Some(mode) = mode {
            fields.push(Field::Note(i18n.t_args(
                "attr-now",
                &[
                    ("text", fcmd_jobs::Mode::of(mode).text().into()),
                    ("octal", format!("{:04o}", mode & 0o7777).into()),
                ],
            )));
        }
        fields.push(Field::Separator);

        // Unix's twelve boxes. On Windows there is no mode to set, so they are not offered:
        // a dialog that showed them would be asking about something nothing would read.
        // Inside an archive they are offered everywhere, because that is what the formats
        // hold: a zip, a tar and a 7z all record a Unix mode and nothing of Windows'.
        if cfg!(unix) || in_archive {
            // A bit the selection does not agree about is a three-state box: `[?]`, and
            // pressing `OK` without touching it leaves that bit as each file has it.
            let box_for = |key, label: String, on, bit| {
                if facts.mixed_mode & bit != 0 {
                    Field::tri(key, label, None)
                } else {
                    Field::toggle(key, label, on)
                }
            };
            for (key, label, on, bit) in [
                ("attr.ur", "attr-owner-read", bits.owner_read, 0o400),
                ("attr.uw", "attr-owner-write", bits.owner_write, 0o200),
                ("attr.ux", "attr-owner-exec", bits.owner_exec, 0o100),
                ("attr.gr", "attr-group-read", bits.group_read, 0o040),
                ("attr.gw", "attr-group-write", bits.group_write, 0o020),
                ("attr.gx", "attr-group-exec", bits.group_exec, 0o010),
                ("attr.or", "attr-other-read", bits.other_read, 0o004),
                ("attr.ow", "attr-other-write", bits.other_write, 0o002),
                ("attr.ox", "attr-other-exec", bits.other_exec, 0o001),
            ] {
                fields.push(box_for(key, t(label), on, bit));
            }
            fields.push(Field::Separator);
            for (key, label, on, bit) in [
                ("attr.setuid", "attr-setuid", bits.setuid, 0o4000),
                ("attr.setgid", "attr-setgid", bits.setgid, 0o2000),
                ("attr.sticky", "attr-sticky", bits.sticky, 0o1000),
            ] {
                fields.push(box_for(key, t(label), on, bit));
            }
            fields.push(Field::Separator);
        }

        // Read-only is the one row both platforms have, and the only one a server has beyond
        // the mode. An archive entry has no such bit of its own — its mode is the whole of
        // what it carries — so inside one the row is not there to be written by mistake.
        if !in_archive {
            let on = flags.contains(fcmd_core::EntryFlags::READONLY);
            fields.push(if facts.mixed_readonly {
                Field::tri("attr.readonly", t("attr-readonly"), None)
            } else {
                Field::toggle("attr.readonly", t("attr-readonly"), on)
            });
        }
        if cfg!(windows) && !in_archive {
            // Seeded from what the file carries, not from `false`. A box that opened empty on
            // a hidden file would not merely look wrong: `OK` writes every box, so it would
            // take the bit away from a file nobody meant to change.
            const HIDDEN: u32 = 0x2;
            const SYSTEM: u32 = 0x4;
            const ARCHIVE: u32 = 0x20;
            for (key, label, on, bit) in [
                (
                    "attr.hidden",
                    "attr-hidden",
                    flags.contains(fcmd_core::EntryFlags::HIDDEN),
                    HIDDEN,
                ),
                (
                    "attr.system",
                    "attr-system",
                    flags.contains(fcmd_core::EntryFlags::SYSTEM),
                    SYSTEM,
                ),
                (
                    "attr.archive",
                    "attr-archive",
                    flags.contains(fcmd_core::EntryFlags::ARCHIVE),
                    ARCHIVE,
                ),
            ] {
                fields.push(if facts.mixed_attributes & bit != 0 {
                    Field::tri(key, t(label), None)
                } else {
                    Field::toggle(key, t(label), on)
                });
            }
            // The three more that can be written. They are not in the listing's own flags —
            // no column shows them — so they come off the attribute word read beside the
            // times, and a box starts where the file is rather than at `false`.
            const TEMPORARY: u32 = 0x100;
            const OFFLINE: u32 = 0x1000;
            const NOT_INDEXED: u32 = 0x2000;
            for (key, label, on, bit) in [
                (
                    "attr.temporary",
                    "attr-temporary",
                    win_attributes & TEMPORARY != 0,
                    TEMPORARY,
                ),
                (
                    "attr.offline",
                    "attr-offline",
                    win_attributes & OFFLINE != 0,
                    OFFLINE,
                ),
                // Asked the way round a reader thinks of it, which is the opposite of the
                // bit — and a selection that disagrees about the bit disagrees about the
                // question either way round.
                (
                    "attr.indexed",
                    "attr-indexed",
                    win_attributes & NOT_INDEXED == 0,
                    NOT_INDEXED,
                ),
            ] {
                fields.push(if facts.mixed_attributes & bit != 0 {
                    Field::tri(key, t(label), None)
                } else {
                    Field::toggle(key, t(label), on)
                });
            }
            // And the ones that are set by doing the thing rather than by writing a bit:
            // shown, because they answer "why is this file green", and never offered.
            const COMPRESSED: u32 = 0x800;
            const ENCRYPTED: u32 = 0x4000;
            const SPARSE: u32 = 0x200;
            const REPARSE: u32 = 0x400;
            let also: Vec<String> = [
                (COMPRESSED, "attr-compressed"),
                (ENCRYPTED, "attr-encrypted"),
                (SPARSE, "attr-sparse"),
                (REPARSE, "attr-reparse"),
            ]
            .iter()
            .filter(|(bit, _)| win_attributes & bit != 0)
            .map(|(_, id)| t(id))
            .collect();
            if !also.is_empty() {
                fields.push(Field::Dim(
                    i18n.t_args("attr-also", &[("what", also.join(", ").into())]),
                ));
            }
        }
        fields.push(Field::Separator);

        // The clock the four rows below are read and written in. The file's times are kept in
        // UTC whatever this says; the box only decides which clock they are shown in, which
        // is the question anybody comparing a file with a build server's copy of it has.
        fields.push(Field::toggle("attr.utc", t("attr-utc"), false));
        // The four times FAR shows. Empty means leave that one alone; each starts at what the
        // file carries, so the format is in front of the reader rather than in the manual.
        // An archive keeps one time per entry, so inside one there is one row.
        let rows: &[(&str, &str, Option<std::time::SystemTime>)] = if in_archive {
            &[("attr.mtime", "attr-mtime", times.mtime)]
        } else {
            &[
                ("attr.mtime", "attr-mtime", times.mtime),
                ("attr.atime", "attr-atime", times.atime),
                ("attr.btime", "attr-btime", times.btime),
            ]
        };
        for (key, label, when) in rows.iter().copied() {
            fields.push(Field::text(
                key,
                t(label),
                when.map(fcmd_ui::format_stamp).unwrap_or_default(),
            ));
        }
        // The fourth is read-only everywhere: no system has a call that sets the moment a
        // file's own record last changed — it is set *by* changing it.
        if let Some(ctime) = times.ctime {
            fields.push(Field::Dim(format!(
                "{}  {}",
                t("attr-ctime"),
                fcmd_ui::format_stamp(ctime)
            )));
        }
        // And on a platform that cannot set the creation time, the row says so rather than
        // taking a time and dropping it.
        if !cfg!(windows) && !in_archive {
            fields.push(Field::Dim(t("attr-btime-readonly")));
        }
        // What `OK` costs in there, said before it is pressed.
        if in_archive {
            fields.push(Field::Dim(t("attr-in-archive")));
        }
        if directories && !in_archive {
            fields.push(Field::Separator);
            fields.push(Field::toggle("attr.recursive", t("attr-recursive"), false));
        }

        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Attributes,
            title: t("attr-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            // Three buttons that do not answer the dialog: they fill the time rows in, the
            // way FAR's own do, and the dialog stays on screen for the next one. They come
            // first so that `OK` and `Cancel` keep their places at the end.
            buttons: vec![
                i18n.t("btn-attr-original"),
                i18n.t("btn-attr-current"),
                i18n.t("btn-attr-blank"),
                i18n.t("btn-ok"),
                i18n.t("btn-cancel"),
            ],
        }
    }

    /// Fill the three time rows from one of the buttons: what the file carries, now, or
    /// nothing at all. `utc` is the clock the rows are written in.
    pub fn fill_times(&mut self, which: TimeFill, times: &Times, utc: bool) {
        let now = std::time::SystemTime::now();
        for (key, when) in [
            ("attr.mtime", times.mtime),
            ("attr.atime", times.atime),
            ("attr.btime", times.btime),
        ] {
            let text = match which {
                TimeFill::Original => when
                    .map(|t| fcmd_ui::format_stamp_in(t, utc))
                    .unwrap_or_default(),
                TimeFill::Current => fcmd_ui::format_stamp_in(now, utc),
                TimeFill::Blank => String::new(),
            };
            self.set_text(key, text);
        }
    }

    /// `F7`: what to look for, and how. FAR asks all of it in one dialog rather than
    /// hiding the how behind keys you have to know, and it offers both directions as
    /// buttons, because *next* and *previous* are the same question asked twice.
    pub fn search(
        what: &str,
        mode: &str,
        case_sensitive: bool,
        whole_words: bool,
        list: bool,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        let modes = [
            ("text", t("search-mode-text")),
            ("hex", t("search-mode-hex")),
            ("regex", t("search-mode-regex")),
        ];
        // The editor has every line in memory, so it can also answer with all of them at
        // once; the viewer reads a file a window at a time and has no such list to give.
        let mut buttons = vec![t("btn-find-next"), t("btn-find-prev")];
        if list {
            buttons.push(t("btn-find-all"));
        }
        buttons.push(t("btn-cancel"));
        let fields = vec![
            Field::text("search.what", t("search-for"), what.to_string()),
            choice("search.mode", t("search-mode"), &modes, mode),
            Field::toggle("search.case", t("search-case"), case_sensitive),
            Field::toggle("search.words", t("search-words"), whole_words),
        ];
        let mut form = Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Search,
            title: t("search-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons,
        };
        // The last search is there selected, as in FAR: `Enter` runs it again, and the first
        // key typed replaces it rather than being added to its end.
        form.select_all();
        form
    }

    /// `Ctrl+F7` in the editor: what to replace, with what, and how. One dialog rather than
    /// two prompts in a row, because the *how* — a pattern, whole words, the capitals — is
    /// what decides whether a replacement across a whole file is safe to run.
    pub fn editor_replace(
        what: &str,
        with: &str,
        regex: bool,
        case_sensitive: bool,
        whole_words: bool,
        preserve_style: bool,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        let modes = [
            ("text", t("search-mode-text")),
            ("regex", t("search-mode-regex")),
        ];
        let fields = vec![
            Field::text("ereplace.what", t("search-for"), what.to_string()),
            Field::text("ereplace.with", t("replace-with"), with.to_string()),
            choice(
                "ereplace.mode",
                t("search-mode"),
                &modes,
                if regex { "regex" } else { "text" },
            ),
            Field::toggle("ereplace.case", t("search-case"), case_sensitive),
            Field::toggle("ereplace.words", t("search-words"), whole_words),
            Field::toggle("ereplace.style", t("editor-replace-style"), preserve_style),
            Field::Separator,
            Field::Dim(t("editor-replace-groups")),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::EditorReplace,
            title: t("editor-replace-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![t("btn-replace-all"), t("btn-replace-one"), t("btn-cancel")],
        }
    }

    /// A text row exactly as it was typed. `text_value` trims, which is right for a name or
    /// a mask and wrong for a replacement: a space is something one replaces with.
    pub fn text_raw(&self, want: &str) -> String {
        for field in &self.fields {
            if let Field::Text { key, value, .. } = field {
                if *key == want {
                    return value.clone();
                }
            }
        }
        String::new()
    }

    /// `Ctrl+F7` in the hex editor: what to look for, what to put there, and how both are
    /// written. One dialog rather than the text editor's two prompts, because here the
    /// *how* — text or hex — changes what the two lines mean.
    pub fn hex_replace(
        what: &str,
        with: &str,
        mode: &str,
        case_sensitive: bool,
        whole_words: bool,
        i18n: &I18n,
    ) -> Form {
        let t = |id: &str| i18n.t(id);
        let modes = [
            ("text", t("search-mode-text")),
            ("hex", t("search-mode-hex")),
            ("regex", t("search-mode-regex")),
        ];
        let fields = vec![
            Field::text("search.what", t("search-for"), what.to_string()),
            Field::text("hexreplace.with", t("hex-replace-with"), with.to_string()),
            choice("search.mode", t("search-mode"), &modes, mode),
            Field::toggle("search.case", t("search-case"), case_sensitive),
            Field::toggle("search.words", t("search-words"), whole_words),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::HexReplace,
            title: t("hex-replace-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![t("btn-replace"), t("btn-overwrite-all"), t("btn-cancel")],
        }
    }

    /// One match of a replacement done one at a time: this one, all the rest, not this one,
    /// or enough. It opens on the first button, because there is no row to type in.
    pub fn hex_replace_ask(question: String, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::HexReplaceAsk,
            title: t("hex-replace-title"),
            fields: vec![Field::Dim(question)],
            cursor: 0,
            site: None,
            button: Some(0),
            buttons: vec![
                t("btn-replace"),
                t("btn-overwrite-all"),
                t("btn-skip"),
                t("btn-cancel"),
            ],
        }
    }

    /// `Shift+F2`: where to put what is inside an archive.
    pub fn unpack(to: String, archive: String, i18n: &I18n) -> Form {
        let t = |id: &str| i18n.t(id);
        let fields = vec![
            Field::text("unpack.to", t("unpack-to"), to),
            Field::Separator,
            Field::Dim(i18n.t_args("unpack-scope", &[("name", archive.into())])),
        ];
        Form {
            pages: Vec::new(),
            page: 0,
            kind: FormKind::Unpack,
            title: t("unpack-title"),
            fields,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec![i18n.t("btn-ok"), i18n.t("btn-cancel")],
        }
    }

    /// What a text row holds now, by key.
    /// Write a text row's value, leaving the caret at the end of it.
    pub fn set_text(&mut self, want: &str, text: String) {
        for field in &mut self.fields {
            if let Field::Text {
                key, value, caret, ..
            } = field
            {
                if *key == want {
                    *caret = text.chars().count();
                    *value = text;
                    return;
                }
            }
        }
    }

    /// Put a row of choices on the one with this value. Nothing happens where there is no
    /// such row or no such value, which is what a dialog built from a configuration that has
    /// moved on should do.
    pub fn set_choice(&mut self, want: &str, value: &str) {
        for field in &mut self.fields {
            if let Field::Choice {
                key,
                options,
                chosen,
                ..
            } = field
            {
                if *key == want {
                    if let Some(at) = options.iter().position(|(v, _)| v == value) {
                        *chosen = at;
                    }
                    break;
                }
            }
        }
        self.after_choice(want);
    }

    /// What a dialog does when one of its choices changes: the AI service's address follows
    /// its protocol, so the row below it never shows an address for the protocol before.
    fn after_choice(&mut self, key: &str) {
        if self.kind == FormKind::AiService && key == "ai.api" {
            let api = self.text_value("ai.api");
            let url = self.text_value("ai.url");
            self.set_text("ai.url", ai_url_for(&api, &url));
        }
    }

    pub fn text_value(&self, want: &str) -> String {
        for field in &self.fields {
            match field {
                Field::Text { key, value, .. } if *key == want => return value.trim().to_string(),
                Field::Choice {
                    key,
                    options,
                    chosen,
                    ..
                } if *key == want => {
                    return options
                        .get(*chosen)
                        .map(|(v, _)| v.clone())
                        .unwrap_or_default();
                }
                Field::Toggle { key, on, .. } if *key == want => return on.to_string(),
                Field::Radio { key, value, on, .. } if *key == want && *on => return value.clone(),
                _ => {}
            }
        }
        String::new()
    }

    /// Typing into the row under the cursor. Returns false if the row takes no text.
    pub fn type_char(&mut self, c: char) -> bool {
        let Some(Field::Text {
            value, caret, all, ..
        }) = self.fields.get_mut(self.cursor)
        else {
            return false;
        };
        if std::mem::take(all) {
            value.clear();
            *caret = 0;
        }
        let at = value
            .char_indices()
            .nth(*caret)
            .map(|(i, _)| i)
            .unwrap_or(value.len());
        value.insert(at, c);
        *caret += 1;
        true
    }

    /// Pasted text into the row under the cursor. A dialog row is one line, so only the first
    /// line of the paste goes in — a path copied from somewhere with its newline still on it
    /// is the common case, and it should land as the path, not refuse to.
    ///
    /// Returns what was dropped, so the caller can say that there was more.
    pub fn insert_str(&mut self, text: &str) -> usize {
        let Some(Field::Text {
            value, caret, all, ..
        }) = self.fields.get_mut(self.cursor)
        else {
            return 0;
        };
        if std::mem::take(all) {
            value.clear();
            *caret = 0;
        }
        let first = text.lines().next().unwrap_or_default();
        let dropped = text
            .lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .count();
        if !first.is_empty() {
            let at = value
                .char_indices()
                .nth(*caret)
                .map(|(i, _)| i)
                .unwrap_or(value.len());
            value.insert_str(at, first);
            *caret += first.chars().count();
        }
        dropped
    }

    /// `Backspace`, `Del`, `←`, `→`, `Home`, `End` inside a text row.
    pub fn edit_text(&mut self, what: TextEdit) -> bool {
        let Some(Field::Text {
            value, caret, all, ..
        }) = self.fields.get_mut(self.cursor)
        else {
            return false;
        };
        // A selected line goes as a whole under `Backspace` or `Del`; any move just drops
        // the selection.
        if std::mem::take(all) && matches!(what, TextEdit::Backspace | TextEdit::Delete) {
            value.clear();
            *caret = 0;
            return true;
        }
        let len = value.chars().count();
        match what {
            TextEdit::Backspace if *caret > 0 => {
                let at = value
                    .char_indices()
                    .nth(*caret - 1)
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                value.remove(at);
                *caret -= 1;
            }
            TextEdit::Delete if *caret < len => {
                let at = value
                    .char_indices()
                    .nth(*caret)
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                value.remove(at);
            }
            TextEdit::Left => *caret = caret.saturating_sub(1),
            TextEdit::Right => *caret = (*caret + 1).min(len),
            TextEdit::Home => *caret = 0,
            TextEdit::End => *caret = len,
            _ => {}
        }
        true
    }

    /// `Ctrl+A` on a text row: select the whole value, the caret at its end. Returns false
    /// if the row takes no text.
    pub fn select_all(&mut self) -> bool {
        let Some(Field::Text {
            value, caret, all, ..
        }) = self.fields.get_mut(self.cursor)
        else {
            return false;
        };
        *all = !value.is_empty();
        *caret = value.chars().count();
        // One row selected at a time: the others let go.
        let at = self.cursor;
        for (i, f) in self.fields.iter_mut().enumerate() {
            if let Field::Text { all, .. } = f {
                if i != at {
                    *all = false;
                }
            }
        }
        true
    }

    /// The selected value of the row under the cursor, if `Ctrl+A` selected one.
    pub fn selected_text(&self) -> Option<&str> {
        match self.fields.get(self.cursor) {
            Some(Field::Text {
                value, all: true, ..
            }) => Some(value),
            _ => None,
        }
    }

    /// Where the caret sits in the dialog: the row, and the column inside the row's text.
    /// `None` when the cursor is not in a text row, so the terminal cursor stays hidden.
    pub fn caret(&self) -> Option<(usize, usize)> {
        if self.button.is_some() {
            return None;
        }
        match self.fields.get(self.cursor) {
            Some(Field::Text {
                label,
                value,
                caret,
                ..
            }) => {
                let before: String = value.chars().take(*caret).collect();
                Some((
                    // Among the rows drawn, which on a dialog with pages is not where the
                    // field sits in the list of all of them.
                    self.cursor_row(),
                    UnicodeWidthStr::width(label.as_str())
                        + 2
                        + UnicodeWidthStr::width(before.as_str()),
                ))
            }
            _ => None,
        }
    }

    /// Is the cursor on a row that takes typing?
    pub fn on_text(&self) -> bool {
        matches!(self.fields.get(self.cursor), Some(Field::Text { .. }))
    }

    /// The row of choices the cursor is on: its key, its label, its values with their labels
    /// and which is chosen — what `Alt+↓` lists.
    #[allow(clippy::type_complexity)]
    pub fn choice_at_cursor(&self) -> Option<(&'static str, String, Vec<(String, String)>, usize)> {
        match self.fields.get(self.cursor) {
            Some(Field::Choice {
                key,
                label,
                options,
                chosen,
            }) => Some((key, label.clone(), options.clone(), *chosen)),
            _ => None,
        }
    }

    /// The key and the label of the text row the cursor is on, for the field's own history.
    pub fn text_at_cursor(&self) -> Option<(&'static str, String)> {
        match self.fields.get(self.cursor) {
            Some(Field::Text { key, label, .. }) => Some((key, label.clone())),
            _ => None,
        }
    }

    /// What is in the text row the cursor is on, and where its caret is: what a completion
    /// needs to know, and what it writes back through [`Form::put_text_at_cursor`].
    pub fn text_under_cursor(&self) -> Option<(&'static str, String, usize)> {
        match self.fields.get(self.cursor) {
            Some(Field::Text {
                key, value, caret, ..
            }) => Some((key, value.clone(), *caret)),
            _ => None,
        }
    }

    /// Put a completed value into the row the cursor is on, with the caret where the
    /// completion left it.
    pub fn put_text_at_cursor(&mut self, text: String, caret: usize) {
        if let Some(Field::Text {
            value, caret: at, ..
        }) = self.fields.get_mut(self.cursor)
        {
            *at = caret.min(text.chars().count());
            *value = text;
        }
    }

    /// Every text row that has something in it, for the histories to be fed on `OK`.
    pub fn typed_fields(&self) -> Vec<(&'static str, String)> {
        self.fields
            .iter()
            .filter_map(|field| match field {
                Field::Text { key, value, .. } if !value.trim().is_empty() => {
                    Some((*key, value.trim().to_string()))
                }
                _ => None,
            })
            .collect()
    }

    /// The rows as the renderer wants them.
    /// The pages along the top, for the renderer. Empty for a dialog that is one page.
    pub fn tabs(&self) -> Vec<fcmd_ui::widgets::FormTab> {
        self.pages
            .iter()
            .map(|p| fcmd_ui::widgets::FormTab {
                label: p.label.clone(),
                enabled: p.enabled,
            })
            .collect()
    }

    /// Which fields are on screen: the page's, or all of them for a one-page dialog.
    pub fn visible(&self) -> std::ops::Range<usize> {
        match self.pages.get(self.page) {
            Some(page) => page.from..page.to.min(self.fields.len()),
            None => 0..self.fields.len(),
        }
    }

    /// Where the cursor is among the rows that are drawn, which is not where it is among the
    /// fields once a dialog has pages.
    pub fn cursor_row(&self) -> usize {
        // A note that went on over several lines pushes the rows under it down.
        let width = self.note_width();
        let start = self.visible().start;
        self.fields[start..self.cursor.max(start)]
            .iter()
            .map(|f| self.field_rows(f, width).len())
            .sum()
    }

    /// Turn to the next page that has anything on it, or the one before. The cursor goes to
    /// the first field of the page it lands on, because a cursor left behind on another page
    /// is a cursor nobody can see.
    pub fn turn_page(&mut self, forward: bool) {
        if self.pages.len() < 2 {
            return;
        }
        let n = self.pages.len();
        let mut at = self.page;
        for _ in 0..n {
            at = if forward {
                (at + 1) % n
            } else {
                (at + n - 1) % n
            };
            if self.pages[at].enabled {
                self.page = at;
                self.button = None;
                let range = self.visible();
                self.cursor = range.start;
                if !self.fields[self.cursor].selectable() {
                    self.move_cursor(true);
                }
                return;
            }
        }
    }

    pub fn rows(&self) -> Vec<FormRow> {
        let width = self.note_width();
        self.fields[self.visible()]
            .iter()
            .flat_map(|f| self.field_rows(f, width))
            .collect()
    }

    /// How wide a note may be before it goes on to the next line: as wide as the widest of
    /// the other rows, on any page — so a long explanation makes the dialog taller, not as
    /// wide as the screen — and never narrower than a readable line.
    fn note_width(&self) -> usize {
        let widest = self
            .fields
            .iter()
            .filter(|f| !matches!(f, Field::Note(_)))
            .flat_map(|f| self.field_rows(f, usize::MAX))
            .map(|r| UnicodeWidthStr::width(r.text.as_str()))
            .chain(std::iter::once(
                UnicodeWidthStr::width(self.title.as_str()) + 4,
            ))
            .max()
            .unwrap_or(0);
        widest.clamp(48, 76)
    }

    /// The size every page of the dialog is drawn at: the widest row and the most rows of
    /// any page, so turning a page does not make the dialog jump.
    pub fn page_box(&self) -> (u16, u16) {
        let width = self.note_width();
        let ranges: Vec<std::ops::Range<usize>> = if self.pages.is_empty() {
            std::iter::once(0..self.fields.len()).collect()
        } else {
            self.pages
                .iter()
                .map(|p| p.from..p.to.min(self.fields.len()))
                .collect()
        };
        let mut w = 0usize;
        let mut h = 0usize;
        for range in ranges {
            let rows: Vec<FormRow> = self.fields[range]
                .iter()
                .flat_map(|f| self.field_rows(f, width))
                .collect();
            h = h.max(rows.len());
            for r in &rows {
                w = w.max(UnicodeWidthStr::width(r.text.as_str()));
            }
        }
        (w as u16, h as u16)
    }

    /// The rows one field is drawn as: one, except a note longer than `width`, which goes
    /// on over as many as it needs, broken between words.
    fn field_rows(&self, f: &Field, width: usize) -> Vec<FormRow> {
        if let Field::Note(text) = f {
            return wrap_words(text, width)
                .into_iter()
                .map(|line| FormRow {
                    text: line,
                    dim: true,
                    ..FormRow::default()
                })
                .collect();
        }
        vec![self.field_row(f)]
    }

    fn field_row(&self, f: &Field) -> FormRow {
        match f {
            Field::Separator => FormRow::separator(),
            Field::Dim(label) => FormRow {
                text: format!("[ ] {label}"),
                dim: true,
                ..FormRow::default()
            },
            Field::Note(text) => FormRow {
                text: text.clone(),
                dim: true,
                ..FormRow::default()
            },
            Field::Toggle { label, on, .. } => {
                FormRow::new(format!("[{}] {label}", if *on { 'x' } else { ' ' }))
            }
            // FAR's own spelling of a box with no one answer: `[?]`.
            Field::Tri { label, state, .. } => FormRow::new(format!(
                "[{}] {label}",
                match state {
                    Some(true) => 'x',
                    Some(false) => ' ',
                    None => '?',
                }
            )),
            Field::Text {
                label,
                value,
                secret,
                all,
                ..
            } => FormRow {
                marked: all.then(|| label.chars().count() + 2),
                ..FormRow::new(format!(
                    "{label}: {}",
                    if *secret {
                        "*".repeat(value.chars().count())
                    } else {
                        value.clone()
                    }
                ))
            },
            Field::Choice {
                label,
                options,
                chosen,
                ..
            } => FormRow::new(format!(
                "{label}: {} ↓",
                options.get(*chosen).map(|(_, l)| l.as_str()).unwrap_or("")
            )),
            // Round boxes for a group where one answer excludes the others, square ones
            // for a box that stands on its own: the shape says which it is before the
            // label is read, as it does in every dialog since the first one.
            Field::Radio { label, on, .. } => {
                FormRow::new(format!("({}) {label}", if *on { '•' } else { ' ' }))
            }
        }
    }

    /// The cursor walks the page it is on and wraps inside it: a dialog with pages is read
    /// one page at a time, and an arrow that slid onto the next page would move the cursor
    /// somewhere nobody can see.
    pub fn move_cursor(&mut self, down: bool) {
        let range = self.visible();
        let len = range.len();
        if len == 0 {
            return;
        }
        let mut i = self.cursor.max(range.start) - range.start;
        for _ in 0..len {
            i = if down {
                (i + 1) % len
            } else {
                (i + len - 1) % len
            };
            if self.fields[range.start + i].selectable() {
                self.cursor = range.start + i;
                return;
            }
        }
    }

    /// `Tab` and `Shift+Tab` walk the whole dialog (SPEC 10 §3): the rows of the page that
    /// is open, in the order they are drawn, then the buttons, then round to the first row.
    ///
    /// Before this `Tab` went to the buttons and stayed among them, and the rows could only
    /// be reached again with the arrows — which is not what `Tab` means in any dialog
    /// anywhere, and left somebody who had tabbed to `Cancel` with no way back to the field
    /// they wanted to correct except a key they had no reason to try.
    pub fn tab(&mut self, forward: bool) {
        let range = self.visible();
        let rows: Vec<usize> = range.filter(|i| self.fields[*i].selectable()).collect();
        let total = rows.len() + self.buttons.len();
        if total == 0 {
            return;
        }
        // One list of controls, the rows and then the buttons, and where in it we are now.
        let at = match self.button {
            Some(button) => rows.len() + button.min(self.buttons.len().saturating_sub(1)),
            None => rows.iter().position(|i| *i == self.cursor).unwrap_or(0),
        };
        let next = if forward {
            (at + 1) % total
        } else {
            (at + total - 1) % total
        };
        match rows.get(next) {
            Some(field) => {
                self.cursor = *field;
                self.button = None;
            }
            None => self.button = Some(next - rows.len()),
        }
    }

    /// `Space` on a checkbox, or `Space`/`→` on a choice.
    pub fn toggle(&mut self, forward: bool) {
        match self.fields.get_mut(self.cursor) {
            Some(Field::Toggle { on, .. }) => *on = !*on,
            // Three states, in the order a reader expects to find them: from "leave it" to
            // on, to off, and back to "leave it" — so a box pressed by mistake can be put
            // back to changing nothing, which a two-state box could not offer.
            Some(Field::Tri { state, .. }) => {
                *state = match (*state, forward) {
                    (None, true) => Some(true),
                    (Some(true), true) => Some(false),
                    (Some(false), true) => None,
                    (None, false) => Some(false),
                    (Some(false), false) => Some(true),
                    (Some(true), false) => None,
                }
            }
            // One row of a group goes on and the rest of the group goes off. Both keys do
            // the same thing here: there is no "off" for a single round box, and a group
            // with nothing picked is a question with no answer.
            Some(Field::Radio { key, .. }) => {
                let (key, at) = (*key, self.cursor);
                for (i, field) in self.fields.iter_mut().enumerate() {
                    if let Field::Radio { key: k, on, .. } = field {
                        if *k == key {
                            *on = i == at;
                        }
                    }
                }
            }
            Some(Field::Choice {
                key,
                options,
                chosen,
                ..
            }) => {
                if options.is_empty() {
                    return;
                }
                *chosen = if forward {
                    (*chosen + 1) % options.len()
                } else {
                    (*chosen + options.len() - 1) % options.len()
                };
                let key = *key;
                self.after_choice(key);
            }
            _ => {}
        }
    }

    /// The configuration keys this dialog owns, so applying it touches nothing else.
    pub fn keys(&self) -> Vec<&'static str> {
        self.fields
            .iter()
            .filter_map(|f| match f {
                Field::Toggle { key, .. }
                | Field::Choice { key, .. }
                | Field::Text { key, .. }
                | Field::Radio { key, .. } => Some(*key),
                _ => None,
            })
            // A group of round boxes is one key named by every row of it.
            .fold(Vec::new(), |mut keys, key| {
                if !keys.contains(&key) {
                    keys.push(key);
                }
                keys
            })
    }

    /// Write every row into the configuration. Returns what could not be applied.
    pub fn apply(&self, cfg: &mut Config) -> Vec<String> {
        let mut problems = Vec::new();
        for field in &self.fields {
            let result = match field {
                Field::Toggle { key, on, .. } => cfg.set(key, if *on { "true" } else { "false" }),
                Field::Choice {
                    key,
                    options,
                    chosen,
                    ..
                } => match options.get(*chosen) {
                    Some((value, _)) => cfg.set(key, value),
                    None => Ok(()),
                },
                // Only the row that is on writes: a group is one setting, however many rows
                // of it are on the screen.
                Field::Radio {
                    key,
                    value,
                    on: true,
                    ..
                } => cfg.set(key, value),
                _ => Ok(()),
            };
            if let Err(e) = result {
                problems.push(e);
            }
        }
        problems
    }
}

/// A list where one row is chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub kind: PickKind,
    pub title: String,
    pub rows: Vec<PickRow>,
    pub cursor: usize,
    /// Which panel the choice applies to, for the panel-side lists.
    pub side: usize,
    /// Every row there is: `rows` is what the filter leaves of it. Every list is filterable
    /// now — a list of thirty code pages or four hundred commands is one you find a line in
    /// by typing part of it — so this is always the whole list.
    pub all: Vec<PickRow>,
    /// What has been typed into a list that filters. The title shows it, so a reader can see
    /// why a list has three rows in it.
    pub filter: String,
    /// The values of the rows that are pinned, for the histories: a pinned line is marked in
    /// the list, because a pin one cannot see is a pin one does not trust.
    pub locked: Vec<String>,
    /// How many columns the rows are scrolled by, for a list whose lines are wider than the
    /// box — a folder history of deep paths, a list of long commands. `Alt+←/→` moves it,
    /// which is FAR's own key for it; anything that changes the list puts it back to zero.
    pub left: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PickRow {
    /// What the user reads.
    pub label: String,
    /// What the choice means: a language tag, a theme id, a path, a sort key.
    pub value: String,
    /// The row that is in force now.
    pub current: bool,
    /// A key that jumps straight to this row and takes it, shown at the start of the line.
    /// FAR numbers the plugin panels in the drive dialog this way, and the number is how
    /// anyone who uses it twice a day actually picks one.
    pub hotkey: Option<char>,
    /// A rule across the list rather than a row to choose: what FAR draws in the drive
    /// dialog between the drives and the panels that are not drives. The cursor steps over
    /// it and nothing happens if a click lands on it.
    pub separator: bool,
}

impl PickRow {
    /// A row with no key of its own.
    pub fn plain(label: impl Into<String>, value: impl Into<String>, current: bool) -> PickRow {
        PickRow {
            label: label.into(),
            value: value.into(),
            current,
            hotkey: None,
            separator: false,
        }
    }

    /// The rule between two groups of rows.
    pub fn rule() -> PickRow {
        PickRow {
            label: String::new(),
            value: String::new(),
            current: false,
            hotkey: None,
            separator: true,
        }
    }

    pub fn with_key(mut self, key: char) -> PickRow {
        self.hotkey = Some(key);
        self
    }
}

impl Pick {
    pub fn new(kind: PickKind, title: String, rows: Vec<PickRow>, side: usize) -> Pick {
        let cursor = rows
            .iter()
            .position(|r| r.current)
            .or_else(|| rows.iter().position(|r| !r.separator))
            .unwrap_or(0);
        Pick {
            kind,
            title,
            all: rows.clone(),
            rows,
            cursor,
            side,
            filter: String::new(),
            locked: Vec::new(),
            left: 0,
        }
    }

    /// Kept for the callers that said so explicitly: every list is filterable now, so this is
    /// [`Pick::new`] and nothing else.
    pub fn filtered(kind: PickKind, title: String, rows: Vec<PickRow>, side: usize) -> Pick {
        Pick::new(kind, title, rows, side)
    }

    /// Does a plain letter belong to a row rather than to the filter?
    ///
    /// Where the rows have keys of their own — the drive dialog's letters, a user menu's
    /// digits — a typed letter takes its row, as it does in FAR, and the filter is reached
    /// with `Alt` and the letter instead. Everywhere else a letter is the filter, which is
    /// how one finds a line in a list of four hundred.
    pub fn letters_are_hotkeys(&self) -> bool {
        self.all.iter().any(|r| r.hotkey.is_some())
    }

    /// Add to the filter and narrow the list.
    pub fn filter_push(&mut self, ch: char) {
        self.filter.push(ch);
        self.refilter();
    }

    /// Take the last character back out of the filter. `true` when there was one: `Backspace`
    /// in a list with no filter means nothing, and a key that means nothing should not look
    /// as though it did something.
    pub fn filter_pop(&mut self) -> bool {
        let had = self.filter.pop().is_some();
        if had {
            self.refilter();
        }
        had
    }

    /// Throw the filter away and show the whole list again. `true` when there was one to
    /// throw away, which is how `Esc` tells "clear the filter" from "close the list".
    pub fn filter_clear(&mut self) -> bool {
        if self.filter.is_empty() {
            return false;
        }
        self.filter.clear();
        self.refilter();
        true
    }

    /// `Alt+←/→`: the rows slide sideways, for the lines that are wider than the box.
    pub fn scroll_sideways(&mut self, by: isize) {
        self.left = (self.left as isize + by).max(0) as usize;
    }

    /// Keep the rows that hold what has been typed, case-insensitively, and put the cursor on
    /// the first of them. The rows nobody typed about come back the moment the filter does.
    pub fn refilter(&mut self) {
        // A narrower list is a different list: whatever was scrolled off to the left is not
        // what one is looking at now.
        self.left = 0;
        let needle = self.filter.to_lowercase();
        // The frequent folders are found by letters in order rather than by a piece of the
        // path as written: `fcsrc` for `~/work/fcmd/src`. The order stays the list's own,
        // which is the point of it — of the folders that match, the one used most.
        let letters =
            (self.kind == PickKind::Frecent).then(|| fcmd_core::Fuzzy::new(&self.filter, false));
        self.rows = self
            .all
            .iter()
            .filter(|row| match &letters {
                Some(letters) => letters.score(&row.label).is_some(),
                None => needle.is_empty() || row.label.to_lowercase().contains(&needle),
            })
            .cloned()
            .collect();
        self.cursor = self
            .rows
            .iter()
            .position(|r| r.current)
            .or_else(|| self.rows.iter().position(|r| !r.separator))
            .unwrap_or(0);
    }

    /// What the frame says: the list's name, and what has been typed into it.
    pub fn heading(&self) -> String {
        if self.filter.is_empty() {
            self.title.clone()
        } else {
            format!("{}: {}", self.title, self.filter)
        }
    }

    pub fn move_cursor(&mut self, delta: isize) {
        if self.rows.is_empty() {
            return;
        }
        let len = self.rows.len() as isize;
        self.cursor = (self.cursor as isize + delta).rem_euclid(len) as usize;
        // A rule is not a row: the cursor carries on the way it was going. One step is
        // enough — two rules never sit together.
        if self.rows[self.cursor].separator {
            let step = if delta < 0 { -1 } else { 1 };
            self.cursor = (self.cursor as isize + step).rem_euclid(len) as usize;
        }
    }

    pub fn chosen(&self) -> Option<&PickRow> {
        self.rows.get(self.cursor).filter(|r| !r.separator)
    }

    pub fn lines(&self) -> Vec<String> {
        // The hotkey column exists only if some row has one, so every other list looks
        // exactly as it did.
        let keyed = self.rows.iter().any(|r| r.hotkey.is_some());
        let pinned = !self.locked.is_empty();
        self.rows
            .iter()
            .map(|r| {
                if r.separator {
                    // Left blank here and drawn by the renderer, which is the only one that
                    // knows where the frame is: a rule that stops two columns short of it
                    // is a rule that looks like a mistake.
                    return String::new();
                }
                let mark = if r.current { '√' } else { ' ' };
                // A second marker column, and only when something in this list is pinned:
                // every other list looks exactly as it did, and the one that has a pin in it
                // says which row the pin is on.
                let pin = if pinned {
                    if self.locked.contains(&r.value) {
                        "*"
                    } else {
                        " "
                    }
                } else {
                    ""
                };
                match (keyed, r.hotkey) {
                    (true, Some(k)) => format!("{mark}{pin} {k}  {}", r.label),
                    (true, None) => format!("{mark}{pin}    {}", r.label),
                    _ => format!("{mark}{pin} {}", r.label),
                }
            })
            .collect()
    }

    /// The row a typed character goes to, if any.
    pub fn by_hotkey(&self, typed: char) -> Option<usize> {
        let typed = typed.to_ascii_lowercase();
        self.rows
            .iter()
            .position(|r| r.hotkey.map(|k| k.to_ascii_lowercase()) == Some(typed))
    }
}

/// The address an AI service gets for a protocol: the protocol's own path on the host and
/// port the row already names, or the protocol's usual address when the row is empty or
/// still names another protocol's usual host. A host typed without a scheme gets `http` on
/// this machine and `https` anywhere else.
pub fn ai_url_for(api: &str, url: &str) -> String {
    const USUAL: [(&str, &str, &str); 3] = [
        ("openai", "https://api.openai.com", "/v1/chat/completions"),
        ("anthropic", "https://api.anthropic.com", "/v1/messages"),
        ("ollama", "http://localhost:11434", "/api/chat"),
    ];
    let (_, host, path) = USUAL
        .iter()
        .find(|(a, _, _)| *a == api)
        .copied()
        .unwrap_or(USUAL[0]);
    match ai_origin(url) {
        Some(origin) if !USUAL.iter().any(|(_, h, _)| *h == origin) => format!("{origin}{path}"),
        _ => format!("{host}{path}"),
    }
}

/// `scheme://host[:port]` of an address, the scheme added when it is missing.
fn ai_origin(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty() {
        return None;
    }
    let (scheme, rest) = match url.split_once("://") {
        Some((s, r)) => (Some(s.to_string()), r),
        None => (None, url),
    };
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    let scheme = scheme.unwrap_or_else(|| ai_scheme_for(host).to_string());
    Some(format!("{scheme}://{host}"))
}

/// `http` for this machine, `https` for anywhere else.
pub fn ai_scheme_for(host: &str) -> &'static str {
    let name = host
        .rsplit_once(':')
        .filter(|(h, port)| !h.is_empty() && port.chars().all(|c| c.is_ascii_digit()))
        .map_or(host, |(h, _)| h)
        .trim_matches(['[', ']']);
    if matches!(name, "localhost" | "127.0.0.1" | "::1" | "0.0.0.0") {
        "http"
    } else {
        "https"
    }
}

/// An address as typed, with the scheme added when it has none.
pub fn ai_with_scheme(url: &str) -> String {
    let url = url.trim();
    if url.is_empty() || url.contains("://") {
        return url.to_string();
    }
    let host = url.split('/').next().unwrap_or(url);
    format!("{}://{url}", ai_scheme_for(host))
}

/// `text` broken between words into lines of at most `width` columns (a word longer than
/// that has a line to itself).
fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let wide = UnicodeWidthStr::width(line.as_str());
        if !line.is_empty() && wide + 1 + UnicodeWidthStr::width(word) > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod ai_url_tests {
    use super::*;

    #[test]
    fn the_address_follows_the_protocol_and_keeps_its_host() {
        assert_eq!(ai_url_for("ollama", ""), "http://localhost:11434/api/chat");
        assert_eq!(
            ai_url_for("anthropic", "https://api.openai.com/v1/chat/completions"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            ai_url_for("ollama", "http://localhost:8080/v1/chat/completions"),
            "http://localhost:8080/api/chat"
        );
        assert_eq!(
            ai_url_for("openai", "localhost:8080"),
            "http://localhost:8080/v1/chat/completions"
        );
        assert_eq!(
            ai_url_for("openai", "gpu.example.com"),
            "https://gpu.example.com/v1/chat/completions"
        );
        assert_eq!(
            ai_with_scheme("127.0.0.1:11434/api/chat"),
            "http://127.0.0.1:11434/api/chat"
        );
        assert_eq!(
            ai_with_scheme("llm.example.com/v1"),
            "https://llm.example.com/v1"
        );
    }
}

#[cfg(test)]
mod tests {

    /// Three states, and the order they come in: from "leave it alone" to on, to off, and
    /// back — so a box pressed by mistake can be put back to changing nothing, which is the
    /// one thing a two-state box cannot offer.
    #[test]
    fn a_three_state_box_walks_through_leaving_it_alone() {
        let mut form = Form {
            kind: FormKind::Attributes,
            title: "attributes".into(),
            fields: vec![Field::tri("attr.gr", "group may read", None)],
            pages: Vec::new(),
            page: 0,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec!["OK".into(), "Cancel".into()],
        };
        assert_eq!(form.tri_value("attr.gr"), None);
        assert!(form.rows()[0].text.starts_with("[?]"), "{:?}", form.rows());
        form.toggle(true);
        assert_eq!(form.tri_value("attr.gr"), Some(true));
        assert!(form.rows()[0].text.starts_with("[x]"));
        form.toggle(true);
        assert_eq!(form.tri_value("attr.gr"), Some(false));
        assert!(form.rows()[0].text.starts_with("[ ]"));
        form.toggle(true);
        assert_eq!(form.tri_value("attr.gr"), None, "and back to leaving it");
        // Backwards for somebody who went one too far.
        form.toggle(false);
        assert_eq!(form.tri_value("attr.gr"), Some(false));
        // An ordinary box answers the same question with `Some` either way, so whoever
        // applies a dialog does not have to know which kind of box it was.
        let plain = Form {
            kind: FormKind::Attributes,
            title: "attributes".into(),
            fields: vec![Field::toggle("attr.uw", "owner may write", true)],
            pages: Vec::new(),
            page: 0,
            cursor: 0,
            site: None,
            button: None,
            buttons: vec!["OK".into(), "Cancel".into()],
        };
        assert_eq!(plain.tri_value("attr.uw"), Some(true));
        assert_eq!(plain.tri_value("attr.nothing"), None);
    }
    use super::*;
    use crate::menu::FormKind;

    /// Every row of a settings dialog has to name a setting the configuration knows about.
    /// A row that names one it does not looks like it works and then reports "unknown
    /// setting" when the dialog is accepted — which is what `ui.mouse` did until this test
    /// was written. The five dialogs built from the configuration are all of them; the rest
    /// are built by hand from something other than the configuration.
    #[test]
    fn every_settings_row_names_a_setting_the_configuration_knows() {
        let i18n = I18n::new("en");
        let base = Config::default();
        for kind in [
            FormKind::System,
            FormKind::Panel,
            FormKind::Interface,
            FormKind::Confirmations,
            FormKind::EditorSettings,
            FormKind::ViewerSettings,
        ] {
            let form = Form::build(kind, &base, &i18n);
            assert!(!form.fields.is_empty(), "{kind:?} has no rows");
            for field in &form.fields {
                let (key, value) = match field {
                    Field::Toggle { key, on, .. } => (*key, if *on { "true" } else { "false" }),
                    Field::Choice {
                        key,
                        options,
                        chosen,
                        ..
                    } => (
                        *key,
                        options
                            .get(*chosen)
                            .map(|(v, _)| v.as_str())
                            .unwrap_or_default(),
                    ),
                    Field::Text { key, value, .. } => (*key, value.as_str()),
                    _ => continue,
                };
                let mut cfg = base.clone();
                assert_eq!(cfg.set(key, value), Ok(()), "{kind:?} row `{key}`");
            }
        }
    }
}
