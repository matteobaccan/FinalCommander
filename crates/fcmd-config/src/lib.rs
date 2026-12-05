//! Configuration: discovery, TOML parsing, defaults, and a dump of what is in effect.
//!
//! Unknown keys are warnings, never errors: a config written for a later version still loads.
//! See `docs/spec/07-config-theming.md`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod farmenu;
pub mod usermenu;

/// The single configuration file. There is no configuration *directory*: FinalCommander
/// ships as one executable and the only directory it ever looks for is the plugins folder
/// (see `docs/spec/07-config-theming.md` §1).
pub const CONFIG_FILE_NAME: &str = "fcmd.toml";
/// Histories, panel paths and other remembered state: one file, next to the config.
pub const STATE_FILE_NAME: &str = "fcmd-state.toml";
/// Recorded keyboard macros (SPEC 08 §5), beside the configuration.
pub const MACROS_FILE_NAME: &str = "fcmd-macros.toml";
/// The one directory: optional, and the only thing that may live outside the binary.
pub const PLUGINS_DIR_NAME: &str = "plugins";
/// The folder the running copies keep their journals in, beside the configuration.
pub const JOBS_DIR_NAME: &str = "fcmd-jobs";

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("{path}: {source}")]
    Toml {
        path: String,
        #[source]
        source: toml::de::Error,
    },
}

/// The encrypted secrets file's name (the `fcmd` crate's `vault` reads and writes it).
pub const SECRETS_FILE_NAME: &str = "fcmd-secrets.vault";

/// Where this run reads and writes. Three paths, no trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// The directory the executable sits in — where portable mode and plugins are looked for.
    pub exe_dir: PathBuf,
    pub config_file: PathBuf,
    pub state_file: PathBuf,
    /// Recorded macros. Beside the configuration, because they are configuration one made by
    /// pressing keys rather than by typing TOML.
    pub macros_file: PathBuf,
    /// The user menu `F2` opens (SPEC 06 §4). A file of its own, because a directory may
    /// carry one too and a block inside `fcmd.toml` could not travel with a project.
    pub menu_file: PathBuf,
    pub plugins_dir: PathBuf,
    /// True when the configuration sits next to the executable.
    pub portable: bool,
}

impl Paths {
    /// `--config <file>` wins. Otherwise, if `fcmd.toml` sits next to the executable we are
    /// portable (a USB stick, a release zip); failing that, the per-OS config location — as a
    /// single file, `<config>/fcmd.toml`, not a directory of our own.
    ///
    /// The plugins directory is `--plugins <dir>`, then `$FCMD_PLUGINS`, then `plugins/` next to
    /// the executable, then `fcmd-plugins/` beside the config file.
    pub fn discover(config: Option<&Path>, plugins: Option<&Path>) -> Paths {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));

        let portable_config = exe_dir.join(CONFIG_FILE_NAME);
        let (config_file, portable) = match config {
            Some(explicit) => (explicit.to_path_buf(), false),
            None if portable_config.exists() => (portable_config, true),
            None => (
                config_dir(|k| std::env::var_os(k))
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(CONFIG_FILE_NAME),
                false,
            ),
        };

        let config_parent = config_file
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let state_file = config_parent.join(STATE_FILE_NAME);
        let macros_file = config_parent.join(MACROS_FILE_NAME);
        let menu_file = config_parent.join(usermenu::MENU_FILE_NAME);

        let plugins_dir = plugins
            .map(Path::to_path_buf)
            .or_else(|| std::env::var_os("FCMD_PLUGINS").map(PathBuf::from))
            .unwrap_or_else(|| {
                let beside_exe = exe_dir.join(PLUGINS_DIR_NAME);
                if beside_exe.is_dir() {
                    beside_exe
                } else {
                    config_parent.join("fcmd-plugins")
                }
            });

        Paths {
            exe_dir,
            config_file,
            state_file,
            macros_file,
            menu_file,
            plugins_dir,
            portable,
        }
    }

    /// `fcmd-secrets.vault`, beside the settings: the encrypted file of keys and passwords,
    /// which travels with them.
    pub fn secrets_file(&self) -> PathBuf {
        self.config_file.with_file_name(SECRETS_FILE_NAME)
    }

    /// Human-readable summary for `fcmd --paths`: the first question anyone asks.
    /// Where a copy or a move keeps its journal while it runs (SPEC 03 §5a): a folder beside
    /// the configuration, made when the first job needs it and removed when the last one
    /// ends, so that it is there only while there is something in it.
    pub fn jobs_dir(&self) -> PathBuf {
        self.config_file
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
            .join(JOBS_DIR_NAME)
    }

    pub fn describe(&self) -> String {
        format!(
            "config   {}{}\nstate    {}\nmacros   {}{}\nmenu     {}{}\nsecrets  {}{}\nplugins  {}{}\njobs     {}{}\n",
            self.config_file.display(),
            if self.config_file.exists() {
                ""
            } else {
                "   (not present; defaults are compiled in)"
            },
            self.state_file.display(),
            self.macros_file.display(),
            if self.macros_file.exists() {
                ""
            } else {
                "   (not present; nothing recorded yet)"
            },
            self.menu_file.display(),
            if self.menu_file.exists() {
                ""
            } else if self.menu_file.parent().is_some_and(|dir| {
                farmenu::FAR_MENU_FILE_NAMES
                    .iter()
                    .any(|name| dir.join(name).is_file())
            }) {
                "   (not present; FAR's FarMenu.ini beside it is read instead)"
            } else {
                "   (not present; F2 says so and where to put it)"
            },
            self.secrets_file().display(),
            if self.secrets_file().exists() {
                "   (encrypted; opened with its own password)"
            } else {
                "   (not present; made the first time a key is kept)"
            },
            self.plugins_dir.display(),
            if self.plugins_dir.is_dir() {
                ""
            } else {
                "   (not present; no plugins loaded)"
            },
            self.jobs_dir().display(),
            if self.jobs_dir().is_dir() {
                "   (a copy is running, or one was left unfinished)"
            } else {
                "   (not present; no copy is running or was left unfinished)"
            }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub confirm_exit: bool,
    pub confirm_delete: bool,
    pub confirm_overwrite: bool,
    /// With nothing in `[[assoc]]` to say otherwise, `Enter` on a file that is not a program
    /// hands it to whatever the desktop has registered for it — `xdg-open`, `open`, `start`.
    ///
    /// On, because that is what `Enter` means in every file manager, and because the honest
    /// alternative is a key that says "not implemented". Off, `Enter` says there is no
    /// association instead, which is what somebody working over a connection with no desktop
    /// at the other end will want.
    pub desktop_open: bool,
    /// `F8` hands a file to the system's own wastebasket rather than unlinking it. On by
    /// default, as it is in FAR and in Total Commander: a wastebasket is a safety net, and
    /// the one key everybody presses by accident is the one that should land in it.
    /// `Shift+Del` deletes outright whatever this says.
    pub use_trash: bool,
    /// May the kernel copy a file, instead of this program reading it and writing it back?
    ///
    /// `copy_file_range` on Linux, `fcopyfile` on macOS, `CopyFileExW` on Windows (SPEC 03
    /// §7b). On btrfs, XFS and APFS it becomes a reflink — a second name for the same
    /// extents, written in a moment however large the file is — and on a network share the
    /// server copies the file without the bytes crossing the network.
    ///
    /// Off by default, because what it costs is told in the same breath: where the kernel
    /// copies a whole file in one call, which is what macOS and Windows do, `Esc` is answered
    /// when that call returns rather than within the next few kilobytes, and the progress for
    /// that file arrives in one piece. On Linux the copy is still made a chunk at a time, so
    /// neither applies there.
    pub system_copy: bool,
    /// Which jobs wait for which (SPEC 03 §5). `device`, the default, runs one job per target
    /// device and queues the next one for the same device behind it, which is Total
    /// Commander's copy by queue: two copies onto one disk fight over its head and both end
    /// later than one after the other would. `one` runs one job at a time whatever the
    /// devices; `off` starts every job at once.
    pub job_queue: JobQueue,
    /// Ask GitHub, at most once a day and in the background, whether a newer release is out,
    /// and offer its page when one is (SPEC 11 §5).
    ///
    /// Off by default, and that is the point: the program opens no connection the user did
    /// not ask for (SPEC 00, G5), and turning this on is the asking. With it off the same
    /// check is a command one runs — *Check for updates* in the Options menu.
    pub update_check: bool,
}

/// How jobs share the machine: see [`General::job_queue`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobQueue {
    Device,
    One,
    Off,
}
impl Default for General {
    fn default() -> Self {
        General {
            confirm_exit: true,
            confirm_delete: true,
            confirm_overwrite: true,
            desktop_open: true,
            use_trash: true,
            system_copy: false,
            job_queue: JobQueue::Device,
            update_check: false,
        }
    }
}

/// `[operations]`: what a copy and a move do without being asked each time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OperationsCfg {
    /// What a copy keeps of the file it copies, beside its bytes: `mtime` for the time it
    /// was last written, `mode` for its permissions, `xattrs` for its extended attributes —
    /// the tags and labels of a desktop. All three unless the list says otherwise, and each
    /// is a box of the copy dialog that starts as this says, so one copy can still differ.
    ///
    /// A list of what is kept rather than three switches because that is how one says it
    /// (`cp --preserve=mode,timestamps`), and because the day there is a fourth thing to
    /// keep it is one more word here and not one more key.
    pub preserve: Vec<String>,
}

/// Every word `operations.preserve` knows, in the order they are written by default.
pub const PRESERVE_NAMES: [&str; 3] = ["mtime", "mode", "xattrs"];

