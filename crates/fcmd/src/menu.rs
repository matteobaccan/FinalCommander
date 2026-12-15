//! The menu bar (`F9`) and what each entry does — see `docs/spec/10-menus-and-dialogs.md`.
//!
//! The five menus follow FAR's layout, because a user who knows FAR must find things where
//! they expect them. Entries whose feature is not here yet are kept, drawn dim, and say so
//! when chosen: a menu is also a map of the program, and a map with holes in it is better
//! than a map that lies.

use fcmd_cmd::{Command, Side};
use fcmd_core::ViewMode;

/// What choosing an entry does. Everything the menu can do is a command, so a menu entry and
/// a key press go through exactly the same code.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Run a command from the vocabulary.
    Run(Command),
    /// In the menu for completeness; reports "not implemented" with this name. No entry
    /// waits on a feature today — the last one was *Plugins configuration* — and the variant
    /// stays for the next entry that is drawn before it works.
    #[allow(dead_code)]
    Todo(&'static str),
}

/// The settings dialogs (checkboxes and choices).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormKind {
    /// A stored connection (SPEC 10 §3.5).
    Site,
    /// Find file (SPEC 06 §1).
    Find,
    /// Replace across the selected files.
    Replace,
    /// Put the selection into a new archive (SPEC 04 §4).
    Pack,
    /// Rename many files from one pattern (SPEC 03 §8).
    MultiRename,
    /// Take an archive apart.
    Unpack,
    /// What a file is, rather than what is in it (SPEC 10 §3.8).
    Attributes,
    /// Copy or move: where to, and under what rules (SPEC 03 §4).
    Copy,
    /// What code page and what line endings the selected files should be written with.
    Recode,
    /// Which hash, and where the list of digests goes (SPEC 03 §9).
    Checksum,
    /// How big the pieces of a split are, and where they go (SPEC 03 §9).
    Split,
    /// Which text encoding the selected files are written as, how long its lines are and
    /// whether the result is cut into parts (SPEC 03 §9a).
    Encode,
    /// Where to look for files with the same content (SPEC 06 §13).
    Dupes,
    /// One AI service: name, protocol, address, model, where its key is.
    AiService,
    /// What counts as the same file when the two panels are compared (SPEC 03 §11).
    Compare,
    /// Which columns the change-drive dialog shows, and which drives (SPEC 10 §4.3).
    Drives,
    /// Which way to synchronise, and what counts as the same (SPEC 03 §10).
    Sync,
    /// A link to the file under the cursor: its name, and which kind of link it is.
    Link,
    /// `F7`: the folder to make, and whether the panel goes into it (SPEC 03 §3e).
    Mkdir,
    /// One of the registry panel's dialogs: a value's data, a name, a file (SPEC 06 §17).
    #[cfg(any(fcmd_registry, all(test, feature = "registry")))]
    Registry,
    /// Find text in what the viewer or the editor has open (SPEC 05 §1.4).
    Search,
    /// Replace in the file the editor has open (SPEC 05 §2.4).
    EditorReplace,
    /// Find bytes in the hex editor and put others in their place (SPEC 05 §2.5b).
    HexReplace,
    /// The question asked at each match of a replacement done one at a time.
    HexReplaceAsk,
    /// One `[[highlight]]` group: its conditions and its two inks (SPEC 10 §3.11).
    Highlight,
    /// One `[[filter]]`: a name and the conditions, the highlight group's without the inks.
    FilterSet,
    /// One `[[sort_group]]` band: its name, its masks and which side it sits on (SPEC 02 §4).
    SortGroup,
    /// One `[[mask_group]]`: the name it answers to between angle brackets, and its masks.
    MaskGroup,
    System,
    Panel,
    Interface,
    Confirmations,
    /// How the editor behaves (SPEC 10 §3.6).
    EditorSettings,
    /// How the viewer behaves: the chrome, the wrap, the tab width (SPEC 10 §3.6).
    ViewerSettings,
}