impl Default for OperationsCfg {
    fn default() -> Self {
        OperationsCfg {
            preserve: PRESERVE_NAMES.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl OperationsCfg {
    /// Is this one of the things a copy keeps? `what` is one of [`PRESERVE_NAMES`].
    pub fn keeps(&self, what: &str) -> bool {
        self.preserve.iter().any(|name| name.trim() == what)
    }
}

/// How typing in a panel behaves: FAR filters with `Alt`+letters, mc with bare letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuickSearch {
    Alt,
    Plain,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelCfg {
    pub view: String,
    pub sort: String,
    /// What breaks the ties the sort key leaves, in order: `["size", "name"]` sorts by size
    /// and settles two files of the same size by name (SPEC 02 §4). At most three; the name
    /// has the last word in any case.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sort_chain: Vec<String>,
    pub reverse: bool,
    pub dirs_first: bool,
    pub selected_first: bool,
    pub natural_sort: bool,
    /// Does the case of a name count when names are sorted: `yes`, `no`, or `auto` for what
    /// the platform's own file manager does — it counts on Linux, where `Makefile` and
    /// `makefile` are two files, and not on Windows and macOS, where they are one.
    ///
    /// A word rather than a switch because the default is neither answer: a configuration
    /// carried from one machine to another keeps following the machine it is on.
    pub sort_case: String,
    /// Do the mask keys touch directories? FAR's *Select folders*, and FAR's default of no.
    ///
    /// `+`, `-`, `Ctrl+Gray+` and `Ctrl+Gray-` are about files nine times in ten: one types
    /// `*.rs` to select the sources, not the directories whose names happen to end that way.
    /// `Ctrl+A`-style *select all* and *invert all* include directories whatever this says,
    /// because those keys name no mask and so cannot be meaning files alone.
    pub select_folders: bool,
    /// Does measuring a folder stop where another file system is mounted, as `du -x` does?
    ///
    /// Off by default, which is the walk as it always was. On, a network share, a backup
    /// disk or `/proc` mounted somewhere under the folder is counted as empty: the figure is
    /// then what the folder takes on the disk it is on. Unix only — on Windows the walk has
    /// no cheap way to ask which volume a folder is on, and the setting does nothing.
    pub size_one_filesystem: bool,
    /// On by default, and deliberately: a file manager that quietly leaves files out is
    /// lying about the directory. `.git` and `.env` are files like any other.
    pub show_hidden: bool,
    pub allow_reverse_sort: bool,
    /// The `Name | Size | Date | Time` row under the panel frame (FAR has it on by default).
    pub column_titles: bool,
    /// The item under the cursor, spelled out in the panel's own bottom row (FAR's
    /// `Show status line`), under a rule that also carries the selected totals.
    pub status_line: bool,
    /// A bar in the right frame showing where the view sits in a long listing.
    pub scrollbar: bool,
    /// Free space on the device, in the bottom frame.
    pub free_space: bool,
    /// Each folder keeps the view and the sort it was last given, and gets them back when the
    /// panel goes there again; a folder never given one shows what the panel had before
    /// (FAR's issue #389). Off by default: one view everywhere is what most people expect.
    pub remember_view: bool,
    /// Re-read a local directory when something in it changes, without `Ctrl+R`. On by
    /// default: a panel that is showing a directory as it was ten minutes ago is lying.
    pub auto_refresh: bool,
    /// A `»` after the name of a file `Enter` goes into — an archive, a mailbox, a database —
    /// as a link has `@`. On by default: in a theme whose archive colour is close to the
    /// plain one, the colour alone does not say it.
    pub mark_openable: bool,
    /// How much of the width the left panel takes, as a percentage. `Ctrl+Left` and
    /// `Ctrl+Right` move it; 50 is the even split FAR starts from.
    pub split: u16,
    /// Rows taken off the bottom of both panels, which the user screen gets instead.
    /// `Ctrl+Up` and `Ctrl+Down` move it, and it is FAR's way of watching a command's output
    /// without leaving the panels.
    pub height_cut: u16,
    /// Below this many columns the screen shows one panel, the active one, and `Tab` brings
    /// the other: on a phone held upright two panels side by side are two halves too narrow
    /// to read a name in. A quick view, an information panel or a tree beside the active
    /// panel goes under it instead, since it is about the file the active panel is on. 0
    /// keeps two panels at any width.
    pub single_below: u16,
    pub quick_search: QuickSearch,
    /// Read the directory's own `descript.ion` and show what it says (SPEC 02 §9). One small
    /// file per directory read, which is what FAR does; off for somebody who keeps no
    /// descriptions and would rather the file were never opened.
    pub descriptions: bool,
    /// The names a directory's descriptions may be under, in the order they are looked for;
    /// the first is what a new file is written under. Empty is the two FAR looks for.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub description_names: Vec<String>,
    /// Write a `descript.ion` in UTF-8. Off, it goes back in the code page it was read in,
    /// for a file shared with the DOS-era tools that cannot read anything else.
    pub description_utf8: bool,
}

impl Default for PanelCfg {
    fn default() -> Self {
        PanelCfg {
            view: "full".into(),
            sort: "name".into(),
            sort_chain: Vec::new(),
            reverse: false,
            dirs_first: true,
            selected_first: false,
            natural_sort: true,
            sort_case: "auto".into(),
            // FAR's default: a mask is about files.
            select_folders: false,
            size_one_filesystem: false,
            show_hidden: true,
            allow_reverse_sort: true,
            column_titles: true,
            status_line: true,
            scrollbar: true,
            free_space: true,
            remember_view: false,
            auto_refresh: true,
            mark_openable: true,
            split: 50,
            height_cut: 0,
            single_below: 60,
            quick_search: QuickSearch::Alt,
            descriptions: true,
            description_names: Vec::new(),
            description_utf8: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiCfg {
    pub theme: String,
    pub keymap: String,
    pub language: String,
    pub key_bar: bool,
    pub status_bar: bool,
    /// Colour what the viewer and the editor recognise as a language or a markup.
    pub syntax: bool,
    /// Open a Markdown file laid out to be read rather than as its source. `Shift+F2` in the
    /// viewer switches either way whatever this says; this is only what the first screen is.
    pub markdown: bool,
    /// The command line under the panels. Without it, typing goes to quick search.
    pub command_line: bool,
    /// Show what a command prints while it runs, full screen, the way the console does in
    /// FAR — and go back to the panels when it ends. `Esc` leaves early and the command keeps
    /// running. Off means the output only goes to the screen `Ctrl+O` opens, which is still
    /// filled line by line rather than all at the end.
    pub command_screen: bool,
    /// Let the mouse move the cursor, press the key bar and open the menus.
    ///
    /// Off by default, and that is a decision rather than an oversight: while a terminal is
    /// reporting the mouse it stops handling it, so selecting text with the mouse and the
    /// middle-click paste — the user's own tools, which this program cannot replace — go
    /// away. Somebody who wants the mouse says so once; everybody else keeps their terminal.
    pub mouse: bool,
    /// How many rows one notch of the wheel moves, per area — the panels and the lists, the
    /// viewer, the editor. FAR keeps the same three numbers separately, and for the same
    /// reason: a notch that is right for a file listing is too much in a text one is reading
    /// and not enough in a log one is skimming. Three is what every other program does.
    ///
    /// The sideways wheel moves the same number of *columns*, where there is anything to
    /// scroll sideways: the viewer's long lines and the editor's. A panel has nothing to
    /// scroll sideways, so there it does nothing.
    pub wheel_lines: usize,
    pub wheel_lines_viewer: usize,
    pub wheel_lines_editor: usize,
    /// How many command lines to keep between sessions.
    pub command_history: usize,
    /// How many read-or-edited files to keep between sessions (`Alt+F11`).
    pub file_history: usize,
    /// How many days a history line nobody has pinned is kept after it was last used.
    ///
    /// FAR's own lifetime, and FAR's own default of ninety days: a history is worth having
    /// because one recognises what is in it, and a command typed once a year ago is noise
    /// between the ones typed this week. `0` keeps them for ever, and a pinned line is never
    /// counted — that is what pinning it says.
    pub history_lifetime: u32,
    /// Open a tabular file (`.csv`, `.tsv`, `.jsonl`, `.dbf`) as a table rather than as its
    /// source.
    /// `Shift+F3` in the viewer switches either way whatever this says; this is only what the
    /// first screen is.
    pub table: bool,
    /// Ask the terminal to put what is copied on the system clipboard (`OSC 52`).
    ///
    /// On by default because it is the one way to reach the clipboard that also works over
    /// `ssh`, and a terminal that does not know the sequence ignores it. It is a setting
    /// because a terminal that does know it is being asked by a program running on another
    /// machine, which somebody may not want.
    pub clipboard: bool,
    /// Keep the menu bar on the top row rather than drawing it only while `F9` has it.
    ///
    /// FAR's *Always show menu bar*, and off by default as it is there: the row costs a line
    /// of files, and somebody who knows the menus are on `F9` would rather have the line.
    pub menu_bar: bool,
    /// The clock in the top right corner, as FAR has it.
    ///
    /// Off by default, and the reason is the terminal rather than the screen: a clock means
    /// the program wakes up when the minute turns to redraw four characters, and over `ssh`
    /// or inside a multiplexer that is traffic somebody is paying for. On, it wakes once a
    /// minute and not once a second — the clock shows hours and minutes, so a second is
    /// fifty-nine redraws nobody can see.
    pub clock: bool,
    /// Say where we are in the terminal's window title: the panel's folder, or the file in
    /// the viewer and the editor.
    ///
    /// On by default — a row of terminal tabs all called `fcmd` tells nobody which is which
    /// — and a setting because the title is the terminal's, and somebody who has given
    /// their tabs names of their own wants them left alone.
    pub window_title: bool,
    /// Write the configuration file on the way out, as *Save setup* writes it.
    ///
    /// FAR's *Auto save setup*. Off by default, because a setting changed to see what it does
    /// should not become permanent by quitting — and because the file is the user's, not
    /// ours to rewrite unasked. On, the two panels' directories go with it, so the next start
    /// is where the last one ended.
    pub save_setup_on_exit: bool,
}

impl PanelCfg {
    /// Whether the sort tells `a` from `A`, with `auto` answered for this platform.
    ///
    /// Anything the setting does not name is `auto`: a file written by hand with `sort_case =
    /// "maybe"` sorts the way it did before the setting existed rather than some third way.
    pub fn sort_case_sensitive(&self) -> bool {
        match self.sort_case.trim() {
            "yes" | "true" | "on" => true,
            "no" | "false" | "off" => false,
            _ => cfg!(not(any(windows, target_os = "macos"))),
        }
    }
}

impl Default for UiCfg {
    fn default() -> Self {
        UiCfg {
            theme: "commander".into(),
            keymap: "far".into(),
            language: "auto".into(),
            key_bar: true,
            status_bar: true,
            syntax: true,
            markdown: true,
            table: true,
            command_line: true,
            command_screen: true,
            mouse: false,
            wheel_lines: 3,
            wheel_lines_viewer: 3,
            wheel_lines_editor: 3,
            command_history: 512,
            file_history: 512,
            history_lifetime: 90,
            clipboard: true,
            menu_bar: false,
            clock: false,
            window_title: true,
            save_setup_on_exit: false,
        }
    }
}

/// `[net]`: the netbox's own settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetCfg {
    /// Where host keys are recorded. Empty means `~/.ssh/known_hosts`.
    pub known_hosts: String,
    /// Keepalive for a connection, in seconds. 0 turns it off.
    pub keepalive_secs: u64,
    /// The largest remote file the viewer and the editor will fetch into a temporary file.
    pub fetch_limit_mb: u64,
}

impl Default for NetCfg {
    fn default() -> Self {
        NetCfg {
            known_hosts: String::new(),
            keepalive_secs: 30,
            fetch_limit_mb: 512,
        }
    }
}

/// `[link]`: this machine on the FinalCommander Link (SPEC 04 §9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LinkCfg {
    /// Accept calls from other FinalCommanders on the local network. Off unless turned on:
    /// a machine nobody set up answers no one.
    pub accept: bool,
    /// The name callers see beside this machine's ID. Empty: the machine's own name.
    pub name: String,
    /// The folder offered to a caller, read only. Empty: nothing is shared, and a call is
    /// refused with that reason.
    pub share: String,
    /// The TCP port calls come in on. 0, the default, lets the system choose one — callers
    /// learn it from the broadcast — and a fixed one is for a firewall to be opened for.
    pub port: u16,
}

/// `[[s3]]` blocks: the object storage services a path may name.
///
/// There is deliberately no place here for an access key. A secret key is a password, and a
/// password in `fcmd.toml` is a password in a backup, in a dotfiles repository and in a screen
/// share. The two places the rest of the world already keeps these are read instead: the
/// `AWS_*` environment variables and `~/.aws/credentials`, which every AWS tool shares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct S3Cfg {
    /// What a path calls this service: `s3://work@bucket/` names `work`. The service with an
    /// empty name is the default, reached by `s3://bucket/`.
    pub name: String,
    /// `https://minio.lan:9000`, `http://127.0.0.1:9000`, or empty for AWS itself.
    pub endpoint: String,
    /// The region the signature is scoped to. Empty means `AWS_REGION`, then `us-east-1`.
    pub region: String,
    /// Put the bucket in the path rather than in front of the host. Unset means the sensible
    /// default for the endpoint: AWS is addressed by host, everything else by path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_style: Option<bool>,
    /// `env`, `aws`, `aws:<profile>`, or `anonymous` for a bucket with a public read policy.
    pub credentials: String,
    /// How many rows a listing with no delimiter — every key under a prefix, however deep —
    /// will gather before it stops and says that it stopped. Zero means no limit, which on a
    /// bucket with millions of objects in it means a listing that takes minutes and a panel
    /// that holds all of them.
    pub listing_cap: usize,
}

impl Default for S3Cfg {
    fn default() -> S3Cfg {
        S3Cfg {
            name: String::new(),
            endpoint: String::new(),
            region: String::new(),
            path_style: None,
            credentials: "env".into(),
            listing_cap: 100_000,
        }
    }
}

/// `[compare]`: what counts as the same file when the two panels are compared (SPEC 03 §11).
///
/// FAR has this as a plugin (`AdvCmpEx`) with a dialog of its own, and the options are the
/// reason: whether the time matters, how close is close enough, whether the bytes are read at
/// all and how many of them. The dialog writes its answers here, so the next comparison is the
/// one that was set up rather than the default again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CompareCfg {
    /// Match the names with their case, rather than `Readme.md` pairing with `README.MD`.
    pub case: bool,
    /// A different size is a difference.
    pub size: bool,
    /// A different time is a difference.
    pub time: bool,
    /// How many seconds apart two times may be and still count as the same moment. Two is
    /// the useful one: a FAT filesystem keeps the time to the nearest two seconds, so a file
    /// copied onto a memory stick comes back one second different and is not changed.
    pub seconds: u64,
    /// Read the bytes, rather than trusting the size and the time.
    pub contents: bool,
    /// Read them only for a pair whose times differ, which is what makes a comparison of a
    /// large tree finish: files of the same size at the same moment are taken as the same.
    pub when_time_differs: bool,
    /// Read only the first so many kibibytes of each file. Zero means the whole of it.
    pub fragment_kb: u64,
    /// Two files that differ only in how they end their lines are the same file — the same
    /// checkout on Windows and on Linux differs in every line and in nothing that matters.
    ///
    /// Off by default, because the comparison counts such a pair separately and *says* so in
    /// its sentence: the reader finds out that the only difference is the line endings
    /// without having had to decide in advance that it would not matter.
    pub ignore_eol: bool,
    /// Compare only what is selected, rather than the whole of both listings.
    pub selected_only: bool,
    /// Stop at the first difference, for the question "are these two trees the same at all".
    pub stop_on_first: bool,
    /// Select only the copy that is newer, rather than every copy that differs: what one
    /// wants before pressing `F5`. Off selects both sides of every difference, which is what
    /// one wants when looking for *what* differs rather than copying.
    pub newer_only: bool,
    /// Compare the whole of both trees rather than the two listings. The answer cannot be
    /// shown as a selection in two single-directory panels, so it comes back as a panel of
    /// what differs (SPEC 03 §11b).
    pub subdirs: bool,
    /// How deep to go when it does: 1 is the two directories themselves, 0 is all the way
    /// down.
    pub depth: u64,
}

impl Default for CompareCfg {
    fn default() -> Self {
        CompareCfg {
            case: false,
            size: true,
            time: true,
            seconds: 0,
            contents: false,
            when_time_differs: false,
            fragment_kb: 0,
            ignore_eol: false,
            selected_only: false,
            stop_on_first: false,
            // On, which is what the comparison has always done and what one wants before
            // pressing `F5`: the copy that is newer is the one to send across.
            newer_only: true,
            subdirs: false,
            depth: 0,
        }
    }
}

/// `[cmdline]`: the command line itself (SPEC 06 §7.0b).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CmdLineCfg {
    /// What is written to the left of what one types.
    ///
    /// The letters are FAR's — `$p` the path, `$w` its last part, `$n` the drive or the
    /// server, `$g` `>`, `$l` `<`, `$a` `&`, `$b` `|`, `$c` `(`, `$f` `)`, `$q` `=`, `$s` a
    /// space, `$_` a new line, `$d` the date, `$t` the time, `$@` a marker for an elevated session, `$h` a
    /// backspace, `$+` one plus per directory `pushd` has put away, `$$` a `$` — with two of
    /// our own for the repository one is in: `$r` is
    /// ` (branch)` inside a repository and nothing outside one, and `%GITBRANCH%` is the
    /// bare branch name, spelled the way the plugin everybody installs spells it. Empty
    /// means the default.
    pub prompt: String,
    /// A line that starts with a space runs and is not kept in the history: bash's
    /// `ignorespace`, for the command with a password on it, or the one nobody wants
    /// offered back for ninety days. On by default — the space has no other meaning in
    /// front of a command, so nobody types one there by accident and loses a line.
    pub history_ignore_space: bool,
    /// What the line completes from while one types (SPEC 06 §7.4).
    pub complete: CompleteCfg,
}

/// Autocomplete on the command line: four sources, each one on, off, or only when asked.
///
/// FAR has the same four and the same three states, and the reason each is separate is that
/// they cost different things: the panel's own names are free, the history is free, the
/// environment is free, and the `PATH` is a directory read per entry in it — which is why
/// that one waits to be asked by default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompleteCfg {
    /// The names in the directory the panel is showing, and under a path one has typed.
    /// `on`, `off`, or `asked` for only when `Ctrl+Space` asks.
    pub files: String,
    /// The command lines that have run: this one completes the **whole line**, as FAR's does.
    pub history: String,
    /// The executables on the `PATH`. `asked` by default: it is gathered once, and gathering
    /// it is a read of every directory on the `PATH`.
    pub path: String,
    /// The environment's variable names, for a word that starts with `$` or `%`.
    pub env: String,
    /// What becomes of the best answer while one types: `hint` draws it after the caret and
    /// leaves the line alone, `line` writes it into the line selected as FAR does, `off`
    /// does neither.
    pub append: String,
    /// Does the list take `Enter` the moment it appears, as FAR's does? Ours waits until
    /// somebody has walked into it, so that typing and pressing `Enter` runs what was typed.
    pub modal: bool,
    /// How many answers the list holds at once.
    pub rows: u16,
    /// How many answers are kept at all, however many there are.
    pub limit: u16,
}

impl Default for CompleteCfg {
    fn default() -> Self {
        CompleteCfg {
            files: "on".into(),
            history: "on".into(),
            path: "asked".into(),
            env: "on".into(),
            append: "hint".into(),
            modal: false,
            rows: 8,
            limit: 200,
        }
    }
}

impl Default for CmdLineCfg {
    fn default() -> Self {
        CmdLineCfg {
            prompt: "$p$r$g ".to_string(),
            history_ignore_space: true,
            complete: CompleteCfg::default(),
        }
    }
}

/// `[drives]`: which columns the change-drive dialog shows, and which drives (SPEC 10 §3.4).
///
/// FAR keeps the same settings in one `DriveMenuMode` word and turns them on and off with
/// `Ctrl` and a digit from inside the dialog; this is that word, written out. Every field is
/// a column or a kind of drive, in the order of the digit that toggles it, and the dialog
/// writes the change straight back here, so what one chose is still chosen tomorrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DrivesCfg {
    /// `Ctrl+1`: the kind of thing it is — disk, stick, share, memory.
    pub show_type: bool,
    /// `Ctrl+2`: what it is a mount of — the device on Unix, the share behind a mapped
    /// letter on Windows. FAR calls it the associated path and leaves it off.
    pub show_device: bool,
    /// `Ctrl+3`: the volume's own name.
    pub show_label: bool,
    /// `Ctrl+4`: the filesystem.
    pub show_fs: bool,
    /// `Ctrl+5`: the two sizes, total and free.
    pub show_size: bool,
    /// `Ctrl+6`: list the removable drives at all.
    pub show_removable: bool,
    /// `Ctrl+7`: list the panels that are not drives — the sessions, the processes, the
    /// temporary panel.
    pub show_panels: bool,
    /// `Ctrl+8`: list the optical drives at all.
    pub show_optical: bool,
    /// `Ctrl+9`: list the network shares at all.
    pub show_network: bool,
    /// Which of the panels that are not drives the list offers, one by one, so the list
    /// holds what this machine is used for (`Ctrl+7` still hides them all at once).
    pub panels: PanelRows,
}

/// `[drives.panels]`: each panel that is not a drive, on or off in `Alt+F1`.
///
/// The defaults follow the system: what a system has no use for starts off, so the list is
/// short where it can be. Installed programs and services are Windows' and the Linux
/// desktop's habit more than macOS's, where both are the App Store's and launchd's business.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PanelRows {
    pub netbox: bool,
    pub processes: bool,
    pub sockets: bool,
    pub programs: bool,
    pub services: bool,
    /// What starts at login (`:startup`).
    pub startup: bool,
    /// The programs from elsewhere: what fcmd runs, found or not (`:tools`).
    pub tools: bool,
    pub temp: bool,
    /// The system's wastebasket (`:trash`).
    pub trash: bool,
}

impl Default for PanelRows {
    fn default() -> Self {
        let mac = cfg!(target_os = "macos");
        PanelRows {
            netbox: true,
            processes: true,
            sockets: true,
            programs: !mac,
            services: !mac,
            startup: true,
            tools: true,
            temp: true,
            trash: true,
        }
    }
}

impl PanelRows {
    /// Is the panel behind this change-drive value (`:netbox`, `:services`…) on?
    pub fn shows(&self, value: &str) -> bool {
        match value {
            ":netbox" => self.netbox,
            ":processes" => self.processes,
            ":sockets" => self.sockets,
            ":programs" => self.programs,
            ":services" => self.services,
            ":startup" => self.startup,
            ":tools" => self.tools,
            ":temp" => self.temp,
            ":trash" => self.trash,
            _ => true,
        }
    }
}

impl Default for DrivesCfg {
    fn default() -> Self {
        DrivesCfg {
            show_type: true,
            // Off, as it is in FAR: on a laptop with one disk the device column says
            // `/dev/nvme0n1p2` and nothing else.
            show_device: false,
            show_label: true,
            show_fs: true,
            show_size: true,
            show_removable: true,
            show_panels: true,
            show_optical: true,
            show_network: true,
            panels: PanelRows::default(),
        }
    }
}