/// The dialogs where one row is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickKind {
    /// Where the space in a folder goes, largest first.
    Usage,
    /// The jobs: running, waiting and finished (SPEC 03 §5).
    Jobs,
    /// The copies a crash left unfinished: `Enter` goes on with one, `Del` discards it
    /// (SPEC 03 §5a).
    LeftJobs,
    /// The synchronisations saved under a name: `Enter` runs one, `F4` opens its dialog,
    /// `Del` forgets it (SPEC 03 §10a).
    SavedSyncs,
    /// The lines of the help that hold what `F7` looked for, every chapter at once.
    HelpHits,
    Languages,
    Themes,
    /// Drives, mount points and open connections.
    Drives,
    /// Where this panel has been.
    FoldersHistory,
    /// The folders kept to hand (SPEC 02 §11).
    Bookmarks,
    /// The folders used most and most lately, to type into (SPEC 02 §11b).
    Frecent,
    /// What could open the file under the cursor (SPEC 06 §5).
    OpenWith,
    /// The command lines that have run.
    CommandHistory,
    /// The files that have been read or edited (SPEC 06 §6).
    FileHistory,
    /// The `[[highlight]]` groups, in the order they are tried (SPEC 10 §3.11).
    Highlight,
    /// The named filters (`Ctrl+Alt+S`, SPEC 02 §5): off, then every `[[filter]]`.
    Filters,
    /// The git menu (`Ctrl+Alt+G`, SPEC 06 §15): status, log, blame, branches.
    Git,
    /// Characters to insert into the editor (`Alt+Shift+C`).
    CharMap,
    /// The AI services (`tool.ai`): `Enter` makes one the default, `Ins`/`F4` edit, `Del`.
    AiServices,
    /// The files that go with every question of an AI conversation (`F8` on it): `Enter` or
    /// `Del` takes the one under the cursor out.
    AiContext,
    /// The conversations kept so far (`F7` on an AI conversation): `Enter` goes on with one.
    AiThreads,
    /// How to take a picture's metadata out (`file.strip_metadata`): all of it, only an image
    /// model's, or all but the camera's.
    StripMeta,
    /// When a service starts (`F4` on the service list): automatic, manual or disabled.
    ServiceStart,
    /// The AWS profiles an object storage service can sign with (`net.s3.profile`): the
    /// environment, every profile of the shared files, and no keys at all.
    S3Profile,
    /// How long a link to an object stays good (`net.s3.link`): an hour, a day or a week.
    S3Link,
    /// Options → Plugins configuration: every plugin found, on, off or broken.
    PluginsConfig,
    /// The editor's replacements (`Alt+Shift+F7`): the named ones, then the recent pairs.
    ReplaceTemplates,
    /// Every line of the edited file that a search matches: `Enter` goes to it.
    EditorMatches,
    /// How the edited file is written (`Shift+F8`, SPEC 05 §2.1): the end of line, the byte
    /// order mark and the code page, each row a conversion.
    EditorConvert,
    /// The editor's file read again in another code page, chosen from the `Shift+F8` list.
    EditorReread,
    /// A short list of things to do to the edited file, each row saying which in its value:
    /// the language to read it as (`Alt+Shift+Y`), the case of the block (`Alt+C`).
    EditorChoice,
    /// The searches kept under a name (SPEC 06 §1c): `Enter` opens one as a panel.
    SavedSearches,
    /// The `[[sort_group]]` bands, in the order they cut the listing (SPEC 02 §4).
    SortGroups,
    /// The named mask lists every mask field can use as `<name>` (SPEC 02 §5b).
    MaskGroups,
    /// Every setting, as a list one types into (SPEC 07 §2e).
    Settings,
    /// The code pages, favourites first (`Shift+F8`, SPEC 05 §1.12).
    Codepages,
    /// The same list, for the names in a panel rather than for a file's text, with "as the
    /// system gives them" at the top of it (SPEC 02 §6b).
    PanelNames,
    /// Every folder the tree knows under this panel's root: `Alt+F10`, and the destination
    /// chooser of the copy dialog (SPEC 02 §7).
    Folders,
    /// The sort order for this panel.
    SortModes,
    /// What to do with the block of bytes that is marked (SPEC 05 §2.6).
    HexBlock,
    /// The viewers and editors left open, with the panels at the top (SPEC 02 §7).
    Screens,
    /// The recorded macros (SPEC 08 §5).
    Macros,
    /// The commands the loaded plugins provide (SPEC 08 §1).
    Plugins,
    /// How a just-recorded macro should play (SPEC 08 §5).
    MacroPlay,
    /// The tunnels that are open, and what has gone through them (SPEC 04 §6.2).
    Tunnels,
    /// What can be done with the archive at hand (`Shift+F3`).
    ArcCommands,
    /// The entries a test of an archive found damaged, each with its reason: `Enter` goes
    /// to one (SPEC 04 §4).
    ArcBad,
    /// The menu the user wrote (`F2`, SPEC 06 §4), one level of it at a time.
    UserMenu,
    /// One side's tabs (`Ctrl+Alt+A`, SPEC 02 §8): `Enter` goes to one, `Ctrl+↑/↓` move it.
    Tabs,
    /// What has been typed into one dialog field before (`Ctrl+↓`, SPEC 06 §6). Which field
    /// it is, is in `App::field_key`: a kind cannot hold it, and the list is open one at a
    /// time.
    FieldHistory,
    /// The values of a row of choices in a dialog, opened over it with `Alt+↓`.
    FieldChoice,
    /// One directory, for a dialog row that names a file: `Alt+F10` on it (SPEC 10 §3).
    /// Which row is asking is in `App::browse_for`, as the field history's is.
    Browse,
}