/// `[arc]`: the guards every archive read goes through (SPEC 04 §4).
///
/// The terminal (`Ctrl+Alt+E`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TermCfg {
    /// What to run, in the terminal pane and for every command typed on the command line.
    /// Empty means the shell the session already uses — `$SHELL` on Unix, `ComSpec` on
    /// Windows — because that is where somebody's aliases and prompt live. `pwsh` or
    /// `powershell` makes the command line PowerShell's (each line is run with `-Command`).
    ///
    /// It is a command line, split the way a shell splits one, so `bash -l` works and a path
    /// with a space in it can be quoted. Nothing expands it: there is no shell in between,
    /// since the thing being started is the shell.
    pub shell: String,
    /// How many lines of what has scrolled off the top to keep.
    pub scrollback: usize,
    /// Keep one shell alive behind the command line, so what a command does outlives it: a
    /// `cd`, an `export`, a function. Off runs each command in a child of its own, which
    /// cannot remember anything but also cannot be confused by a shell that misbehaves.
    ///
    /// A shell with no prompt hook to set — `cmd.exe` — runs a child per command whatever
    /// this says, because half a session, where `cd` works and the exit status does not,
    /// would be worse than none.
    pub subshell: bool,
    /// The panel follows the shell: a `cd` typed at the command line moves the panel too, and
    /// moving the panel moves the shell. The reason the shell is kept at all.
    pub follow_cwd: bool,
    /// Programs that take the whole terminal — an editor, a pager, `top`, `ssh`, another
    /// commander — and so are given it while they run, the way FAR gives the console away,
    /// rather than having their output caught for the user screen. Compared with the first
    /// word of the line, its directory and `.exe` taken off, without regard to case. A line
    /// that starts with `tty:` is given the terminal whatever its program, and a shell's name
    /// typed alone (`cmd`, `powershell`, `bash`…) is a shell to work in until `exit`, as in FAR.
    pub interactive: Vec<String>,
}

impl Default for TermCfg {
    fn default() -> Self {
        TermCfg {
            shell: String::new(),
            scrollback: fcmd_term::SCROLLBACK,
            subshell: true,
            follow_cwd: true,
            interactive: [
                "fcmd", "far", "mc", "vim", "nvim", "vi", "nano", "less", "more", "htop", "top",
                "ssh", "python", "python3",
            ]
            .map(String::from)
            .to_vec(),
        }
    }
}

/// They are configuration because a zip bomb and a legitimate archive of a disk image look
/// alike from the outside, and only the person at the keyboard knows which one this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ArcCfg {
    /// How many entries one archive may list.
    pub max_entries: usize,
    /// The total unpacked size an archive may add up to, in megabytes.
    pub max_total_mb: u64,
    /// Unpacked over packed. Text compresses 10:1 and a disk image far better, so the default
    /// is generous; a thousandfold archive is a bomb or a curiosity.
    pub max_ratio: u64,
    /// How many containers deep a path may go.
    pub max_depth: usize,
    /// How large an archive that is not a file on this disk may be, in megabytes, before it is
    /// refused rather than copied here to be read — one inside another archive, one on a
    /// server. Every decoder reads a file and seeks in it, so such a container is copied to
    /// the temporary directory first, and that copy is paid for in disk (SPEC 04 §4).
    pub max_spill_mb: u64,
}

impl Default for ArcCfg {
    fn default() -> Self {
        let limits = fcmd_arc::Limits::default();
        ArcCfg {
            max_entries: limits.entries,
            max_total_mb: limits.total_bytes >> 20,
            max_ratio: limits.ratio,
            max_depth: limits.depth,
            max_spill_mb: limits.spill_bytes >> 20,
        }
    }
}

impl ArcCfg {
    pub fn limits(&self) -> fcmd_arc::Limits {
        fcmd_arc::Limits {
            entries: self.max_entries,
            total_bytes: self.max_total_mb.saturating_mul(1 << 20),
            ratio: self.max_ratio,
            depth: self.max_depth,
            spill_bytes: self.max_spill_mb.saturating_mul(1 << 20),
        }
    }
}

/// `[find]`: the find dialog's own settings (SPEC 06 §1e).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FindCfg {
    /// Which index `Alt+F7` may ask instead of walking. Empty is the system's own, where
    /// one is on the `PATH` (`plocate` or `locate`, `mdfind`, Everything's `es`); `off` is
    /// none, ever; anything else is a command line whose output is one path per line, with
    /// `{root}` for the folder to look under and `{name}` for the letters the name holds.
    pub index: String,
}

/// `[print]`: how a file is printed (`Alt+F5`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrintCfg {
    /// The command line that prints one file, with `{file}` for it. Empty is the system's
    /// own: `lp`, else `lpr`, on Linux and macOS, and Notepad's `/p` on Windows.
    pub command: String,
}

/// `[editor]`: how the editor behaves. The viewer's own settings are still to come.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditCfg {
    /// How wide a tab is drawn, and how far one indent moves a line.
    pub tab_width: usize,
    /// What happens to tabs, which is three policies and not a boolean (FAR has the same
    /// three): `keep` leaves every tab alone, `typed` turns a newly typed tab into spaces and
    /// leaves the ones already in the file, and `all` also expands the ones in the file when
    /// it is opened — which changes the file on the first save, and is why it is not default.
    pub tabs: String,
    /// A new line starts with the indent of the one above it.
    pub auto_indent: bool,
    /// Draw a space as `·` and a tab as `→`, so trailing space and a mixed indent show.
    pub show_whitespace: bool,
    /// Number the lines in a gutter left of the text. `Alt+N` in the editor turns it on and
    /// off for the file in front; this is what every file opens with.
    pub line_numbers: bool,
    /// Open a file where the cursor was left the last time it was edited: the line, the
    /// column and the first line on the screen, as FAR's *Save file position* does, and
    /// on by default as it is there.
    pub remember: bool,
    /// Where the cursor lands on a match: at its start, or just after it. FAR offers both,
    /// because the first is for reading and the second for typing over what was found.
    pub cursor_after_match: bool,
    /// May the cursor stand past the end of a line, where there is nothing?
    ///
    /// Off, the arrows and the mouse stop at the last character and `Right` there goes to the
    /// next line, which is what a text editor does. On, the cursor goes where it is sent and
    /// the line is padded with spaces only if something is typed there — which is what one
    /// wants when lining up a column of numbers, or marking the same columns down a file. FAR
    /// has the same setting, off by default, and so is this.
    pub beyond_eol: bool,
    /// Take the spaces and tabs off the end of every line when the file is saved. Off by
    /// default: a save that changes lines nobody touched is a diff nobody asked for.
    pub trim_trailing: bool,
    /// How many steps `Ctrl+Z` can take back in one file. A burst of typing is one step, so
    /// a thousand is a long afternoon; the limit is there so that a file left open for days
    /// does not keep every key ever pressed in it.
    pub undo_depth: usize,
    /// The editor that is not ours, as a command line: `{file}` is the file and `{line}`
    /// the line to open it at — `code -w {file}`, `vim +{line} {file}`, `notepad++ {file}`.
    /// `Alt+F4` runs it, before `$VISUAL` and `$EDITOR`; an `[[assoc]]` block for the file
    /// still comes first. Empty is none.
    pub external: String,
    /// FAR's "use the external editor for F4": `F4` runs the external editor and `Alt+F4`
    /// ours, instead of the other way round.
    pub use_external: bool,
    /// Replacements kept under a name (`[[editor.replace]]`), offered by `Alt+Shift+F7`
    /// before the recent ones (FAR's issue #282).
    pub replace: Vec<ReplaceTemplate>,
}

/// One kept replacement: what to look for and what to put there, as the editor's `Ctrl+F7`
/// would take them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReplaceTemplate {
    pub name: String,
    pub find: String,
    pub with: String,
}

impl Default for EditCfg {
    fn default() -> Self {
        EditCfg {
            tab_width: 4,
            tabs: "typed".into(),
            auto_indent: true,
            show_whitespace: false,
            line_numbers: false,
            remember: true,
            cursor_after_match: false,
            beyond_eol: false,
            trim_trailing: false,
            undo_depth: 1000,
            external: String::new(),
            use_external: false,
            replace: Vec::new(),
        }
    }
}

/// `[viewer]`: how the viewer behaves and how much of its chrome is drawn (SPEC 05 §1).
///
/// The three chrome rows are settings *and* keys (`Ctrl+B`, `Ctrl+Shift+B`, `Ctrl+S`), which
/// is FAR's arrangement: the setting is what every file opens with, and the key takes a row
/// away for the one long line or wide dump that needs the whole window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewCfg {
    /// Is the key bar drawn under the content? `Ctrl+B` toggles it.
    pub key_bar: bool,
    /// Is the top line — the name and the position — drawn? `Ctrl+Shift+B` toggles it.
    pub status_line: bool,
    /// Is a scrollbar drawn down the right edge? `Ctrl+S` toggles it. Off by default, as it
    /// is in FAR, and because the status line already says the position as a percentage.
    pub scrollbar: bool,
    /// How a file opens: `off`, `char` or `word`. FAR opens without wrapping and `F2`
    /// changes it; this is what that starts from.
    pub wrap: String,
    /// What a tab expands to. Eight, which is what a terminal and `cat` do — a file that
    /// lined something up with tabs was written against that number.
    pub tab_width: usize,
    /// Open a file where it was left last time, in the code page and the mode it was read in,
    /// with the bookmarks that were set (SPEC 05 §1.12).
    ///
    /// FAR has this and so do we. It is a setting because somebody who reads log files all
    /// day wants every one to open at the end rather than where they stopped last week.
    pub remember: bool,
    /// How a picture is drawn: `auto`, `kitty`, `iterm`, `sixel` or `off` (SPEC 05 §1.14a).
    ///
    /// `auto` draws real pixels where the terminal is known to — decided from what it
    /// exports in the environment, never by asking it — and half blocks everywhere else.
    /// The three names are for a terminal the environment cannot vouch for (Windows Terminal
    /// from 1.22 and `xterm -ti 340` draw `sixel`, VS Code draws `iterm` with its own
    /// setting on); `off` is half blocks always.
    pub pixels: String,
    /// The width of one cell in pixels, for scaling a picture to the cells it covers. Zero
    /// asks the system and falls back to eight.
    pub cell_width: u16,
    /// The height of one cell in pixels. Zero asks the system and falls back to sixteen.
    pub cell_height: u16,
    /// The viewer that is not ours, as a command line with `{file}` (and `{line}`, which is
    /// 1): `less {file}`, `bat --paging=always {file}`. `Alt+F3` runs it, before `$PAGER`;
    /// an `[[assoc]]` block for the file still comes first. Empty is none.
    pub external: String,
    /// FAR's "use the external viewer for F3": `F3` runs the external viewer and `Alt+F3`
    /// ours, instead of the other way round.
    pub use_external: bool,
}

impl Default for ViewCfg {
    fn default() -> Self {
        ViewCfg {
            key_bar: true,
            status_line: true,
            scrollbar: false,
            remember: true,
            pixels: "auto".into(),
            cell_width: 0,
            cell_height: 0,
            external: String::new(),
            use_external: false,
            wrap: "off".into(),
            // The same eight `fcmd_view::TAB_WIDTH` has. This crate does not depend on the
            // viewer, so the number is written twice and a test compares the two.
            tab_width: 8,
        }
    }
}

impl ViewCfg {
    /// How a picture is drawn. Anything the setting does not name is `off`: half blocks
    /// cannot go wrong, and a protocol sent to a terminal that does not draw it can.
    pub fn pixels_kind(&self) -> &str {
        match self.pixels.trim() {
            "auto" => "auto",
            "kitty" => "kitty",
            "iterm" => "iterm",
            "sixel" => "sixel",
            _ => "off",
        }
    }

    /// The size of a cell the configuration states, when it states both halves of it.
    pub fn cell_pixels(&self) -> Option<(u16, u16)> {
        (self.cell_width > 0 && self.cell_height > 0).then_some((self.cell_width, self.cell_height))
    }

    /// The wrap a file opens with. Anything the setting does not name is `off`, because a
    /// viewer that wrapped when it was told something it did not understand would be worse
    /// than one that did not wrap.
    pub fn wrap_kind(&self) -> &str {
        match self.wrap.trim() {
            "char" | "on" | "true" => "char",
            "word" => "word",
            _ => "off",
        }
    }
}

impl EditCfg {
    /// Should a tab typed now become spaces?
    pub fn expand_typed(&self) -> bool {
        matches!(self.tabs.trim(), "typed" | "all")
    }

    /// Should the tabs already in the file become spaces when it is opened?
    pub fn expand_on_open(&self) -> bool {
        self.tabs.trim() == "all"
    }
}

/// A `[[site]]` block: one entry of the netbox's site list.
///
/// Secrets are never here. A site says *how* to authenticate (`agent`, `key:<path>`, `ask`)
/// and the password or passphrase is asked for when the connection needs it
/// (`docs/spec/04-vfs.md` §6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteCfg {
    /// Short name, shown in the site list and usable from the command line.
    #[serde(default)]
    pub id: String,
    /// `sftp`, `ftp` or `ftps`. The port it implies — 22 or 21 — is what a site with no
    /// `port` of its own gets.
    #[serde(default = "default_scheme")]
    pub scheme: String,
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keepalive_secs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compress: Option<bool>,
    /// At most this many kilobytes a second for a copy to or from this site, so a big
    /// transfer leaves the rest of the line usable. `None` or 0 is as fast as it goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_kbps: Option<u64>,
    /// `ssh -J`: the one host this site is reached *through*, as `host`, `user@host` or
    /// `user@host:port`. SFTP only — it is an SSH tunnel, and FTP and WebDAV have nothing to
    /// build one out of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<String>,
}

/// A blank site, as the session editor starts from: the scheme is the only field with a
/// sensible value, and `serde` fills the same one in for a `[[site]]` that leaves it out.
impl Default for SiteCfg {
    fn default() -> SiteCfg {
        SiteCfg {
            id: String::new(),
            scheme: default_scheme(),
            host: String::new(),
            port: None,
            user: None,
            auth: None,
            start_dir: None,
            group: None,
            keepalive_secs: None,
            compress: None,
            max_kbps: None,
            jump: None,
        }
    }
}

/// The folder the system keeps a user's configuration in, worked out from the environment the
/// way each system documents it: `%APPDATA%` on Windows, `~/Library/Application Support` on
/// macOS, and elsewhere `$XDG_CONFIG_HOME` when it is an absolute path, else `~/.config`.
/// `None` when the variables it needs are not there. The lookup is a parameter so a test can
/// hand it an environment of its own.
fn config_dir(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let abs = |v: std::ffi::OsString| Some(PathBuf::from(v)).filter(|p| p.is_absolute());
    if cfg!(windows) {
        return var("APPDATA").and_then(abs);
    }
    let home = var("HOME").and_then(abs);
    if cfg!(target_os = "macos") {
        return home.map(|h| h.join("Library").join("Application Support"));
    }
    var("XDG_CONFIG_HOME")
        .and_then(abs)
        .or_else(|| home.map(|h| h.join(".config")))
}

fn default_scheme() -> String {
    "sftp".to_string()
}

/// `[plugins]`: the plugins found that are turned off, by id. A plugin turned off is still
/// listed in *Options → Plugins configuration*, so it can be turned on again; nothing it
/// brings is used.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PluginsCfg {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub disabled: Vec<String>,
}

impl PluginsCfg {
    pub fn is_on(&self, id: &str) -> bool {
        !self.disabled.iter().any(|d| d == id)
    }
}

/// A `[[decompile]]` rule: an external tool that turns a compiled file into readable text.
///
/// FinalCommander disassembles x86 and AArch64 code itself; real decompilation is a research
/// project, so it calls the specialists instead of reimplementing them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecompileRule {
    /// Shown in the viewer's status line.
    pub name: String,
    /// `*.class`, `*.pyc`, or an exact file name.
    #[serde(rename = "match")]
    pub mask: String,
    /// The command. `{file}` is replaced with the path; it is executed directly, never
    /// through a shell.
    pub cmd: String,
}

/// An `[[archiver]]` block: a program on the machine that reads a format this program does not.
///
/// The table language is FAR's MultiArc, written down in `docs/05-multiarc.md`. The shipped
/// `7z` table is a default: a block here with the same `name` replaces it, and any other goes
/// in front of it, so it is asked first.
///
/// ```toml
/// [[archiver]]
/// name = "unace"
/// extensions = ["ace"]
/// magic = "2A 2A 41 43 45 2A 2A"
/// magic_at = 7
/// List = "v %A"
/// Extract = "x -y %A @%L"
///
/// [archiver.listing]
/// start = "^Date    Time"
/// end = "^listed:"
/// rows = ['^(?<size>\d+)\s+(?<name>\S.*)$']
/// ```
///
/// The operations are written at the top of the block under MultiArc's own key names, so a
/// table copied out of a `custom.ini` keeps its keys. They are collected rather than declared,
/// which is also what lets a key that is not an operation be named in a warning instead of
/// vanishing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchiverCfg {
    /// What the table is called: in a message, in the panel's frame, and to replace a shipped
    /// table of the same name.
    pub name: String,
    /// The program to run, found on the `PATH`. When absent, the `name` is the program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// The extensions it claims, without the dot.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// The bytes that prove the format, as two-digit hex separated by spaces: `"52 61 72 21"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic: Option<String>,
    /// Where the magic is. Absent means at the very start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic_at: Option<usize>,
    /// Trust the bytes and ignore the name.
    #[serde(default)]
    pub magic_only: bool,
    #[serde(default)]
    pub listing: ListingCfg,
    /// `List`, `Extract`, `ExtractWithoutPath`, `Test`: the command lines, by operation.
    #[serde(flatten)]
    pub commands: BTreeMap<String, toml::Value>,
}