/// A mark (`√`) next to the entry that is currently in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    None,
    View(ViewMode),
    Hidden,
    /// This tab stays on its directory.
    TabLocked,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Message id of the label.
    pub label: &'static str,
    /// Shortcut, shown right-aligned, exactly as the keymap spells it.
    pub keys: &'static str,
    pub action: Action,
    pub mark: Mark,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    Item(Item),
    Separator,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    pub title: &'static str,
    /// `Some(0)` for the left panel's menu, `Some(1)` for the right one: choosing an entry
    /// acts on that panel, as FAR's Left and Right menus do.
    pub side: Option<usize>,
    pub items: Vec<Entry>,
}

fn item(label: &'static str, keys: &'static str, action: Action) -> Entry {
    Entry::Item(Item {
        label,
        keys,
        action,
        mark: Mark::None,
    })
}

fn marked(label: &'static str, keys: &'static str, action: Action, mark: Mark) -> Entry {
    Entry::Item(Item {
        label,
        keys,
        action,
        mark,
    })
}

/// The panel menus (Left and Right are the same, aimed at different panels).
fn panel_menu(title: &'static str, side: usize) -> Menu {
    let ctrl = if side == 0 { "Ctrl+F1" } else { "Ctrl+F2" };
    Menu {
        title,
        side: Some(side),
        items: vec![
            marked(
                "menu-brief",
                "Ctrl+1",
                Action::Run(Command::PanelViewSet(ViewMode::Brief)),
                Mark::View(ViewMode::Brief),
            ),
            marked(
                "menu-medium",
                "Ctrl+2",
                Action::Run(Command::PanelViewSet(ViewMode::Medium)),
                Mark::View(ViewMode::Medium),
            ),
            marked(
                "menu-full",
                "Ctrl+3",
                Action::Run(Command::PanelViewSet(ViewMode::Full)),
                Mark::View(ViewMode::Full),
            ),
            marked(
                "menu-wide",
                "Ctrl+4",
                Action::Run(Command::PanelViewSet(ViewMode::Wide)),
                Mark::View(ViewMode::Wide),
            ),
            marked(
                "menu-detailed",
                "Ctrl+5",
                Action::Run(Command::PanelViewSet(ViewMode::Detail)),
                Mark::View(ViewMode::Detail),
            ),
            marked(
                "menu-descriptions",
                "Ctrl+6",
                Action::Run(Command::PanelViewSet(ViewMode::Descriptions)),
                Mark::View(ViewMode::Descriptions),
            ),
            marked(
                "menu-long-descriptions",
                "Ctrl+7",
                Action::Run(Command::PanelViewSet(ViewMode::LongDescriptions)),
                Mark::View(ViewMode::LongDescriptions),
            ),
            marked(
                "menu-owners",
                "Ctrl+8",
                Action::Run(Command::PanelViewSet(ViewMode::Owners)),
                Mark::View(ViewMode::Owners),
            ),
            marked(
                "menu-links",
                "Ctrl+9",
                Action::Run(Command::PanelViewSet(ViewMode::Links)),
                Mark::View(ViewMode::Links),
            ),
            marked(
                "menu-alt-full",
                "Ctrl+0",
                Action::Run(Command::PanelViewSet(ViewMode::AltFull)),
                Mark::View(ViewMode::AltFull),
            ),
            Entry::Separator,
            item(
                "menu-info-panel",
                "Ctrl+L",
                Action::Run(Command::PanelInfo(Side::Active)),
            ),
            item(
                "menu-quick-view",
                "Ctrl+Q",
                Action::Run(Command::PanelQuickView(Side::Active)),
            ),
            item(
                "menu-tree-panel",
                "Ctrl+T",
                Action::Run(Command::PanelTree(Side::Active)),
            ),
            Entry::Separator,
            item(
                "menu-tab-new",
                "Ctrl+Alt+T",
                Action::Run(Command::PanelTabNew),
            ),
            item(
                "menu-tab-close",
                "Ctrl+Alt+W",
                Action::Run(Command::PanelTabClose),
            ),
            item(
                "menu-tab-next",
                "Ctrl+Alt+N",
                Action::Run(Command::PanelTabNext),
            ),
            item(
                "menu-tab-prev",
                "Ctrl+Alt+P",
                Action::Run(Command::PanelTabPrev),
            ),
            item(
                "menu-tab-move",
                "Ctrl+Alt+M",
                Action::Run(Command::PanelTabMove),
            ),
            marked(
                "menu-tab-lock",
                "Ctrl+Alt+K",
                Action::Run(Command::PanelTabLock),
                Mark::TabLocked,
            ),
            item("menu-tab-name", "", Action::Run(Command::PanelTabName)),
            item(
                "menu-tab-list",
                "Ctrl+Alt+A",
                Action::Run(Command::PanelTabList),
            ),
            Entry::Separator,
            item(
                "menu-sort-modes",
                "Ctrl+F12",
                Action::Run(Command::PanelSortMenu),
            ),
            marked(
                "menu-hidden",
                "Ctrl+H",
                Action::Run(Command::PanelHiddenToggle),
                Mark::Hidden,
            ),
            item(
                "menu-filter",
                "Ctrl+Shift+I",
                Action::Run(Command::PanelFilterQuick),
            ),
            item(
                "menu-filter-sets",
                "Ctrl+Alt+S",
                Action::Run(Command::PanelFilterMenu),
            ),
            item("menu-panel-names", "", Action::Run(Command::PanelCodePage)),
            Entry::Separator,
            item(
                "menu-panel-onoff",
                ctrl,
                Action::Run(Command::PanelToggle(if side == 0 {
                    Side::Left
                } else {
                    Side::Right
                })),
            ),
            item("menu-reread", "Ctrl+R", Action::Run(Command::PanelReread)),
            item(
                "menu-change-drive",
                if side == 0 { "Alt+F1" } else { "Alt+F2" },
                Action::Run(Command::PanelDrive(if side == 0 {
                    Side::Left
                } else {
                    Side::Right
                })),
            ),
        ],
    }
}

/// Every menu, left to right.
pub fn menus() -> Vec<Menu> {
    vec![
        panel_menu("menu-left", 0),
        Menu {
            title: "menu-files",
            side: None,
            items: vec![
                item("menu-view", "F3", Action::Run(Command::FileView)),
                item("menu-edit", "F4", Action::Run(Command::FileEdit)),
                item(
                    "menu-edit-new",
                    "Shift+F4",
                    Action::Run(Command::FileEditNew),
                ),
                item("menu-copy", "F5", Action::Run(Command::FileCopy)),
                item("menu-rename", "F6", Action::Run(Command::FileMove)),
                item("menu-link", "Alt+F6", Action::Run(Command::FileLink)),
                item(
                    "menu-multirename",
                    "Ctrl+Shift+F6",
                    Action::Run(Command::FileMultiRename),
                ),
                item(
                    "menu-multirename-undo",
                    "",
                    Action::Run(Command::FileMultiRenameUndo),
                ),
                item("menu-undo", "Ctrl+Alt+Z", Action::Run(Command::FileUndo)),
                item("menu-strip-meta", "", Action::Run(Command::FileStripMeta)),
                item("menu-mkdir", "F7", Action::Run(Command::FileMkdir)),
                item("menu-delete", "F8", Action::Run(Command::FileDelete)),
                item(
                    "menu-delete-permanent",
                    "Shift+Del",
                    Action::Run(Command::FileDeleteForce),
                ),
                item("menu-wipe", "Alt+Del", Action::Run(Command::FileWipe)),
                Entry::Separator,
                item(
                    "menu-archive-add",
                    "Shift+F1",
                    Action::Run(Command::FilePack),
                ),
                item(
                    "menu-archive-extract",
                    "Shift+F2",
                    Action::Run(Command::FileUnpack),
                ),
                item(
                    "menu-archive-commands",
                    "Shift+F3",
                    Action::Run(Command::ArcCommands),
                ),
                item("menu-archive-test", "", Action::Run(Command::ArcTest)),
                Entry::Separator,
                item("menu-checksum", "", Action::Run(Command::FileChecksum)),
                item("menu-recode", "", Action::Run(Command::FileRecode)),
                item(
                    "menu-checksum-verify",
                    "",
                    Action::Run(Command::FileChecksumVerify),
                ),
                item("menu-split", "", Action::Run(Command::FileSplit)),
                item("menu-combine", "", Action::Run(Command::FileCombine)),
                item("menu-encode", "", Action::Run(Command::FileEncode)),
                item("menu-decode", "", Action::Run(Command::FileDecode)),
                Entry::Separator,
                item(
                    "menu-attributes",
                    "Ctrl+A",
                    Action::Run(Command::FileAttributes),
                ),
                item(
                    "menu-apply-command",
                    "Ctrl+G",
                    Action::Run(Command::FileApply),
                ),
                // Ours rather than FAR's: FAR has no replace across files.
                item(
                    "menu-replace-in-files",
                    "Ctrl+Shift+R",
                    Action::Run(Command::ToolReplace),
                ),
                Entry::Separator,
                item("menu-select-group", "+", Action::Run(Command::SelMaskAdd)),
                item(
                    "menu-unselect-group",
                    "-",
                    Action::Run(Command::SelMaskRemove),
                ),
                item(
                    "menu-invert-selection",
                    "*",
                    Action::Run(Command::SelInvert),
                ),
                // FAR's selection matrix by the hardest route: `Ctrl+Shift` with a grey key
                // is the kind of binding a terminal often eats, and the keymap file says the
                // menu reaches the same work — so it has to.
                item(
                    "menu-select-ext",
                    "Ctrl+Shift++",
                    Action::Run(Command::SelExtAdd),
                ),
                item(
                    "menu-unselect-ext",
                    "Ctrl+Shift+-",
                    Action::Run(Command::SelExtRemove),
                ),
                item("menu-select-all", "Ctrl+A", Action::Run(Command::SelAll)),
                item(
                    "menu-restore-selection",
                    "Ctrl+Shift+M",
                    Action::Run(Command::SelRestore),
                ),
                Entry::Separator,
                item("menu-dirsize", "Space", Action::Run(Command::FileDirSize)),
            ],
        },
        Menu {
            title: "menu-commands",
            side: None,
            items: vec![
                item("menu-find-file", "Alt+F7", Action::Run(Command::ToolFind)),
                item(
                    "menu-saved-searches",
                    "Alt+Shift+F7",
                    Action::Run(Command::ToolFindSaved),
                ),
                item("menu-dupes", "", Action::Run(Command::FileDupes)),
                item("menu-history", "Alt+F8", Action::Run(Command::CmdHistory)),
                item(
                    "menu-view-history",
                    "Alt+F11",
                    Action::Run(Command::CmdFileHistory),
                ),
                item(
                    "menu-folders-history",
                    "Alt+F12",
                    Action::Run(Command::PanelHistory),
                ),
                item(
                    "menu-frecent",
                    "Alt+Shift+F12",
                    Action::Run(Command::NavGotoFuzzy),
                ),
                item(
                    "menu-usage",
                    "Alt+Shift+F3",
                    Action::Run(Command::PanelUsage),
                ),
                item("menu-jobs", "Alt+Shift+F5", Action::Run(Command::JobQueue)),
                item(
                    "menu-jobs-left",
                    "Alt+Shift+F6",
                    Action::Run(Command::JobJournal),
                ),
                item(
                    "menu-branch",
                    "Ctrl+Alt+B",
                    Action::Run(Command::PanelBranch),
                ),
                Entry::Separator,
                item(
                    "menu-swap-panels",
                    "Ctrl+U",
                    Action::Run(Command::PanelSwap),
                ),
                item(
                    "menu-sync-panel",
                    "Ctrl+=",
                    Action::Run(Command::PanelOtherSync),
                ),
                item(
                    "menu-panels-onoff",
                    "Ctrl+O",
                    Action::Run(Command::ShellOutputShow),
                ),
                item(
                    "menu-compare-folders",
                    "",
                    Action::Run(Command::ToolCompareDirs),
                ),
                item(
                    "menu-sync-folders",
                    "Ctrl+Shift+Y",
                    Action::Run(Command::ToolSyncDirs),
                ),
                item(
                    "menu-sync-saved",
                    "Ctrl+Alt+Y",
                    Action::Run(Command::ToolSyncSaved),
                ),
                item("menu-tunnel", "", Action::Run(Command::NetTunnel)),
                item("menu-tunnels", "", Action::Run(Command::NetTunnels)),
                item("menu-link-accept", "", Action::Run(Command::NetLinkAccept)),
                item("menu-link-peers", "", Action::Run(Command::NetLinkPeers)),
                item(
                    "menu-link-hangup",
                    "Ctrl+Alt+L",
                    Action::Run(Command::NetLinkHangUp),
                ),
                item(
                    "menu-compare-contents",
                    "",
                    Action::Run(Command::ToolCompareContents),
                ),
                item("menu-panelize", "", Action::Run(Command::PanelPanelize)),
                item("menu-view-filtered", "", Action::Run(Command::ViewerFilter)),
                item("menu-learn-keys", "", Action::Run(Command::AppLearnKeys)),
                item("menu-diff", "Ctrl+Shift+D", Action::Run(Command::ToolDiff)),
                item("menu-compare-setup", "", Action::Run(Command::ToolCompare)),
                item("menu-duplicates", "", Action::Run(Command::ToolDuplicates)),
                item(
                    "menu-calculator",
                    "Alt+=",
                    Action::Run(Command::ToolCalculator),
                ),
                item(
                    "menu-terminal",
                    "Ctrl+Alt+E",
                    Action::Run(Command::ToolTerminal),
                ),
                Entry::Separator,
                item(
                    "menu-connections",
                    "Ctrl+Shift+N",
                    Action::Run(Command::NetSites),
                ),
                item(
                    "menu-sites-import",
                    "",
                    Action::Run(Command::NetSitesImport),
                ),
                item(
                    "menu-disconnect",
                    "Alt+Shift+N",
                    Action::Run(Command::NetDisconnect),
                ),
                item("menu-s3-profile", "", Action::Run(Command::NetS3Profile)),
                item(
                    "menu-s3-link",
                    "Ctrl+Alt+O",
                    Action::Run(Command::NetS3Link),
                ),
                Entry::Separator,
                item("menu-user-menu", "F2", Action::Run(Command::ToolUserMenu)),
                item("menu-associations", "", Action::Run(Command::FileAssoc)),
                item(
                    "menu-folder-shortcuts",
                    "Ctrl+D",
                    Action::Run(Command::NavBookmarks),
                ),
                Entry::Separator,
                item(
                    "menu-plugin-commands",
                    "F11",
                    Action::Run(Command::PluginCommands),
                ),
                item("menu-screens-list", "F12", Action::Run(Command::AppScreens)),
                item(
                    "menu-macro-record",
                    "Ctrl+.",
                    Action::Run(Command::MacroRecord),
                ),
                item(
                    "menu-macro-list",
                    "Ctrl+Shift+.",
                    Action::Run(Command::MacroList),
                ),
                item(
                    "menu-task-list",
                    "Ctrl+W",
                    Action::Run(Command::ToolTaskList),
                ),
                item("menu-git", "Ctrl+Alt+G", Action::Run(Command::ToolGit)),
                item("menu-syslog", "", Action::Run(Command::ToolSysLog)),
                item("menu-ai", "", Action::Run(Command::ToolAi)),
                Entry::Separator,
                item("menu-trash", "", Action::Run(Command::ToolTrash)),
                item("menu-trash-empty", "", Action::Run(Command::ToolTrashEmpty)),
            ],
        },
        Menu {
            title: "menu-options",
            side: None,
            items: vec![
                item("menu-system-settings", "", Action::Run(Command::OptSystem)),
                item("menu-panel-settings", "", Action::Run(Command::OptPanel)),
                item(
                    "menu-interface-settings",
                    "",
                    Action::Run(Command::OptInterface),
                ),
                item("menu-languages", "", Action::Run(Command::AppLanguages)),
                item("menu-themes", "", Action::Run(Command::AppThemes)),
                item("menu-colors", "", Action::Run(Command::OptColors)),
                item("menu-mask-groups", "", Action::Run(Command::OptMaskGroups)),
                item("menu-settings-all", "", Action::Run(Command::OptSettings)),
                Entry::Separator,
                item(
                    "menu-confirmations",
                    "",
                    Action::Run(Command::OptConfirmations),
                ),
                item("menu-viewer-settings", "", Action::Run(Command::OptViewer)),
                item("menu-editor-settings", "", Action::Run(Command::OptEditor)),
                item("menu-codepages", "", Action::Run(Command::OptCodepages)),
                item("menu-highlighting", "", Action::Run(Command::OptHighlight)),
                item("menu-sort-groups", "", Action::Run(Command::OptSortGroups)),
                item("menu-plugins-config", "", Action::Run(Command::OptPlugins)),
                Entry::Separator,
                item("menu-help", "F1", Action::Run(Command::AppHelp)),
                item(
                    "menu-check-update",
                    "",
                    Action::Run(Command::AppUpdateCheck),
                ),
                item(
                    "menu-save-setup",
                    "Shift+F9",
                    Action::Run(Command::AppSetupSave),
                ),
                item("menu-quit", "F10", Action::Run(Command::AppQuit)),
            ],
        },
        panel_menu("menu-right", 1),
    ]
}