/// How to read what an `[[archiver]]`'s `List` printed (`docs/05-multiarc.md` §5).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListingCfg {
    /// Rows begin after the line this matches; a leading `^` anchors it to the line's start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// And stop at the line this matches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Lines to drop wherever they are.
    pub skip: Vec<String>,
    /// Patterns with named captures, tried in order: `name` is required; `size`,
    /// `packedSize`, `attr`, `crc` and `mYear` `mMonth` `mDay` `mHour` `mMin` `mSec` are read
    /// when they are there.
    pub rows: Vec<String>,
    /// The letter that, in the `attr` capture, means the row is a directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir_attr: Option<String>,
}

impl ArchiverCfg {
    /// The table this block describes, or the reason it does not describe one.
    ///
    /// A block that is wrong is refused whole, with its name in the reason, rather than
    /// installed half-working: a table that lists but whose grammar reads nothing is a format
    /// that opens empty, which is worse than one that does not open and says why.
    pub fn tool(&self) -> Result<fcmd_arc::Tool, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("an [[archiver]] block has no name".to_string());
        }
        let why = |reason: String| format!("[[archiver]] `{name}`: {reason}");

        let mut commands = BTreeMap::new();
        for (key, value) in &self.commands {
            let Some(op) = fcmd_arc::Op::of_key(key) else {
                return Err(why(format!(
                    "`{key}` is neither a setting of the block nor an operation"
                )));
            };
            let Some(line) = value.as_str() else {
                return Err(why(format!("`{key}` has to be a command line, in quotes")));
            };
            // The rule of `docs/05-multiarc.md` §9: a program driven from a table only reads.
            // A line for an operation that writes is refused by name, so that somebody who
            // copied a whole MultiArc table across learns why `Add` does nothing, instead of
            // finding out by pressing it.
            if op.writes() {
                return Err(why(format!(
                    "`{key}` would change the archive, and a program driven from a table only \
                     reads (docs/05-multiarc.md §9) — take the line out"
                )));
            }
            commands.insert(op, line.to_string());
        }
        if !commands.contains_key(&fcmd_arc::Op::List) {
            return Err(why(
                "it has no `List` line, so nothing could ever be read with it".to_string(),
            ));
        }

        let magic = match &self.magic {
            None => None,
            Some(hex) => {
                let mut bytes = Vec::new();
                for pair in hex.split_whitespace() {
                    let byte = u8::from_str_radix(pair, 16).map_err(|_| {
                        why(format!(
                            "`magic` is two-digit hex separated by spaces, and `{pair}` is not"
                        ))
                    })?;
                    bytes.push(byte);
                }
                if bytes.is_empty() {
                    return Err(why("`magic` is empty".to_string()));
                }
                Some(fcmd_arc::Magic {
                    bytes,
                    at: self.magic_at,
                })
            }
        };
        if self.magic_only && magic.is_none() {
            return Err(why(
                "`magic_only` with no `magic` would claim nothing at all".to_string(),
            ));
        }
        let extensions: Vec<String> = self
            .extensions
            .iter()
            .map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        if extensions.is_empty() && magic.is_none() {
            return Err(why(
                "it has neither `extensions` nor `magic`, so no file would ever be handed to it"
                    .to_string(),
            ));
        }

        let dir_attr = match self.listing.dir_attr.as_deref() {
            None => None,
            Some(text) => {
                let mut chars = text.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Some(c),
                    _ => {
                        return Err(why(format!(
                            "`listing.dir_attr` is one letter, not `{text}`"
                        )))
                    }
                }
            }
        };
        if self.listing.rows.is_empty() {
            return Err(why(
                "`listing.rows` is empty, so every listing would come back with nothing in it"
                    .to_string(),
            ));
        }
        let listing = fcmd_arc::Listing {
            start: self.listing.start.as_deref().map(fcmd_arc::Anchor::new),
            end: self.listing.end.as_deref().map(fcmd_arc::Anchor::new),
            skip: self
                .listing
                .skip
                .iter()
                .map(|s| fcmd_arc::Anchor::new(s))
                .collect(),
            rows: self.listing.rows.clone(),
            dir_attr,
        };
        // Compiled here, once, so a pattern that does not compile is refused at startup with
        // the regex's own reason — not on the first `Enter`, as an archive that "is broken".
        listing.reader().map_err(|e| why(e.to_string()))?;

        let tool = fcmd_arc::Tool {
            name: name.to_string(),
            program: self
                .program
                .clone()
                .filter(|p| !p.trim().is_empty())
                .unwrap_or_else(|| name.to_string()),
            extensions,
            magic,
            magic_only: self.magic_only,
            commands,
            all_files: None,
            default_extension: None,
            listing,
        };
        // And every line has to fill in, with nothing in hand and with everything: a brace
        // that is never closed is found now.
        for op in fcmd_arc::Op::ALL.into_iter().filter(|op| tool.can(*op)) {
            tool.line(op, &fcmd_arc::Fill::default())
                .map_err(|e| why(e.to_string()))?;
        }
        Ok(tool)
    }
}

/// Does `mask` apply to `name`? `*.ext` compares the extension, anything else the whole file
/// name, both without regard to case.
///
/// One function for both the `[[decompile]]` and the `[[assoc]]` blocks, because it is one
/// rule and the two had better agree about it. A name with no dot in it has no extension, so
/// `*.md` does not match a file called `md` — which the first spelling of this got wrong, and
/// which a test now says.
pub fn mask_matches(mask: &str, name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let mask = mask.trim().to_ascii_lowercase();
    if mask.is_empty() {
        return false;
    }
    match mask.strip_prefix("*.") {
        Some(ext) => match name.rsplit_once('.') {
            Some((stem, found)) => !stem.is_empty() && found == ext,
            None => false,
        },
        None => name == mask,
    }
}

impl DecompileRule {
    /// Does this rule apply to `name`? See [`mask_matches`].
    pub fn matches(&self, name: &str) -> bool {
        mask_matches(&self.mask, name)
    }

    /// The program the rule runs, for an availability check.
    pub fn program(&self) -> &str {
        self.cmd.split_whitespace().next().unwrap_or("")
    }
}

/// `[[assoc]]` blocks: what to run for a kind of file (SPEC 06 §5).
///
/// A mask and up to three commands, each optional: what `Enter` does, what `F3` does instead
/// of the internal viewer, what `F4` does instead of the internal editor. A command goes
/// through the same substitutions the command line and the user menu use, so `{file}` is the
/// path and `{file}` is the path in quotes.
/// `[[highlight]]` blocks: which rows the panel paints differently, and how (SPEC 02 §5).
///
/// A group is a condition and a colour. The condition is written in the words a filter uses,
/// because it *is* a filter — the same masks, the same size and age spellings, the same
/// attribute letters — and what is left out is not asked about. The first group that matches
/// a row decides, so the order in the file is the order of precedence; the built-in groups
/// FAR ships with come after them all.
///
/// ```toml
/// [[highlight]]
/// name = "Rust"
/// mask = "*.rs"
/// fg = "#d7875f"
///
/// [[highlight]]
/// name = "Fresh"
/// age = "<=1"
/// fg = "#87d787"
/// ```
/// One `[[sort_group]]` block: a band of the listing, in the order the blocks are written.
///
/// ```toml
/// [[sort_group]]
/// name = "sources"
/// mask = "*.rs,*.toml"
///
/// [[sort_group]]
/// name = "build output"
/// mask = "*.o,*.rlib,*.d"
/// place = "back"
/// ```
///
/// The bands in front keep the order they are written in, and so do the ones behind; the
/// files that match nothing sit between them. `Shift+F11` turns the whole thing on and off.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SortGroupCfg {
    /// What to call the band, for the message that says which one a file is in.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// A mask list, with the groups a filter knows: `*.rs`, `<arc>`, `*.log|*.tmp`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mask: String,
    /// `front` (the default) or `back`: which side of the ungrouped files this band sits on.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub place: String,
}

/// One `[[codepage]]` block: a code page the viewer's `F8` cycles, and what to call it.
///
/// ```toml
/// [[codepage]]
/// id = "windows-1251"      # the id the list shows; `cp1251` and `CP-1251` are the same page
/// name = "Russo"           # optional: what to call it in the list
/// favourite = true         # `F8` walks only the favourites
/// ```
///
/// With no block marked `favourite`, `F8` walks the five pages the program handles itself —
/// which is what it did before any of this existed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CodepageCfg {
    pub id: String,
    /// What the list calls it, or empty for the name the program has.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub favourite: bool,
}

/// One `[[mask_group]]` block: a named mask list that every mask field can use as `<name>`.
///
/// ```toml
/// [[mask_group]]
/// name = "images"
/// mask = "*.png,*.jpg,*.jpeg,*.gif,*.webp,*.svg"
/// ```
///
/// The three FAR ships with — `<arc>`, `<temp>`, `<exec>` — are there without being written
/// down, and a block of the same name replaces one of them rather than adding to it: that is
/// how somebody who keeps `.cbz` files teaches `<arc>` about them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaskGroupCfg {
    /// What it is called between the angle brackets. Case does not matter.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// A mask list, which may name other groups: groups nest.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mask: String,
}

/// One column of a `[[column_set]]` block.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColumnCfg {
    /// What the column holds: `name`, `ext`, `size`, `allocated`, `mtime`, `btime`, `atime`,
    /// `attrs`, `owner`, `group`, `links`, `descr`.
    #[serde(rename = "type", skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// `10`, `"20%"`, `"*"` to take what is left, or `0` for the column's own natural width —
    /// FAR's own spelling, which is why it is a number *or* a string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<toml::Value>,
    /// `left` or `right`, where the column's own default is not what is wanted.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub align: String,
    /// `human` or `bytes` on a size; a `strftime` string on a date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fmt: Option<String>,
}

/// A `[[column_set]]` block: the columns one view mode draws.
///
/// `id` is the digit the view is on, so `id = 3` replaces what `Ctrl+3` draws. A block with no
/// column, or whose columns cannot be read, is reported on the startup screen and the built-in
/// mode is drawn instead — a panel that drew nothing would be a worse answer than a panel that
/// looks as it always did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColumnSetCfg {
    pub id: u8,
    /// What to call it, for the message when something in it does not read.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<ColumnCfg>,
    /// FAR's own pair of strings instead of the list above, for a mode somebody already has
    /// in their FAR configuration: `far_types = "N,SC,DM"` with `far_widths = "0,9,16"`
    /// (SPEC 02 §3b). What we have no column for is reported rather than dropped in silence.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub far_types: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub far_widths: String,
    /// The switches of FAR's own column dialog, which are per mode rather than per program
    /// (SPEC 02 §3b). Left out, each is what this program drew before they existed: the
    /// extensions of files lined up down the right of the name field, and nothing else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fullscreen: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align_extensions: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align_folder_extensions: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folders_upper: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files_lower: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper_to_lower: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HighlightCfg {
    /// What to call the group — in a message when it does not parse, and in the dialog that
    /// will one day list them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// A mask list, with the groups a filter knows: `*.rs`, `<arc>`, `*.log|*.tmp`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mask: String,
    /// `file`, `dir`, or empty for both.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// A size window, in the spelling the filter dialog takes: `1M-10M`, `-4K` up to four
    /// kibibytes, `1G-` a gibibyte and over. A lone `1M` is a lower bound.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub size: String,
    /// How old, in whole days and in the dialog's spelling: `<=1` for today and yesterday,
    /// `>=30` for a month old and older, `7-30` for a window between the two.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub age: String,
    /// Which timestamp `age` is about: `write` (the default), `create`, `access`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub date_field: String,
    /// The attribute letters: `h` hidden, `r` read-only, `x` executable, `s` system,
    /// `b` broken link — each one optionally after a `-` for "must not".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub attrs: String,
    /// The ink: `#rrggbb`, a colour name, or the name of a theme key such as `file.archive`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fg: String,
    /// The background, written the same way. Left out, the row keeps the panel's.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bg: String,
}

/// A named panel filter (SPEC 02 §5): the conditions of a `[[highlight]]` group without its
/// colours, in the same spellings, because the two are one condition set.
/// One `[[ai]]` block: where a language model answers, and how to ask it (SPEC 06 §14).
///
/// The token is never in this file: `token_env` names the environment variable that holds
/// it, so the settings can be shared, committed or pasted into an issue without a secret in
/// them. A local server (Ollama) needs none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiCfg {
    pub name: String,
    /// The endpoint itself: `https://api.openai.com/v1/chat/completions`,
    /// `https://api.anthropic.com/v1/messages`, `http://localhost:11434/api/chat`.
    pub url: String,
    pub model: String,
    /// `openai` (and every server that speaks its chat API), `anthropic` or `ollama`.
    pub api: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub token_env: String,
    /// What the model is told before the question, if anything.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub system: String,
    /// The longest answer to ask for; 0 is the default of 4096.
    #[serde(skip_serializing_if = "is_zero_u32")]
    pub max_tokens: u32,
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// `[ai_guard]`: what stands between a question and the service it goes to (SPEC 06 §14.2).
///
/// Its own table, not `[ai]`: `[[ai]]` is the list of services, and TOML does not let one
/// name be both a list and a table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AiGuardCfg {
    /// Mask what looks like a key, a token, a private key or a password in everything that
    /// is sent — the question, the files, the earlier turns. On unless turned off.
    pub redact: bool,
    /// Regular expressions of the user's own, masked like the built-in shapes: the first
    /// group when the pattern has one, all it matched otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub patterns: Vec<String>,
    /// Ask only services on this machine: `localhost`, `127.0.0.0/8`, `::1`, a socket in
    /// the file system, and `local_hosts`. Anything else is refused before it is sent.
    pub local_only: bool,
    /// Hosts that count as this machine for `local_only`: a model on the user's own
    /// network, by name or address.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub local_hosts: Vec<String>,
}

impl Default for AiGuardCfg {
    fn default() -> Self {
        AiGuardCfg {
            redact: true,
            patterns: Vec::new(),
            local_only: false,
            local_hosts: Vec::new(),
        }
    }
}

/// One `[[sync]]` block: a pair of directories and how to synchronise them, under a name
/// (SPEC 03 §10a, SPEC 07 §2b-septies).
///
/// The four boxes of the dialog are written out even when they are off: a block that says
/// `delete_extra = false` is a block somebody can read and be sure of, and this is the one
/// place in the file where being sure matters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncCfg {
    /// What the list of saved synchronisations calls it.
    pub name: String,
    /// The two directories. The left one is the source when the run is one way.
    pub left: String,
    pub right: String,
    pub recursive: bool,
    pub both_ways: bool,
    pub delete_extra: bool,
    pub by_content: bool,
    /// Only the names that match are paired up; empty is every name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub filter: String,
    /// The file the report of a run is written to; empty writes none.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub report: String,
}

impl Default for SyncCfg {
    /// What the dialog starts as: into the subdirectories, one way, nothing taken out.
    fn default() -> SyncCfg {
        SyncCfg {
            name: String::new(),
            left: String::new(),
            right: String::new(),
            recursive: true,
            both_ways: false,
            delete_extra: false,
            by_content: false,
            filter: String::new(),
            report: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterCfg {
    /// What the filters menu calls it.
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mask: String,
    /// `file`, `dir`, or empty for both.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub size: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub age: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub date_field: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub attrs: String,
}

impl FilterCfg {
    /// The block as the one line the filter bar and the selection keys take — so a saved
    /// filter is parsed by the same code as a typed one, and putting it in the bar shows the
    /// user exactly what it says.
    pub fn line(&self) -> String {
        let mut words: Vec<String> = Vec::new();
        if !self.mask.trim().is_empty() {
            words.push(self.mask.trim().to_string());
        }
        if !self.size.trim().is_empty() {
            words.push(format!("size:{}", self.size.trim()));
        }
        if !self.age.trim().is_empty() {
            let field = self.date_field.trim();
            if field.is_empty() || field == "write" {
                words.push(format!("age:{}", self.age.trim()));
            } else {
                words.push(format!("age:{field}:{}", self.age.trim()));
            }
        }
        if !self.attrs.trim().is_empty() {
            words.push(format!("attr:{}", self.attrs.trim()));
        }
        if !self.kind.trim().is_empty() {
            words.push(format!("kind:{}", self.kind.trim()));
        }
        words.join(" ")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssocCfg {
    /// `*.md`, or an exact file name like `Makefile`.
    #[serde(rename = "match")]
    pub mask: String,
    /// Shown in the *Open with* list; the mask is used when this is empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// What `Enter` runs.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub open: String,
    /// What `F3` runs instead of the internal viewer.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub view: String,
    /// What `F4` runs instead of the internal editor.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub edit: String,
}

impl AssocCfg {
    /// Does this block apply to `name`? See [`mask_matches`], which the `[[decompile]]`
    /// blocks share: it is one rule and the two had better agree about it.
    pub fn matches(&self, name: &str) -> bool {
        mask_matches(&self.mask, name)
    }

    /// What the list calls it.
    pub fn label(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.mask
        } else {
            &self.name
        }
    }
}

/// The command that hands a file to whatever the desktop has registered for it.
///
/// Every platform has exactly one of these and they all take the path as their argument, so
/// there is nothing to configure and nothing to guess: `xdg-open` on Unix (the freedesktop
/// one, which is also what the BSDs ship), `open` on macOS, and `cmd /c start` on Windows,
/// where the shell builtin is the opener and `start`'s first quoted argument is a window
/// title rather than a file — hence the empty one.
pub fn desktop_open_command() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "open {file}"
    }
    #[cfg(target_os = "windows")]
    {
        "cmd /c start \"\" {file}"
    }
    // Android has no opener of its own: Termux's `termux-open` is the one there is. The
    // FinalCommander app opens files itself, asked through the terminal (`OSC 7770`), and
    // never runs this.
    #[cfg(target_os = "android")]
    {
        "termux-open {file}"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "android")))]
    {
        "xdg-open {file}"
    }
}

/// Rules compiled in, used when the config file does not override them. Each is tried only if
/// its program is actually installed.
pub fn default_decompile_rules() -> Vec<DecompileRule> {
    let rule = |name: &str, mask: &str, cmd: &str| DecompileRule {
        name: name.to_string(),
        mask: mask.to_string(),
        cmd: cmd.to_string(),
    };
    vec![
        rule("javap", "*.class", "javap -c -p -constants {file}"),
        rule("ilspycmd", "*.dll", "ilspycmd {file}"),
        rule("python -m dis", "*.pyc", "python3 -m dis {file}"),
        rule("wasm2wat", "*.wasm", "wasm2wat {file}"),
        rule("objdump", "*.o", "objdump -d -C {file}"),
        rule("objdump", "*.so", "objdump -d -C {file}"),
        rule("objdump", "*.a", "objdump -d -C {file}"),
        rule(
            "retdec",
            "*.exe",
            "retdec-decompiler --cleanup -o /dev/stdout {file}",
        ),
    ]
}

/// Is `program` on the PATH (or an existing path of its own)?
pub fn command_exists(program: &str) -> bool {
    if program.is_empty() {
        return false;
    }
    let candidate = Path::new(program);
    if candidate.components().count() > 1 {
        return candidate.is_file();
    }
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| {
        let direct = dir.join(program);
        if direct.is_file() {
            return true;
        }
        // Windows: the extension is implied.
        ["exe", "bat", "cmd", "com"]
            .iter()
            .any(|ext| dir.join(format!("{program}.{ext}")).is_file())
    })
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub panel: PanelCfg,
    pub operations: OperationsCfg,
    pub ui: UiCfg,
    /// `[[theme]]` blocks: themes live in the config file, not in a themes directory.
    #[serde(rename = "theme")]
    pub themes: Vec<toml::Table>,
    /// `[[keymap]]` blocks: same reasoning.
    #[serde(rename = "keymap")]
    pub keymaps: Vec<toml::Table>,
    /// `[[decompile]]` blocks: external tools the viewer may call.
    #[serde(rename = "decompile")]
    pub decompile: Vec<DecompileRule>,
    /// `[[archiver]]` blocks: programs on the machine that read formats this one does not,
    /// in front of the shipped table (`docs/05-multiarc.md`).
    #[serde(rename = "archiver", skip_serializing_if = "Vec::is_empty")]
    pub archivers: Vec<ArchiverCfg>,
    pub net: NetCfg,
    pub link: LinkCfg,
    pub cmdline: CmdLineCfg,
    pub compare: CompareCfg,
    pub drives: DrivesCfg,
    pub arc: ArcCfg,
    pub term: TermCfg,
    pub find: FindCfg,
    pub print: PrintCfg,
    pub editor: EditCfg,
    pub viewer: ViewCfg,
    /// `[[site]]` blocks: the netbox's site list.
    #[serde(rename = "site")]
    pub sites: Vec<SiteCfg>,
    /// `[[s3]]` blocks: object storage services.
    #[serde(rename = "s3")]
    pub s3: Vec<S3Cfg>,
    /// `[[assoc]]` blocks: what to run for a kind of file (SPEC 06 §5).
    #[serde(rename = "assoc")]
    pub assocs: Vec<AssocCfg>,
    /// `[[highlight]]` blocks: the panel's own colours by condition (SPEC 02 §5).
    #[serde(rename = "highlight")]
    pub highlight: Vec<HighlightCfg>,
    /// `[[filter]]` blocks: the named panel filters the filters menu offers (SPEC 02 §5).
    #[serde(rename = "filter")]
    pub filters: Vec<FilterCfg>,
    /// `[[sync]]` blocks: the saved synchronisations, each a pair of directories and its
    /// rules under a name (SPEC 03 §10a).
    #[serde(rename = "sync", skip_serializing_if = "Vec::is_empty")]
    pub syncs: Vec<SyncCfg>,
    /// `[[ai]]` blocks: the language models `ai:` can ask (SPEC 06 §14). The first is the
    /// one `ai:` asks; `ai:name:` asks another by its name.
    #[serde(rename = "ai")]
    pub ais: Vec<AiCfg>,
    /// `[ai_guard]`: redaction before anything is sent (SPEC 06 §14.2).
    pub ai_guard: AiGuardCfg,
    /// `[[sort_group]]` blocks: the bands the sort groups cut a listing into (SPEC 02 §4).
    #[serde(rename = "sort_group")]
    pub sort_groups: Vec<SortGroupCfg>,
    /// `[[column_set]]` blocks: the user's own columns for a view mode (SPEC 02 §3a).
    #[serde(rename = "column_set")]
    pub column_sets: Vec<ColumnSetCfg>,
    /// `[[mask_group]]` blocks: the named mask lists every mask field can use (SPEC 02 §5b).
    #[serde(rename = "mask_group")]
    pub mask_groups: Vec<MaskGroupCfg>,
    /// `[[codepage]]` blocks: which code pages `F8` cycles, and what to call them
    /// (SPEC 05 §1.12).
    #[serde(rename = "codepage")]
    pub codepages: Vec<CodepageCfg>,
    /// `[plugins]`: which of the plugins found are turned off (SPEC 08 §1c).
    pub plugins: PluginsCfg,
    /// The `[[decompile]]` rules the loaded plugins bring, asked after the configuration's
    /// own. Not part of the file: a plugin's rules live in the plugin, and saving the setup
    /// must not copy them into `fcmd.toml`.
    #[serde(skip)]
    pub plugin_decompile: Vec<DecompileRule>,
    /// The `[[assoc]]` blocks the loaded plugins bring, after the configuration's own.
    #[serde(skip)]
    pub plugin_assocs: Vec<AssocCfg>,
    /// The `[[mask-group]]` blocks the loaded plugins bring, under the configuration's own.
    #[serde(skip)]
    pub plugin_mask_groups: Vec<MaskGroupCfg>,
    /// Anything we did not recognise, kept so `--dump-config` can show it and warn.
    #[serde(flatten, skip_serializing)]
    pub unknown: BTreeMap<String, toml::Value>,
}

impl Config {
    /// The named mask lists in force: the three FAR ships with, and the `[[mask_group]]`
    /// blocks over them.
    ///
    /// A block with the name of a built-in one replaces it, because that is what somebody
    /// writing `<arc>` again means; a block with no name or no masks is nothing and is
    /// passed over rather than refused — a mask field that found an empty group would say
    /// something unhelpful about a line nobody is looking at.
    pub fn mask_groups(&self) -> fcmd_core::filter::Groups {
        let mut groups = fcmd_core::filter::default_groups();
        // `<arc>` is what this run opens, computed rather than written down, so its colour
        // means "`Enter` goes into it" (SPEC 02 §5). A `[[mask_group]]` called `arc` still
        // replaces it below.
        groups.insert("arc", &fcmd_arc::openable_masks());
        // A plugin's groups first, so one of the configuration's own of the same name wins.
        for block in self.plugin_mask_groups.iter().chain(&self.mask_groups) {
            let (name, mask) = (block.name.trim(), block.mask.trim());
            if name.is_empty() || mask.is_empty() {
                continue;
            }
            groups.insert(name, mask);
        }
        groups
    }

    /// Load the config file if it exists. A missing file is not an error; a broken one is.
    pub fn load(paths: &Paths) -> Result<(Config, Vec<String>), ConfigError> {
        let mut warnings: Vec<String> = Vec::new();
        let file = paths.config_file.clone();
        if !file.exists() {
            return Ok((Config::default(), warnings));
        }
        let src = std::fs::read_to_string(&file).map_err(|source| ConfigError::Io {
            path: file.display().to_string(),
            source,
        })?;
        let (cfg, more) = Self::parse(&file.display().to_string(), &src)?;
        warnings.extend(more);
        Ok((cfg, warnings))
    }

    pub fn parse(name: &str, src: &str) -> Result<(Config, Vec<String>), ConfigError> {
        let cfg: Config = toml::from_str(src).map_err(|source| ConfigError::Toml {
            path: name.to_string(),
            source,
        })?;
        let warnings = cfg
            .unknown
            .keys()
            .map(|k| format!("{name}: unknown section or key `{k}` (ignored)"))
            .collect();
        Ok((cfg, warnings))
    }

    /// The first rule that applies to `name` and whose program is installed: the config
    /// file's rules first, then the built-in ones.
    /// A site by its id, case-insensitively.
    pub fn site(&self, id: &str) -> Option<&SiteCfg> {
        self.sites
            .iter()
            .find(|s| s.id.eq_ignore_ascii_case(id.trim()))
    }

    /// The `[[archiver]]` blocks as tables, and a sentence for every one that is not.
    ///
    /// A broken block is a warning and not a stop, like every other problem in this file: the
    /// program starts, the startup warnings name the block and the reason, and the shipped
    /// table still answers for the formats it claims.
    pub fn archiver_tools(&self) -> (Vec<fcmd_arc::Tool>, Vec<String>) {
        let mut tools = Vec::new();
        let mut problems = Vec::new();
        for block in &self.archivers {
            match block.tool() {
                Ok(tool) => tools.push(tool),
                Err(reason) => problems.push(reason),
            }
        }
        (tools, problems)
    }

    pub fn decompiler_for(&self, name: &str) -> Option<DecompileRule> {
        self.decompile
            .iter()
            .chain(&self.plugin_decompile)
            .cloned()
            .chain(default_decompile_rules())
            .find(|rule| rule.matches(name) && command_exists(rule.program()))
    }

    /// Every `[[assoc]]` block in force: the configuration's own, then the plugins'.
    pub fn all_assocs(&self) -> impl Iterator<Item = &AssocCfg> {
        self.assocs.iter().chain(&self.plugin_assocs)
    }

    /// The effective configuration as TOML (`fcmd --dump-config`).
    pub fn dump(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_else(|e| format!("# cannot serialise: {e}\n"))
    }

    /// Every setting this configuration holds, as the key `set` takes and the value it is at
    /// (SPEC 07 §2e).
    ///
    /// Generated from what the file itself holds rather than from a list written by hand: a
    /// list beside the struct is wrong the day a field is added, and this cannot be. The
    /// `[[blocks]]` — the highlighting groups, the sort groups, the sites, the column sets —
    /// are not here: each is a list with an editor of its own, and a row saying
    /// `highlight = [table]` would be a row nobody can do anything with.
    pub fn settings(&self) -> Vec<(String, String)> {
        let text = self.dump();
        let Ok(table) = toml::from_str::<toml::Table>(&text) else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        // The top level holds the scalars of no section and the sections themselves; two
        // levels is the whole shape of this file, so two levels is what this walks.
        for (section, value) in &table {
            match value {
                toml::Value::Table(inner) => {
                    for (name, value) in inner {
                        if let Some(text) = scalar(value) {
                            rows.push((format!("{section}.{name}"), text));
                        }
                    }
                }
                other => {
                    if let Some(text) = scalar(other) {
                        rows.push((section.clone(), text));
                    }
                }
            }
        }
        rows.sort();
        rows
    }