/// Every message id the menu needs, for the test that keeps the catalogues honest.
#[cfg(test)]
pub fn label_ids() -> Vec<&'static str> {
    let mut ids = Vec::new();
    for menu in menus() {
        ids.push(menu.title);
        for entry in &menu.items {
            if let Entry::Item(item) = entry {
                ids.push(item.label);
            }
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_has_fars_five_menus_in_fars_order() {
        let menus = menus();
        let titles: Vec<&str> = menus.iter().map(|m| m.title).collect();
        assert_eq!(
            titles,
            [
                "menu-left",
                "menu-files",
                "menu-commands",
                "menu-options",
                "menu-right"
            ]
        );
        assert_eq!(menus[0].side, Some(0));
        assert_eq!(menus[4].side, Some(1));
        assert!(menus[1].side.is_none());
    }

    #[test]
    fn every_command_in_the_menu_exists_in_the_vocabulary() {
        let all = Command::all();
        for menu in menus() {
            for entry in &menu.items {
                if let Entry::Item(Item {
                    action: Action::Run(cmd),
                    label,
                    ..
                }) = entry
                {
                    assert!(
                        all.contains(cmd),
                        "{label} runs {cmd}, which does not exist"
                    );
                }
            }
        }
    }

    #[test]
    fn every_label_is_translated_in_every_language() {
        for (tag, _) in fcmd_i18n::LANGUAGES {
            let i18n = fcmd_i18n::I18n::new(tag);
            for id in label_ids() {
                assert_ne!(
                    i18n.t(id),
                    id,
                    "{tag}: `{id}` is missing from the catalogue"
                );
            }
        }
    }

    /// A letter marked with `&` is a key: two rows of one menu claiming the same letter means
    /// one of them can never be reached by it. Rows with no marker are allowed — every letter
    /// their label contains may already be taken — and those still answer to their first
    /// letter, as FAR's do.
    #[test]
    fn no_two_rows_of_a_menu_claim_the_same_letter() {
        for (tag, _) in fcmd_i18n::LANGUAGES {
            let i18n = fcmd_i18n::I18n::new(tag);
            for menu in menus() {
                let mut seen: Vec<(char, String)> = Vec::new();
                for entry in &menu.items {
                    let Entry::Item(item) = entry else { continue };
                    let label = i18n.t(item.label);
                    let Some(key) = fcmd_ui::mnemonic(&label).1 else {
                        continue;
                    };
                    let key = key.to_lowercase().next().unwrap_or(key);
                    if let Some((_, other)) = seen.iter().find(|(c, _)| *c == key) {
                        panic!(
                            "{tag}: `{label}` and `{other}` both claim `{key}` in {}",
                            menu.title
                        );
                    }
                    seen.push((key, label));
                }
            }
        }
    }

    /// The five titles on the bar are marked the way the rows are, and their letters have to
    /// differ from one another: `&Files` and `&Folders` on one bar would be a key that only
    /// ever reaches the first of them.
    #[test]
    fn the_bar_titles_claim_a_letter_each() {
        for (tag, _) in fcmd_i18n::LANGUAGES {
            let i18n = fcmd_i18n::I18n::new(tag);
            let mut seen: Vec<(char, String)> = Vec::new();
            for menu in menus() {
                let title = i18n.t(menu.title);
                // A language written without an alphabet we could mark — Chinese — leaves
                // its titles unmarked, and those rows answer to their first letter instead.
                let Some(key) = fcmd_ui::mnemonic(&title).1 else {
                    continue;
                };
                let key = key.to_lowercase().next().unwrap_or(key);
                if let Some((_, other)) = seen.iter().find(|(c, _)| *c == key) {
                    panic!("{tag}: `{title}` and `{other}` both claim `{key}` on the bar");
                }
                seen.push((key, title));
            }
        }
        // English is the catalogue every other one is written against, and every title there
        // carries its mark.
        let i18n = fcmd_i18n::I18n::new("en");
        for menu in menus() {
            let title = i18n.t(menu.title);
            assert!(
                fcmd_ui::mnemonic(&title).1.is_some(),
                "`{title}` has no letter marked"
            );
        }
    }

    #[test]
    fn no_menu_is_empty_and_none_starts_or_ends_with_a_separator() {
        for menu in menus() {
            assert!(!menu.items.is_empty(), "{} is empty", menu.title);
            assert!(
                !matches!(menu.items.first(), Some(Entry::Separator)),
                "{} starts with a separator",
                menu.title
            );
            assert!(
                !matches!(menu.items.last(), Some(Entry::Separator)),
                "{} ends with a separator",
                menu.title
            );
        }
    }
}