    /// Apply a `--set key=value` override. Returns an error message when it does not apply.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "ui.theme" => self.ui.theme = value.to_string(),
            "ui.keymap" => self.ui.keymap = value.to_string(),
            "ui.language" => self.ui.language = value.to_string(),
            "ui.key_bar" => self.ui.key_bar = parse_bool(value)?,
            "ui.command_line" => self.ui.command_line = parse_bool(value)?,
            "ui.command_history" => {
                self.ui.command_history = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("`{value}` is not a number"))?
            }
            "ui.file_history" => {
                self.ui.file_history = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("`{value}` is not a number"))?
            }
            "ui.history_lifetime" => {
                self.ui.history_lifetime = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("`{value}` is not a number"))?
            }
            "ui.status_bar" => self.ui.status_bar = parse_bool(value)?,
            "ui.syntax" => self.ui.syntax = parse_bool(value)?,
            "ui.markdown" => self.ui.markdown = parse_bool(value)?,
            "ui.table" => self.ui.table = parse_bool(value)?,
            "ui.mouse" => self.ui.mouse = parse_bool(value)?,
            // One row at a time is a setting somebody will want; a hundred is a mistake.
            "ui.wheel_lines" => self.ui.wheel_lines = parse_usize(value)?.clamp(1, 20),
            "ui.wheel_lines_viewer" => {
                self.ui.wheel_lines_viewer = parse_usize(value)?.clamp(1, 20)
            }
            "ui.wheel_lines_editor" => {
                self.ui.wheel_lines_editor = parse_usize(value)?.clamp(1, 20)
            }
            "ui.clipboard" => self.ui.clipboard = parse_bool(value)?,
            "ui.menu_bar" => self.ui.menu_bar = parse_bool(value)?,
            "ui.clock" => self.ui.clock = parse_bool(value)?,
            "ui.window_title" => self.ui.window_title = parse_bool(value)?,
            "ui.save_setup_on_exit" => self.ui.save_setup_on_exit = parse_bool(value)?,
            "ui.command_screen" => self.ui.command_screen = parse_bool(value)?,
            "editor.tab_width" => {
                self.editor.tab_width = parse_usize(value)?.clamp(1, 16);
            }
            "editor.tabs" => {
                let value = value.trim();
                if !matches!(value, "keep" | "typed" | "all") {
                    return Err(format!("`{value}` is not keep, typed or all"));
                }
                self.editor.tabs = value.to_string();
            }
            "editor.auto_indent" => self.editor.auto_indent = parse_bool(value)?,
            "editor.show_whitespace" => self.editor.show_whitespace = parse_bool(value)?,
            "editor.line_numbers" => self.editor.line_numbers = parse_bool(value)?,
            "editor.remember" => self.editor.remember = parse_bool(value)?,
            "editor.cursor_after_match" => self.editor.cursor_after_match = parse_bool(value)?,
            "editor.beyond_eol" => self.editor.beyond_eol = parse_bool(value)?,
            "editor.trim_trailing" => self.editor.trim_trailing = parse_bool(value)?,
            // One step at least, or `Ctrl+Z` does nothing; and a ceiling, because every
            // step is kept in memory with the text it removed.
            "editor.undo_depth" => {
                self.editor.undo_depth = parse_usize(value)?.clamp(1, 100_000);
            }
            "editor.external" => self.editor.external = value.trim().to_string(),
            "editor.use_external" => self.editor.use_external = parse_bool(value)?,
            "viewer.external" => self.viewer.external = value.trim().to_string(),
            "viewer.use_external" => self.viewer.use_external = parse_bool(value)?,
            "viewer.key_bar" => self.viewer.key_bar = parse_bool(value)?,
            "viewer.status_line" => self.viewer.status_line = parse_bool(value)?,
            "viewer.scrollbar" => self.viewer.scrollbar = parse_bool(value)?,
            "viewer.remember" => self.viewer.remember = parse_bool(value)?,
            "viewer.wrap" => {
                let value = value.trim();
                if !matches!(value, "off" | "char" | "word") {
                    return Err(format!("`{value}` is not off, char or word"));
                }
                self.viewer.wrap = value.to_string();
            }
            "viewer.tab_width" => {
                self.viewer.tab_width = parse_usize(value)?.clamp(1, 16);
            }
            "viewer.pixels" => {
                let value = value.trim();
                if !matches!(value, "auto" | "kitty" | "iterm" | "sixel" | "off") {
                    return Err(format!("`{value}` is not auto, kitty, iterm, sixel or off"));
                }
                self.viewer.pixels = value.to_string();
            }
            // A cell is a few pixels to a few dozen; 64 leaves room for a display nobody
            // has built yet and still refuses a typing mistake.
            "viewer.cell_width" => self.viewer.cell_width = parse_usize(value)?.min(64) as u16,
            "viewer.cell_height" => self.viewer.cell_height = parse_usize(value)?.min(64) as u16,
            "find.index" => self.find.index = value.trim().to_string(),
            "print.command" => self.print.command = value.trim().to_string(),
            "term.shell" => self.term.shell = value.to_string(),
            "term.scrollback" => self.term.scrollback = parse_usize(value)?,
            "term.subshell" => self.term.subshell = parse_bool(value)?,
            "term.follow_cwd" => self.term.follow_cwd = parse_bool(value)?,
            "panel.view" => self.panel.view = value.to_string(),
            "panel.sort" => self.panel.sort = value.to_string(),
            "panel.sort_chain" => {
                self.panel.sort_chain = value
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            }
            "panel.reverse" => self.panel.reverse = parse_bool(value)?,
            "panel.show_hidden" => self.panel.show_hidden = parse_bool(value)?,
            "panel.dirs_first" => self.panel.dirs_first = parse_bool(value)?,
            "panel.selected_first" => self.panel.selected_first = parse_bool(value)?,
            "panel.natural_sort" => self.panel.natural_sort = parse_bool(value)?,
            "panel.sort_case" => {
                let value = value.trim();
                if !matches!(value, "auto" | "yes" | "no") {
                    return Err(format!("`{value}` is not auto, yes or no"));
                }
                self.panel.sort_case = value.to_string();
            }
            "panel.select_folders" => self.panel.select_folders = parse_bool(value)?,
            "panel.size_one_filesystem" => self.panel.size_one_filesystem = parse_bool(value)?,
            "panel.split" => {
                self.panel.split = value
                    .trim()
                    .parse::<u16>()
                    .map_err(|_| format!("`{value}` is not a number"))?
                    .clamp(10, 90)
            }
            "panel.single_below" => {
                self.panel.single_below = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("`{value}` is not a number"))?
            }
            "panel.height_cut" => {
                self.panel.height_cut = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("`{value}` is not a number"))?
            }
            "panel.quick_search" => {
                self.panel.quick_search = match value {
                    "alt" => QuickSearch::Alt,
                    "plain" => QuickSearch::Plain,
                    "off" => QuickSearch::Off,
                    other => {
                        return Err(format!(
                            "panel.quick_search: expected alt|plain|off, got `{other}`"
                        ))
                    }
                }
            }
            "net.known_hosts" => self.net.known_hosts = value.to_string(),
            "link.accept" => self.link.accept = parse_bool(value)?,
            "link.name" => self.link.name = value.to_string(),
            "link.share" => self.link.share = value.to_string(),
            "link.port" => {
                self.link.port = value
                    .parse()
                    .map_err(|_| format!("link.port: `{value}` is not a port number"))?
            }
            "net.keepalive_secs" => {
                self.net.keepalive_secs = value
                    .parse()
                    .map_err(|_| format!("net.keepalive_secs: `{value}` is not a number"))?
            }
            "net.fetch_limit_mb" => {
                self.net.fetch_limit_mb = value
                    .parse()
                    .map_err(|_| format!("net.fetch_limit_mb: `{value}` is not a number"))?
            }
            "panel.allow_reverse_sort" => self.panel.allow_reverse_sort = parse_bool(value)?,
            "panel.descriptions" => self.panel.descriptions = parse_bool(value)?,
            "panel.description_names" => {
                self.panel.description_names = value
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            }
            "panel.description_utf8" => self.panel.description_utf8 = parse_bool(value)?,
            "panel.column_titles" => self.panel.column_titles = parse_bool(value)?,
            "panel.status_line" => self.panel.status_line = parse_bool(value)?,
            "panel.scrollbar" => self.panel.scrollbar = parse_bool(value)?,
            "panel.free_space" => self.panel.free_space = parse_bool(value)?,
            "panel.auto_refresh" => self.panel.auto_refresh = parse_bool(value)?,
            "panel.mark_openable" => self.panel.mark_openable = parse_bool(value)?,
            "panel.remember_view" => self.panel.remember_view = parse_bool(value)?,
            "general.confirm_exit" => self.general.confirm_exit = parse_bool(value)?,
            "general.confirm_delete" => self.general.confirm_delete = parse_bool(value)?,
            "general.use_trash" => self.general.use_trash = parse_bool(value)?,
            "general.system_copy" => self.general.system_copy = parse_bool(value)?,
            // A list, written as `sort_chain` is: the words with commas between them, and
            // nothing at all for a copy that keeps the bytes and no more.
            "operations.preserve" => {
                let names: Vec<String> = value
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
                if let Some(odd) = names
                    .iter()
                    .find(|name| !PRESERVE_NAMES.contains(&name.as_str()))
                {
                    return Err(format!(
                        "`{odd}` is not one of {}",
                        PRESERVE_NAMES.join(", ")
                    ));
                }
                self.operations.preserve = names;
            }
            "general.update_check" => self.general.update_check = parse_bool(value)?,
            "general.job_queue" => {
                self.general.job_queue = match value {
                    "device" => JobQueue::Device,
                    "one" => JobQueue::One,
                    "off" => JobQueue::Off,
                    other => {
                        return Err(format!(
                            "general.job_queue: expected device|one|off, got `{other}`"
                        ))
                    }
                }
            }
            "general.desktop_open" => self.general.desktop_open = parse_bool(value)?,
            "general.confirm_overwrite" => self.general.confirm_overwrite = parse_bool(value)?,
            // The rest of the sections, so that every row of the settings browser is a row
            // somebody can change (SPEC 07 §2e): the browser is generated from this file, and
            // a key it shows that `set` refuses would be a setting nobody can reach.
            "cmdline.prompt" => self.cmdline.prompt = value.to_string(),
            "cmdline.history_ignore_space" => {
                self.cmdline.history_ignore_space = parse_bool(value)?
            }
            "ai_guard.redact" => self.ai_guard.redact = parse_bool(value)?,
            "ai_guard.local_only" => self.ai_guard.local_only = parse_bool(value)?,
            "arc.max_entries" => self.arc.max_entries = parse_usize(value)?,
            "arc.max_depth" => self.arc.max_depth = parse_usize(value)?,
            "arc.max_total_mb" => self.arc.max_total_mb = parse_u64(value)?,
            "arc.max_ratio" => self.arc.max_ratio = parse_u64(value)?,
            "arc.max_spill_mb" => self.arc.max_spill_mb = parse_u64(value)?,
            "compare.case" => self.compare.case = parse_bool(value)?,
            "compare.size" => self.compare.size = parse_bool(value)?,
            "compare.time" => self.compare.time = parse_bool(value)?,
            "compare.seconds" => self.compare.seconds = parse_u64(value)?,
            "compare.contents" => self.compare.contents = parse_bool(value)?,
            "compare.when_time_differs" => self.compare.when_time_differs = parse_bool(value)?,
            "compare.fragment_kb" => self.compare.fragment_kb = parse_u64(value)?,
            "compare.ignore_eol" => self.compare.ignore_eol = parse_bool(value)?,
            "compare.selected_only" => self.compare.selected_only = parse_bool(value)?,
            "compare.stop_on_first" => self.compare.stop_on_first = parse_bool(value)?,
            "compare.newer_only" => self.compare.newer_only = parse_bool(value)?,
            "compare.subdirs" => self.compare.subdirs = parse_bool(value)?,
            "compare.depth" => self.compare.depth = parse_u64(value)?,
            "drives.show_type" => self.drives.show_type = parse_bool(value)?,
            "drives.show_device" => self.drives.show_device = parse_bool(value)?,
            "drives.show_label" => self.drives.show_label = parse_bool(value)?,
            "drives.show_fs" => self.drives.show_fs = parse_bool(value)?,
            "drives.show_size" => self.drives.show_size = parse_bool(value)?,
            "drives.show_removable" => self.drives.show_removable = parse_bool(value)?,
            "drives.show_panels" => self.drives.show_panels = parse_bool(value)?,
            "drives.show_optical" => self.drives.show_optical = parse_bool(value)?,
            "drives.show_network" => self.drives.show_network = parse_bool(value)?,
            "drives.panels.netbox" => self.drives.panels.netbox = parse_bool(value)?,
            "drives.panels.processes" => self.drives.panels.processes = parse_bool(value)?,
            "drives.panels.sockets" => self.drives.panels.sockets = parse_bool(value)?,
            "drives.panels.programs" => self.drives.panels.programs = parse_bool(value)?,
            "drives.panels.services" => self.drives.panels.services = parse_bool(value)?,
            "drives.panels.startup" => self.drives.panels.startup = parse_bool(value)?,
            "drives.panels.tools" => self.drives.panels.tools = parse_bool(value)?,
            "drives.panels.temp" => self.drives.panels.temp = parse_bool(value)?,
            "drives.panels.trash" => self.drives.panels.trash = parse_bool(value)?,
            other => return Err(format!("unknown setting `{other}`")),
        }
        Ok(())
    }
}

fn parse_u64(v: &str) -> Result<u64, String> {
    v.trim()
        .parse()
        .map_err(|_| format!("expected a whole number, got `{}`", v.trim()))
}

fn parse_usize(v: &str) -> Result<usize, String> {
    v.trim()
        .parse()
        .map_err(|_| format!("expected a whole number, got `{}`", v.trim()))
}

/// A setting's value as `set` would take it back: a string without its quotes, because that
/// is what one types, and everything else as the file writes it.
fn scalar(value: &toml::Value) -> Option<String> {
    match value {
        toml::Value::String(text) => Some(text.clone()),
        toml::Value::Integer(n) => Some(n.to_string()),
        toml::Value::Float(f) => Some(f.to_string()),
        toml::Value::Boolean(b) => Some(b.to_string()),
        toml::Value::Datetime(d) => Some(d.to_string()),
        toml::Value::Array(_) | toml::Value::Table(_) => None,
    }
}

fn parse_bool(v: &str) -> Result<bool, String> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Ok(true),
        "false" | "no" | "off" | "0" => Ok(false),
        other => Err(format!("expected a boolean, got `{other}`")),
    }
}

#[cfg(test)]
mod config_dir_tests {
    use super::*;
    use std::ffi::OsString;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    #[cfg(all(unix, not(target_os = "macos")))]
    fn xdg_wins_when_it_is_absolute_and_home_dot_config_otherwise() {
        let e = [("HOME", "/home/u"), ("XDG_CONFIG_HOME", "/cfg")];
        assert_eq!(config_dir(env(&e)), Some(PathBuf::from("/cfg")));
        let e = [("HOME", "/home/u"), ("XDG_CONFIG_HOME", "relative")];
        assert_eq!(config_dir(env(&e)), Some(PathBuf::from("/home/u/.config")));
        assert_eq!(config_dir(env(&[])), None);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn macos_uses_application_support() {
        let e = [("HOME", "/Users/u"), ("XDG_CONFIG_HOME", "/cfg")];
        assert_eq!(
            config_dir(env(&e)),
            Some(PathBuf::from("/Users/u/Library/Application Support"))
        );
    }

    #[test]
    #[cfg(windows)]
    fn windows_uses_appdata() {
        let e = [("APPDATA", r"C:\Users\u\AppData\Roaming")];
        assert_eq!(
            config_dir(env(&e)),
            Some(PathBuf::from(r"C:\Users\u\AppData\Roaming"))
        );
        assert_eq!(config_dir(env(&[])), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `[[filter]]` block reads the way a `[[highlight]]` one does, and turns into the one
    /// line the filter bar takes — the date field spelled into `age:` only when it is not the
    /// write time, which is what `age:` means on its own.
    #[test]
    fn a_named_filter_is_a_line_of_the_filter_grammar() {
        let cfg: Config = toml::from_str(
            r#"
[[filter]]
name = "Old logs"
mask = "*.log"
size = "1M-"
age = ">=30"

[[filter]]
name = "New folders"
kind = "dir"
age = "<=1"
date_field = "create"
attrs = "-h"
"#,
        )
        .expect("it reads");
        assert_eq!(cfg.filters.len(), 2);
        assert_eq!(cfg.filters[0].line(), "*.log size:1M- age:>=30");
        assert_eq!(cfg.filters[1].line(), "age:create:<=1 attr:-h kind:dir");
        // And back out, for Save setup.
        let written = toml::to_string(&cfg).expect("it writes");
        assert!(written.contains("[[filter]]"), "{written}");
    }

    /// A `[[sync]]` block is read with the dialog's own defaults for what it leaves out, and
    /// written back with its four boxes spelled out and its empty rows left out.
    #[test]
    fn a_saved_synchronisation_is_a_block_of_the_file() {
        let (cfg, warnings) = Config::parse(
            "test",
            r#"
[[sync]]
name = "Evening backup"
left = "~/work"
right = "/media/stick/work"
delete_extra = true
filter = "*.rs,*.md"
report = "~/backup.txt"

[[sync]]
name = "Photos"
left = "/photos"
right = "/nas/photos"
recursive = false
both_ways = true
"#,
        )
        .expect("it reads");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(cfg.syncs.len(), 2);
        let backup = &cfg.syncs[0];
        assert_eq!(backup.name, "Evening backup");
        assert!(backup.recursive, "left out, so as the dialog starts");
        assert!(backup.delete_extra && !backup.both_ways && !backup.by_content);
        assert_eq!(backup.report, "~/backup.txt");
        assert!(!cfg.syncs[1].recursive && cfg.syncs[1].both_ways);

        // And back out, for Save setup: the same two blocks, read again.
        let written = cfg.dump();
        assert!(written.contains("[[sync]]"), "{written}");
        assert!(written.contains("by_content = false"), "{written}");
        assert!(
            !written.contains("report = \"\""),
            "an empty row is not written: {written}"
        );
        let (again, _) = Config::parse("test", &written).expect("it reads back");
        assert_eq!(again.syncs, cfg.syncs);
        // A file with none has no block, not an empty list.
        assert!(!Config::default().dump().contains("sync"));
    }

    /// The settings browser is generated from the file, so every row it shows has to be a row
    /// `set` can take back — otherwise the browser would offer a setting nobody can change.
    #[test]
    fn every_setting_in_the_file_can_be_set_by_its_own_name() {
        let cfg = Config::default();
        let rows = cfg.settings();
        assert!(rows.len() > 40, "only {} settings?", rows.len());
        let mut refused = Vec::new();
        for (key, value) in &rows {
            let mut copy = Config::default();
            if let Err(e) = copy.set(key, value) {
                refused.push(format!("{key} = {value}: {e}"));
                continue;
            }
            assert_eq!(
                copy,
                Config::default(),
                "setting `{key}` to the value it already had changed something else"
            );
        }
        assert!(refused.is_empty(), "{refused:#?}");
    }

    #[test]
    fn the_undo_depth_is_generous_by_default_and_kept_within_reason() {
        let mut cfg = Config::default();
        assert_eq!(cfg.editor.undo_depth, 1000);
        assert!(cfg
            .settings()
            .iter()
            .any(|(key, value)| key == "editor.undo_depth" && value == "1000"));
        cfg.set("editor.undo_depth", "50").unwrap();
        assert_eq!(cfg.editor.undo_depth, 50);
        cfg.set("editor.undo_depth", "0").unwrap();
        assert_eq!(cfg.editor.undo_depth, 1, "no undo at all is not a depth");
        cfg.set("editor.undo_depth", "99999999").unwrap();
        assert_eq!(cfg.editor.undo_depth, 100_000);
        assert!(cfg.set("editor.undo_depth", "many").is_err());
        // And from the file.
        let cfg: Config = toml::from_str("[editor]\nundo_depth = 20\n").unwrap();
        assert_eq!(cfg.editor.undo_depth, 20);
    }

    #[test]
    fn the_case_of_a_sort_is_auto_until_somebody_says_otherwise() {
        let mut cfg = Config::default();
        assert_eq!(cfg.panel.sort_case, "auto");
        // `auto` is the platform's own habit, which is what the sort did before the setting.
        assert_eq!(
            cfg.panel.sort_case_sensitive(),
            cfg!(not(any(windows, target_os = "macos")))
        );
        cfg.set("panel.sort_case", "yes").expect("yes is a value");
        assert!(cfg.panel.sort_case_sensitive());
        cfg.set("panel.sort_case", " no ").expect("no is a value");
        assert!(!cfg.panel.sort_case_sensitive());
        assert_eq!(cfg.panel.sort_case, "no", "stored without the spaces");
        // A word it does not know is refused, and what was there stays.
        let refused = cfg.set("panel.sort_case", "sometimes");
        assert!(refused.is_err(), "{refused:?}");
        assert_eq!(cfg.panel.sort_case, "no");
        // From the file, and back into it for Save setup.
        let (read, warnings) =
            Config::parse("fcmd.toml", "[panel]\nsort_case = \"yes\"\n").expect("it reads");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(read.panel.sort_case_sensitive());
        assert!(
            read.dump().contains("sort_case = \"yes\""),
            "{}",
            read.dump()
        );
        // And a file written by hand with something else sorts as it always did.
        let (odd, _) =
            Config::parse("fcmd.toml", "[panel]\nsort_case = \"maybe\"\n").expect("it reads");
        assert_eq!(
            odd.panel.sort_case_sensitive(),
            Config::default().panel.sort_case_sensitive()
        );
    }

    #[test]
    fn a_copy_keeps_times_permissions_and_extended_attributes_unless_the_list_says_less() {
        let mut cfg = Config::default();
        for what in PRESERVE_NAMES {
            assert!(cfg.operations.keeps(what), "{what} is kept by default");
        }
        // From the file: the list is the whole answer, so what it leaves out is not kept.
        let (read, warnings) = Config::parse(
            "fcmd.toml",
            "[operations]\npreserve = [\"mtime\", \"mode\"]\n",
        )
        .expect("it reads");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(read.operations.keeps("mtime") && read.operations.keeps("mode"));
        assert!(!read.operations.keeps("xattrs"));
        // And back out for Save setup.
        let written = read.dump();
        let (again, _) = Config::parse("fcmd.toml", &written).expect("it reads back");
        assert_eq!(again.operations, read.operations, "{written}");

        // By name, the way `--set` and the settings list write it.
        cfg.set("operations.preserve", "xattrs, mtime")
            .expect("two words");
        assert!(cfg.operations.keeps("xattrs") && cfg.operations.keeps("mtime"));
        assert!(!cfg.operations.keeps("mode"));
        cfg.set("operations.preserve", "")
            .expect("nothing is an answer");
        assert!(PRESERVE_NAMES
            .iter()
            .all(|what| !cfg.operations.keeps(what)));
        // A word it does not know is refused whole, and what was there stays.
        cfg.set("operations.preserve", "mode").expect("one word");
        let refused = cfg.set("operations.preserve", "mode, owner");
        assert!(refused.is_err(), "{refused:?}");
        assert_eq!(cfg.operations.preserve, ["mode"]);
    }

    #[test]
    fn defaults_are_the_documented_ones() {
        let c = Config::default();
        assert_eq!(c.ui.theme, "commander");
        assert_eq!(c.ui.keymap, "far");
        assert_eq!(c.panel.view, "full");
        assert!(c.panel.dirs_first);
        // No connection the user did not ask for: the release check waits to be turned on.
        assert!(!c.general.update_check);
        // Asking about an overwrite is on by default, which is the one of the confirmations
        // that costs data when it is wrong.
        assert!(c.general.confirm_overwrite);
        assert_eq!(c.panel.quick_search, QuickSearch::Alt);
        // The viewer opens with the chrome it has always had and no scrollbar, as FAR does.
        assert!(c.viewer.status_line && c.viewer.key_bar);
        assert!(!c.viewer.scrollbar);
        assert_eq!(c.viewer.wrap_kind(), "off");
    }

    #[test]
    fn the_viewers_tab_width_default_is_the_one_the_viewer_itself_uses() {
        // The number is written in both crates — this one does not depend on the viewer — so
        // the two are compared here rather than left to drift.
        assert_eq!(ViewCfg::default().tab_width, 8);
    }

    #[test]
    fn a_wrap_nobody_recognises_means_no_wrap_rather_than_a_guess() {
        let mut cfg = ViewCfg {
            wrap: "sideways".into(),
            ..ViewCfg::default()
        };
        assert_eq!(cfg.wrap_kind(), "off");
        cfg.wrap = "word".into();
        assert_eq!(cfg.wrap_kind(), "word");
        // `on` and `true` are what somebody types for a box that is now three choices.
        cfg.wrap = "on".into();
        assert_eq!(cfg.wrap_kind(), "char");

        // And the setter refuses what the dialog would never send.
        let mut whole = Config::default();
        assert!(whole.set("viewer.wrap", "sideways").is_err());
        assert!(whole.set("viewer.wrap", "word").is_ok());
        assert_eq!(whole.viewer.wrap, "word");
        assert!(whole.set("viewer.tab_width", "4").is_ok());
        assert_eq!(whole.viewer.tab_width, 4);
        // How pictures are drawn: five words and nothing else.
        assert_eq!(whole.viewer.pixels_kind(), "auto");
        assert!(whole.set("viewer.pixels", "bitmap").is_err());
        for word in ["kitty", "iterm", "sixel", "off", "auto"] {
            assert!(whole.set("viewer.pixels", word).is_ok());
            assert_eq!(whole.viewer.pixels_kind(), word);
        }
        // A file written by hand with a word nobody knows is half blocks, not a guess.
        whole.viewer.pixels = "sixels".into();
        assert_eq!(whole.viewer.pixels_kind(), "off");
        // A cell's size counts only when both halves are given.
        assert_eq!(whole.viewer.cell_pixels(), None);
        assert!(whole.set("viewer.cell_width", "10").is_ok());
        assert_eq!(whole.viewer.cell_pixels(), None);
        assert!(whole.set("viewer.cell_height", "20").is_ok());
        assert_eq!(whole.viewer.cell_pixels(), Some((10, 20)));
        assert!(whole.set("viewer.cell_height", "tall").is_err());
    }

    #[test]
    fn partial_config_keeps_the_other_defaults() {
        let (c, warnings) = Config::parse(
            "t.toml",
            r#"
            [ui]
            theme = "matrix"
            [panel]
            show_hidden = true
            "#,
        )
        .unwrap();
        assert_eq!(c.ui.theme, "matrix");
        assert_eq!(c.ui.keymap, "far");
        assert!(c.panel.show_hidden);
        assert!(c.panel.dirs_first);
        assert!(warnings.is_empty());
    }

    #[test]
    fn unknown_sections_warn_but_load() {
        let (c, warnings) = Config::parse(
            "t.toml",
            r#"
            [ui]
            theme = "tron"
            [from_the_future]
            holograms = true
            "#,
        )
        .unwrap();
        assert_eq!(c.ui.theme, "tron");
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("from_the_future"), "{:?}", warnings);
    }

    #[test]
    fn broken_toml_is_an_error_naming_the_file() {
        let err = Config::parse("broken.toml", "[ui\ntheme =").unwrap_err();
        assert!(err.to_string().starts_with("broken.toml:"), "{err}");
    }

    #[test]
    fn the_state_file_survives_a_round_trip_and_a_broken_file_is_not_fatal() {
        let dir = std::env::temp_dir().join(format!("fcmd-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let paths = Paths::discover(Some(&dir.join("fcmd.toml")), None);
        let (state, problem) = State::load(&paths);
        assert!(problem.is_none(), "a missing state file is the first run");
        assert!(state.command_history.is_empty());

        let state = State {
            command_history: vec!["make".into(), "cargo test".into()],
            folder_history: vec!["/tmp".into()],
            file_history: vec!["/home/mb/notes.txt".into()],
            left: "/home".into(),
            right: "/tmp".into(),
            left_tabs: vec![
                TabState {
                    path: "/home".into(),
                    name: String::new(),
                    locked: false,
                },
                TabState {
                    path: "/etc".into(),
                    name: "config".into(),
                    locked: true,
                },
            ],
            right_tabs: Vec::new(),
            left_tab: 0,
            right_tab: 0,
            bookmarks: vec![Bookmark {
                path: "/usr/share".into(),
                name: "shared".into(),
                digit: Some(3),
            }],
            // Where a file was left travels too: a `F3` on it opens there.
            seen: vec![SeenCfg {
                path: "/home/mb/notes.txt".into(),
                top: 2048,
                codepage: "KOI8-R".into(),
                mode: "h".into(),
                wrap: "word".into(),
                bookmarks: vec![SeenMark { slot: 3, at: 512 }],
                syntax: "Rust".into(),
                edit: Some(EditPlace {
                    line: 120,
                    col: 7,
                    top: 100,
                }),
            }],
            // A dialog field's own history, and what the histories say about themselves,
            // travel with their lines.
            field_history: vec![FieldHistory {
                key: "find.mask".into(),
                lines: vec!["*.rs".into()],
            }],
            drive_dirs: vec!["/mnt/d/src".into()],
            folder_views: vec![FolderView {
                path: "/photos".into(),
                view: "brief".into(),
                sort: "mtime".into(),
                reverse: true,
            }],
            history_marks: vec![HistoryMark {
                kind: "commands".into(),
                text: "make".into(),
                when: 1_700_000_000,
                locked: true,
            }],
            // The tree cache travels with the rest: a tree that opens filled is the whole
            // point of writing it down.
            tree: vec![TreeDir {
                path: "/home".into(),
                dirs: vec!["/home/mb".into()],
            }],
            // And the last multi-rename, so its undo outlives the session that did it.
            last_rename: Some(RenameJournal {
                dir: "/home/mb/photos".into(),
                renamed: vec![RenamedFile {
                    from: "IMG_0001.jpg".into(),
                    to: "holiday_1.jpg".into(),
                }],
            }),
            update_checked: 20_000,
            update_offered: "v0.32.0".into(),
            // A search kept under a name, with the folder it was kept for.
            searches: vec![SavedSearch {
                name: "big logs".into(),
                mask: "*.log".into(),
                size: "100M".into(),
                scope: "tree".into(),
                roots: vec!["/var/log".into()],
                ..SavedSearch::default()
            }],
            // And where the panels keep going, with how often and when last.
            visits: vec![FolderVisit {
                path: "/home/mb/src".into(),
                count: 12,
                last: 1_800_000_000,
            }],
        };
        state.save(&paths).unwrap();
        let (back, problem) = State::load(&paths);
        assert!(problem.is_none());
        assert_eq!(back, state);

        // A file from a version that had no tabs: the row is simply empty.
        std::fs::write(&paths.state_file, "left = \"/srv\"\nright = \"/tmp\"\n").unwrap();
        let (back, problem) = State::load(&paths);
        assert!(problem.is_none(), "{problem:?}");
        assert_eq!(back.left, "/srv");
        assert!(back.left_tabs.is_empty());

        std::fs::write(&paths.state_file, "this is not toml {{{").unwrap();
        let (back, problem) = State::load(&paths);
        assert_eq!(
            back,
            State::default(),
            "a broken file falls back to nothing"
        );
        assert!(problem.unwrap().contains("fcmd-state.toml"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_association_matches_an_extension_or_a_whole_name() {
        let md = AssocCfg {
            mask: "*.MD".into(),
            open: "glow {file}".into(),
            ..AssocCfg::default()
        };
        assert!(
            md.matches("README.md"),
            "the case of the mask does not matter"
        );
        assert!(md.matches("NOTES.MD"));
        assert!(!md.matches("md"), "an extension is not a whole name");
        assert!(!md.matches("readme.markdown"));

        let make = AssocCfg {
            mask: "Makefile".into(),
            ..AssocCfg::default()
        };
        assert!(make.matches("makefile"));
        assert!(!make.matches("Makefile.in"));

        // An empty mask matches nothing rather than everything: a block somebody half wrote
        // should do nothing at all.
        assert!(!AssocCfg::default().matches("anything.txt"));

        // A dotfile is a name, not an extension: `.md` is called `.md`, and `*.md` is about
        // files whose *names* end in `.md`.
        assert!(!md.matches(".md"));
        let dotfile = AssocCfg {
            mask: ".gitignore".into(),
            ..AssocCfg::default()
        };
        assert!(dotfile.matches(".gitignore"));
    }

    #[test]
    fn an_association_goes_by_its_name_in_the_list_and_by_its_mask_without_one() {
        let mut a = AssocCfg {
            mask: "*.md".into(),
            ..AssocCfg::default()
        };
        assert_eq!(a.label(), "*.md");
        a.name = "Markdown, laid out".into();
        assert_eq!(a.label(), "Markdown, laid out");
    }

    #[test]
    fn association_blocks_survive_a_round_trip_through_the_config_file() {
        let mut c = Config::default();
        c.assocs.push(AssocCfg {
            mask: "*.md".into(),
            name: "Markdown".into(),
            open: "glow {file}".into(),
            ..AssocCfg::default()
        });
        let back: Config = toml::from_str(&c.dump()).expect("what we wrote, we can read");
        assert_eq!(back.assocs, c.assocs);
        assert!(back.general.desktop_open, "and the default came back too");
    }

    #[test]
    fn dump_round_trips() {
        let mut c = Config::default();
        c.ui.theme = "blade".into();
        c.panel.show_hidden = true;
        // What the session editor stores has to survive `Save setup` as well.
        c.sites.push(SiteCfg {
            id: "jump".into(),
            host: "jump.example.net".into(),
            port: Some(2222),
            auth: Some("key:~/.ssh/id_ed25519".into()),
            ..Default::default()
        });
        let (again, warnings) = Config::parse("dump.toml", &c.dump()).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(again.ui.theme, "blade");
        assert!(again.panel.show_hidden);
        assert_eq!(again.sites.len(), 1);
        assert_eq!(again.sites[0].host, "jump.example.net");
        assert_eq!(again.sites[0].port, Some(2222));
        assert_eq!(again.sites[0].scheme, "sftp");
    }

    #[test]
    fn cli_overrides_are_validated() {
        let mut c = Config::default();
        c.set("ui.theme", "matrix").unwrap();
        c.set("panel.show_hidden", "yes").unwrap();
        assert_eq!(c.ui.theme, "matrix");
        assert!(c.panel.show_hidden);
        assert!(c.set("panel.show_hidden", "maybe").is_err());
        assert!(c.set("ui.colour_of_magic", "octarine").is_err());
    }

    #[test]
    fn an_explicit_config_file_wins_and_state_sits_beside_it() {
        let p = Paths::discover(Some(Path::new("/tmp/scconf/fcmd.toml")), None);
        assert_eq!(p.config_file, PathBuf::from("/tmp/scconf/fcmd.toml"));
        assert_eq!(p.state_file, PathBuf::from("/tmp/scconf/fcmd-state.toml"));
        assert!(!p.portable);
    }

    #[test]
    fn an_explicit_plugins_dir_wins() {
        let p = Paths::discover(None, Some(Path::new("/opt/sc/plugins")));
        assert_eq!(p.plugins_dir, PathBuf::from("/opt/sc/plugins"));
    }

    #[test]
    fn discovery_produces_one_file_and_no_directory_of_our_own() {
        let p = Paths::discover(None, None);
        assert_eq!(
            p.config_file.file_name().unwrap(),
            std::ffi::OsStr::new("fcmd.toml")
        );
        // `~/.config/fcmd.toml`, not `~/.config/sc/config.toml`: nothing to create, nothing to
        // leave behind but one file.
        let parent = p.config_file.parent().unwrap();
        assert_ne!(parent.file_name(), Some(std::ffi::OsStr::new("fcmd")));
        assert!(p.describe().contains("plugins"));
    }

    // ── [[archiver]] ──────────────────────────────────────────────────────────────────────

    /// A table somebody might really write: MultiArc's key names at the top, the grammar in
    /// its own table.
    const UNACE: &str = r#"
[[archiver]]
name = "unace"
extensions = ["ACE", ".c00"]
magic = "2A 2A 41 43 45 2A 2A"
magic_at = 7
List = "v -y %A"
Extract = "x -y %A @%L"
Test = "t -y %A"

[archiver.listing]
start = "^Date    Time"
end = "^listed:"
skip = ["Warning"]
rows = ['^(?<mDay>\d{2})\.(?<mMonth>\d{2})\.(?<mYear>\d{2,4})\s+(?<size>\d+)\s+(?<name>\S.*)$']
dir_attr = "D"
"#;

    #[test]
    fn an_archiver_block_becomes_a_table() {
        let (cfg, warnings) = Config::parse("test", UNACE).expect("it parses");
        assert!(warnings.is_empty(), "{warnings:?}");
        let (tools, problems) = cfg.archiver_tools();
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(tools.len(), 1);
        let tool = &tools[0];
        assert_eq!(tool.name, "unace");
        // No `program`, so the name is the program.
        assert_eq!(tool.program, "unace");
        // Lowercased, and the dot somebody wrote is not part of an extension.
        assert_eq!(tool.extensions, ["ace", "c00"]);
        let magic = tool.magic.as_ref().expect("a magic");
        assert_eq!(magic.bytes, b"**ACE**");
        assert_eq!(magic.at, Some(7));
        assert!(tool.can(fcmd_arc::Op::List));
        assert!(tool.can(fcmd_arc::Op::Extract));
        assert!(tool.can(fcmd_arc::Op::Test));
        assert!(!tool.can(fcmd_arc::Op::Add));
        assert_eq!(tool.listing.dir_attr, Some('D'));
        assert_eq!(tool.listing.skip.len(), 1);
        // And the grammar really reads a row, so the block is not merely well-formed.
        let reader = tool.listing.reader().expect("it compiles");
        let rows = reader.read("Date    Time\n04.11.26  1234  docs/readme.txt\nlisted: 1 file\n");
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].name, "docs/readme.txt");
        assert_eq!(rows[0].size, Some(1234));
    }

    /// Every way of getting one wrong, and what each one says. A wrong block is refused whole,
    /// with its name and the reason, rather than installed half-working.
    #[test]
    fn a_wrong_archiver_block_is_refused_with_its_name_and_the_reason() {
        let base = |extra: &str, listing: &str| {
            format!(
                "[[archiver]]\nname = \"broken\"\nextensions = [\"brk\"]\n{extra}\n\
                 [archiver.listing]\n{listing}\n"
            )
        };
        let good_rows = r#"rows = ['^(?<name>\S+)$']"#;
        let cases: [(String, &str); 9] = [
            (base("", good_rows), "no `List`"),
            (
                base("List = \"l %A\"\nAdd = \"a %A @%L\"", good_rows),
                "only reads",
            ),
            (
                base("List = \"l %A\"\nDelete = \"d %A\"", good_rows),
                "only reads",
            ),
            (
                base("List = \"l %A\"\nListt = \"l %A\"", good_rows),
                "`Listt`",
            ),
            (base("List = \"l {%A\"", good_rows), "never closed"),
            (base("List = \"l %A\"", ""), "`listing.rows` is empty"),
            (
                base("List = \"l %A\"", r#"rows = ['^(?<size>\d+)$']"#),
                "no (?<name>",
            ),
            (base("List = \"l %A\"\nmagic = \"5Z\"", good_rows), "`5Z`"),
            (
                base(
                    "List = \"l %A\"",
                    &format!("{good_rows}\ndir_attr = \"DIR\""),
                ),
                "one letter",
            ),
        ];
        for (src, says) in cases {
            let (cfg, _) = Config::parse("test", &src).expect("the TOML itself is fine");
            let (tools, problems) = cfg.archiver_tools();
            assert!(tools.is_empty(), "{src}\n— was accepted");
            assert_eq!(problems.len(), 1, "{src}\n— {problems:?}");
            assert!(
                problems[0].contains("`broken`"),
                "the block is named: {}",
                problems[0]
            );
            assert!(problems[0].contains(says), "{src}\n— {}", problems[0]);
        }
    }

    #[test]
    fn an_archiver_that_could_never_be_handed_a_file_is_refused() {
        let src = "[[archiver]]\nname = \"nothing\"\nList = \"l %A\"\n\
                   [archiver.listing]\nrows = ['^(?<name>\\S+)$']\n";
        let (cfg, _) = Config::parse("test", src).expect("it parses");
        let (_, problems) = cfg.archiver_tools();
        assert!(
            problems[0].contains("neither `extensions` nor `magic`"),
            "{problems:?}"
        );
        // And `magic_only` with no magic claims nothing either.
        let src = "[[archiver]]\nname = \"blind\"\nmagic_only = true\nextensions = [\"x\"]\n\
                   List = \"l %A\"\n[archiver.listing]\nrows = ['^(?<name>\\S+)$']\n";
        let (cfg, _) = Config::parse("test", src).expect("it parses");
        let (_, problems) = cfg.archiver_tools();
        assert!(problems[0].contains("`magic_only`"), "{problems:?}");
    }

    #[test]
    fn one_wrong_block_does_not_take_the_good_ones_with_it() {
        let src = format!(
            "{UNACE}\n[[archiver]]\nname = \"broken\"\nextensions = [\"brk\"]\n\
             [archiver.listing]\nrows = ['^(?<name>\\S+)$']\n"
        );
        let (cfg, _) = Config::parse("test", &src).expect("it parses");
        let (tools, problems) = cfg.archiver_tools();
        assert_eq!(tools.len(), 1, "the good one survives");
        assert_eq!(tools[0].name, "unace");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("`broken`"));
    }

    #[test]
    fn a_configuration_with_no_archiver_blocks_is_unchanged_by_them() {
        let (cfg, _) = Config::parse("test", "").expect("it parses");
        assert!(cfg.archivers.is_empty());
        let (tools, problems) = cfg.archiver_tools();
        assert!(tools.is_empty() && problems.is_empty());
        // And the dump does not grow an empty `archiver = []` for everybody.
        assert!(!cfg.dump().contains("archiver"), "{}", cfg.dump());
    }

    #[test]
    fn decompile_masks_match_extensions_and_names() {
        let rule = DecompileRule {
            name: "javap".into(),
            mask: "*.CLASS".into(),
            cmd: "javap -c {file}".into(),
        };
        assert!(rule.matches("Main.class"));
        assert!(rule.matches("main.CLASS"));
        assert!(!rule.matches("main.classx"));
        assert!(!rule.matches("classfile"));
        assert_eq!(rule.program(), "javap");

        let exact = DecompileRule {
            name: "x".into(),
            mask: "a.out".into(),
            cmd: "objdump -d {file}".into(),
        };
        assert!(exact.matches("a.out"));
        assert!(!exact.matches("b.out"));
    }

    #[test]
    fn a_configured_rule_wins_over_the_builtin_one() {
        let (cfg, warnings) = Config::parse(
            "fcmd.toml",
            r#"
            [[decompile]]
            name = "my tool"
            match = "*.class"
            cmd = "sh -c true {file}"
            "#,
        )
        .unwrap();
        assert!(warnings.is_empty());
        assert_eq!(cfg.decompile.len(), 1);
        // `sh` exists on any unix runner; on Windows this falls through to the built-ins.
        if command_exists("sh") {
            assert_eq!(cfg.decompiler_for("A.class").unwrap().name, "my tool");
        }
        assert!(cfg.decompiler_for("whatever.unknown").is_none());
    }

    #[test]
    fn command_existence_is_checked_before_a_tool_is_offered() {
        assert!(command_exists("cargo") || command_exists("rustc"));
        assert!(!command_exists("definitely-not-a-real-program-42"));
        assert!(!command_exists(""));
    }

    #[test]
    fn themes_and_keymaps_come_from_the_config_file() {
        let (cfg, warnings) = Config::parse(
            "fcmd.toml",
            r##"
            [ui]
            theme = "mine"

            [[theme]]
            id = "mine"
            inherit = "matrix"
            [theme.colors]
            "selected.fg" = "#ff00ff"

            [[keymap]]
            name = "mine"
            inherit = "far"
            [[keymap.bind]]
            keys = ["F4"]
            cmd = "file.view"
            "##,
        )
        .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(cfg.themes.len(), 1);
        assert_eq!(cfg.keymaps.len(), 1);
        assert_eq!(cfg.themes[0]["id"].as_str(), Some("mine"));
        assert_eq!(cfg.keymaps[0]["name"].as_str(), Some("mine"));
    }
}

/// What survives between sessions and is not configuration: the histories, and where the
/// panels were. A missing file is the normal first run; a broken one is reported and ignored,
/// because losing a history is never a reason to refuse to start.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// Oldest first, as the command line walks it.
    #[serde(default)]
    pub command_history: Vec<String>,
    /// Where each panel had been, oldest first.
    #[serde(default)]
    pub folder_history: Vec<String>,
    /// The files that were read or edited, newest first (`Alt+F11`).
    #[serde(default)]
    pub file_history: Vec<String>,
    #[serde(default)]
    pub left: String,
    #[serde(default)]
    pub right: String,
    /// The tabs each side had, in the order they were drawn, and which of them was on
    /// screen. Empty is a session that ran before tabs existed, or one that never opened a
    /// second tab: one tab is then built from `left` / `right` above, which is why those two
    /// are still written.
    #[serde(default)]
    pub left_tabs: Vec<TabState>,
    #[serde(default)]
    pub right_tabs: Vec<TabState>,
    #[serde(default)]
    pub left_tab: usize,
    #[serde(default)]
    pub right_tab: usize,
    /// The folders kept to hand (SPEC 02 §11). They live here rather than in `fcmd.toml`
    /// because a key sets them: a shortcut that waited for *Save setup* and vanished without
    /// it would be a bug, not a setting.
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    /// Where each file was left: the viewer's position, code page, mode and bookmarks,
    /// newest first and capped (SPEC 05 §1.12).
    #[serde(default)]
    pub seen: Vec<SeenCfg>,
    /// What has been typed into the dialogs' own fields, newest first, one row per field.
    #[serde(default)]
    pub field_history: Vec<FieldHistory>,
    /// The view and the sort each folder was given, with `panel.remember_view` on.
    #[serde(default)]
    pub folder_views: Vec<FolderView>,
    /// The folders the panels were last in, newest first: each drive's current directory.
    #[serde(default)]
    pub drive_dirs: Vec<String>,
    /// What each history line has to say for itself: when it was last used, and whether it
    /// is pinned. The lines themselves are in the three lists above; this is the table
    /// beside them, and a line with no row here is simply one nobody has pinned and nobody
    /// has used since this was written.
    #[serde(default)]
    pub history_marks: Vec<HistoryMark>,
    /// What the tree has read: one row per directory, with the subdirectories it held
    /// (SPEC 02 §7). It is a cache and nothing else — a row that is out of date costs a
    /// re-read — so it is written last and read first, and a missing one is simply a tree
    /// that opens empty and fills as it is walked.
    #[serde(default)]
    pub tree: Vec<TreeDir>,
    /// The last multi-rename, so *Undo the last multi-rename* still works after a restart
    /// (SPEC 03 §8's journal). One plan, not a history: undoing reaches back one step, which
    /// is the step somebody who has just looked at a folder of wrong names wants back.
    #[serde(default)]
    pub last_rename: Option<RenameJournal>,
    /// The day (days since 1970, UTC) `general.update_check` last asked for the latest
    /// release, so it asks once a day however often the program is started.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub update_checked: u64,
    /// The release the daily check last offered. It is offered once: *Later* means later,
    /// and the next tag is the next offer. *Check for updates* in the menu shows it anyway.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub update_offered: String,
    /// The searches kept under a name (SPEC 06 §1c). Here beside the folder shortcuts and
    /// for the same reason: a key in the find dialog keeps one, and what a key keeps must
    /// not wait for *Save setup* to survive.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub searches: Vec<SavedSearch>,
    /// Every folder a panel went to, with how often and when last: what the list of
    /// frequent folders is ranked from (SPEC 02 §11b). Capped by the program, best first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visits: Vec<FolderVisit>,
}

/// One folder of the frequent-folders list, as the state file holds it.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderVisit {
    pub path: String,
    /// How many times a panel went there.
    #[serde(default)]
    pub count: u32,
    /// When it last did, in seconds since the epoch.
    #[serde(default)]
    pub last: i64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// One search of the find dialog, kept under a name: every row of the dialog, and the folders
/// it started from when it was kept — which is what lets it be opened as a panel from
/// anywhere and still mean the same files.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedSearch {
    pub name: String,
    pub mask: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default)]
    pub whole_words: bool,
    #[serde(default)]
    pub hex: bool,
    #[serde(default)]
    pub not_containing: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub size: String,
    /// How long ago the file was last written, in days: `7`, `>=30`, `7-30`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub age: String,
    /// The mask is letters to find in order, not a mask (SPEC 06 §1d).
    #[serde(default)]
    pub fuzzy: bool,
    /// The condition on what a file says about itself: `artist=bowie; year=1977`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub meta: String,
    /// `tree`, `panel`, `selection`, `root` or `other`, as the dialog's row says it.
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub follow_links: bool,
    #[serde(default)]
    pub directories: bool,
    #[serde(default)]
    pub in_archives: bool,
    /// Ask the index rather than walk, where there is one (SPEC 06 §1e).
    #[serde(default)]
    pub index: bool,
    /// Where the scope pointed when the search was kept.
    #[serde(default)]
    pub roots: Vec<String>,
}

/// A multi-rename as it was done: the folder, and each file's name before and after.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameJournal {
    pub dir: String,
    #[serde(default)]
    pub renamed: Vec<RenamedFile>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenamedFile {
    pub from: String,
    pub to: String,
}

/// The view and the sort one folder was given (`panel.remember_view`, FAR's issue #389).
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderView {
    pub path: String,
    pub view: String,
    pub sort: String,
    #[serde(default)]
    pub reverse: bool,
}

/// One dialog field's history, as the state file holds it.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldHistory {
    /// The field's own key: `find.mask`, `copy.target`.
    pub key: String,
    /// Newest first, which is the order the list shows.
    #[serde(default)]
    pub lines: Vec<String>,
}

/// What a reader was showing when it last had a file open (SPEC 05 §1.12, §1.5b).
///
/// A file one comes back to opens where it was left, in the code page and the mode it was
/// being read in. It lives in the state file rather than the settings because nobody chose
/// it: it is what happened.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenCfg {
    pub path: String,
    /// Offset of the first visible row.
    #[serde(default)]
    pub top: u64,
    /// The code page's id, empty for "whatever the file looks like".
    #[serde(default)]
    pub codepage: String,
    /// The viewer's mode, as the letter its status line shows: `t`, `d`, `h`, `a`, `m`, `b`.
    #[serde(default)]
    pub mode: String,
    /// `off`, `char` or `word`.
    #[serde(default)]
    pub wrap: String,
    /// The numbered bookmarks that were set.
    #[serde(default)]
    pub bookmarks: Vec<SeenMark>,
    /// The language chosen by hand in the editor (`Alt+Shift+Y`): a syntax's name, `-` for
    /// plain text, and empty for "whatever the file's name says".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub syntax: String,
    /// Where the editor left the file, apart from where the viewer did: the cursor's line
    /// and column and the first line on the screen, all from 0. `None` when the file has
    /// not been edited since this was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit: Option<EditPlace>,
}

/// Where the editor left a file (`editor.remember`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditPlace {
    pub line: usize,
    pub col: usize,
    pub top: usize,
}

/// One numbered bookmark of a remembered file.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenMark {
    pub slot: u8,
    pub at: u64,
}

/// One history line's mark, as the state file holds it.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryMark {
    /// `commands`, `folders` or `files`.
    pub kind: String,
    pub text: String,
    /// Seconds since the epoch, or `0` for a line that has never been stamped.
    #[serde(default)]
    pub when: i64,
    #[serde(default)]
    pub locked: bool,
}

/// One directory of the tree cache, as the state file holds it.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeDir {
    pub path: String,
    /// Its subdirectories, in the order the listing gave them.
    #[serde(default)]
    pub dirs: Vec<String>,
}

/// One folder kept to hand: where it is, what it is called, and the digit it answers to.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub path: String,
    /// What the list calls it, or empty for one that goes by its path.
    #[serde(default)]
    pub name: String,
    /// `0` to `9` for a folder shortcut; `None` for one that is only in the list.
    #[serde(default)]
    pub digit: Option<u8>,
}

/// One tab of one side, as the state file holds it.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabState {
    pub path: String,
    /// What it was called, or empty for a tab that goes by its directory.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub locked: bool,
}

impl State {
    /// Read the state file. The second value is a problem to report, not an error to die on.
    pub fn load(paths: &Paths) -> (State, Option<String>) {
        let file = &paths.state_file;
        if !file.exists() {
            return (State::default(), None);
        }
        match std::fs::read_to_string(file) {
            Ok(src) => match toml::from_str::<State>(&src) {
                Ok(state) => (state, None),
                Err(e) => (State::default(), Some(format!("{}: {e}", file.display()))),
            },
            Err(e) => (State::default(), Some(format!("{}: {e}", file.display()))),
        }
    }

    pub fn save(&self, paths: &Paths) -> std::io::Result<()> {
        if let Some(parent) = paths.state_file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let body = toml::to_string_pretty(self)
            .unwrap_or_else(|e| format!("# cannot serialise the state: {e}\n"));
        std::fs::write(&paths.state_file, body)
    }
}
