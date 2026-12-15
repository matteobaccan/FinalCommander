//! One sentence per command, for the help.
//!
//! `F1` shows the keys of wherever you are, and a list of keys with command identifiers next
//! to them tells a reader who already knows the program what they already knew. This is the
//! other column: what the command actually does, in words.
//!
//! The match is exhaustive on purpose. A command added without a sentence does not compile,
//! which is the only way a table like this stays complete.
//!
//! It is English, like the rest of the help (`docs/help/`), and unlike the interface, which
//! is translated: a manual is a different thing from a label, and a half-translated manual
//! reads worse than an English one.

use fcmd_core::{SortKey, ViewMode};

use crate::command::{Command, Insert, Side, Which};

impl Command {
    /// What this command does, in a few words.
    pub fn describe(self) -> &'static str {
        match self {
            Command::AppQuit => "leave the program",
            Command::AppHelp => "the help for where you are",
            Command::AppMenu => "the menu bar",
            Command::AppPalette => "every command, searchable",
            Command::AppThemeNext => "the next colour theme",
            Command::AppFont(by) => match by {
                0 => "ask the terminal for the font it started with",
                by if by < 0 => "ask the terminal for a smaller font",
                _ => "ask the terminal for a larger font",
            },
            Command::AppWindowSize => "maximise the window, or give it back its size",
            Command::AppThemes => "choose a colour theme",
            Command::AppLanguages => "choose the language",
            Command::AppSetupSave => "write the settings to fcmd.toml",
            Command::OptSystem => "the system settings",
            Command::OptPanel => "the panel settings",
            Command::OptInterface => "the interface settings",
            Command::OptHighlight => "the colour groups, as a list",
            Command::OptSortGroups => "the sort groups, as a list",
            Command::OptPlugins => "the plugins found: what each brings, turn one on or off",
            Command::OptMaskGroups => "the named mask groups, as a list",
            Command::OptCodepages => "the code pages, and which ones F8 walks",
            Command::OptSettings => "every setting, as a list one types into",
            Command::OptConfirmations => "which questions are asked",
            Command::OptColors => "edit the colours of the theme in use",
            Command::OptEditor => "how the editor behaves",
            Command::OptViewer => "how the viewer behaves",

            Command::PanelFocusToggle => "move between the two panels",
            Command::PanelSwap => "swap the panels over",
            Command::PanelReread => "read this directory again",
            Command::PanelHiddenToggle => "show or hide the hidden files",
            Command::NavBookmarkSet(_) => "put this directory on a folder shortcut",
            Command::NavBookmarkGo(_) => "go to a folder shortcut",
            Command::NavBookmarks => "the folders kept to hand",
            Command::PanelTabNew => "another tab on this side",
            Command::PanelTabClose => "close this tab",
            Command::PanelTabNext => "the next tab",
            Command::PanelTabPrev => "the previous tab",
            Command::PanelTabMove => "hand this tab to the other side",
            Command::PanelTabLock => "keep this tab on its directory, or let it move again",
            Command::PanelTabName => "give this tab a name",
            Command::PanelTabList => "every tab of this side, to pick one and put them in order",
            Command::PanelTabShift(by) => {
                if by < 0 {
                    "move this tab one place left"
                } else {
                    "move this tab one place right"
                }
            }
            Command::PanelViewSet(mode) => match mode {
                ViewMode::Brief => "names only, three columns",
                ViewMode::Medium => "names only, two columns",
                ViewMode::Full => "name, size, date and time",
                ViewMode::Wide => "name and size, two columns",
                ViewMode::Detail => "name, size, time and attributes",
                ViewMode::Descriptions => "name and description, from the directory's descript.ion",
                ViewMode::LongDescriptions => "name, size, time and description",
                ViewMode::Owners => "name, owner, group and size",
                ViewMode::Links => "name, how many names the file has, size and time",
                ViewMode::AltFull => "the full view with the sizes written out in full",
            },
            Command::PanelQuickView(_) => "turn the other panel into a preview of the file",
            Command::PanelInfo(_) => "turn the other panel into an information panel",
            Command::PanelTree(_) => "turn the other panel into a directory tree",
            Command::PanelSortBy(key) => match key {
                SortKey::Name => "sort by name",
                SortKey::Ext => "sort by extension",
                SortKey::Size => "sort by size",
                SortKey::MTime => "sort by when it was last changed",
                SortKey::BTime => "sort by when it was created",
                SortKey::ATime => "sort by when it was last read",
                SortKey::Descr => "sort by what descript.ion says about each file",
                SortKey::Owner => "sort by who the file belongs to",
                SortKey::Git => "sort by where the file stands in git: changed first",
                SortKey::Unsorted => "leave the order as the filesystem gives it",
            },
            Command::FileDescribe => "write what this file is, in the directory's descript.ion",
            Command::PanelTempAdd => "put what is selected into the temporary panel",
            Command::PanelPanelize => "fill the panel with the paths a command prints",
            Command::AppLearnKeys => "see which keys this terminal delivers",
            Command::PanelSortReverse => "turn the order round",
            Command::PanelSortGroups => "use the sort groups, which put some kinds of file first",
            Command::PanelSplit(by) => {
                if by < 0 {
                    "give the left panel less of the width"
                } else {
                    "give the left panel more of the width"
                }
            }
            Command::PanelHeight(by) => {
                if by < 0 {
                    "take a row off the panels for the command output"
                } else {
                    "give the panels a row back from the command output"
                }
            }
            Command::PanelLayoutReset => {
                "put the line between the panels back in the middle, and their height back"
            }
            Command::PanelWidthReset => "put the line between the panels back in the middle",
            Command::PanelHeightReset => "give the panels their full height back",
            Command::PanelDirsFirst => "directories first, or mixed in with the files",
            Command::PanelSelectedFirst => "the selected files first, or in their own place",
            Command::PanelFilterQuick => "show only the names that match a mask",
            Command::PanelFilterMenu => "the named filters, to put one on the panel or write one",
            Command::PanelCodePage => "read this panel's names in another code page",
            Command::PanelOtherSync => "send the other panel to this directory",
            Command::PanelSortMenu => "choose the order from a list",
            Command::PanelDrive(_) => "the drives, mount points and open connections",
            Command::PanelHistory => "where this panel has been",
            Command::PanelUsage => "what the space in this folder goes on, largest first",
            Command::PanelBranch => {
                "every file under this folder as one list, or back to the folder"
            }
            Command::JobQueue => {
                "the jobs, running, waiting and finished, to pause, reorder or retry"
            }
            Command::JobJournal => {
                "the copies a crash left unfinished, to go on with or to discard"
            }
            Command::ShellOutputSearch => "find a line in what the commands printed",
            Command::PanelToggle(side) => match side {
                Side::Left => "hide the left panel, or bring it back",
                Side::Right => "hide the right panel, or bring it back",
                Side::Active => "hide this panel, or bring it back",
            },
            Command::PanelToggleOther => "hide the other panel, or bring it back",
            Command::PanelScrollNames(_) => "scroll the name column sideways",

            Command::NavUp => "up one row",
            Command::NavDown => "down one row",
            Command::NavPageUp => "up a screenful",
            Command::NavPageDown => "down a screenful",
            Command::NavTop => "to the first row",
            Command::NavBottom => "to the last row",
            Command::NavEnter => "enter the directory, or run the file",
            Command::NavInto => "enter the directory, the archive, or the frames of an animation",
            Command::NavLeft => "left one column",
            Command::NavRight => "right one column",
            Command::NavParent => "up to the directory above",
            Command::NavRoot => "to the root of this filesystem",
            Command::NavBack => "back to where you were",
            Command::NavForward => "forward again",
            Command::NavGotoPath => "type a path to go to",
            Command::NavGotoFuzzy => "the folders used most and most lately, to type into",

            Command::SelToggle => "select this row, and move on",
            Command::SelToggleUp => "select this row, and move up",
            Command::SelAll => "select everything",
            Command::SelNone => "select nothing",
            Command::SelInvert => "select what is not selected, and vice versa",
            Command::SelMaskAdd => "select by a file mask",
            Command::SelMaskRemove => "unselect by a file mask",
            Command::SelRestore => "put back the selection that was just cleared",
            Command::SelExtAdd => "select everything with this extension",
            Command::SelExtRemove => "unselect everything with this extension",
            Command::SelNameAdd => "select everything with this name",
            Command::SelNameRemove => "unselect everything with this name",
            Command::SelInvertAll => "invert the selection, directories included",

            Command::FileView => "look at the file",
            Command::FileEdit => "edit the file",
            Command::FileEditNew => "edit a new file",
            Command::FileCopy => "copy what is selected to the other panel",
            Command::FileMove => "move or rename what is selected",
            Command::FileMkdir => "make a directory",
            Command::FileDelete => "delete what is selected",
            Command::FileDirSize => "measure the directories",
            Command::FileCopyCurrent => "copy this one file, under a name you give",
            Command::FileMoveCurrent => "rename this one file",
            Command::FileDeleteCurrent => "delete this one file",
            Command::FileDeleteForce => "delete outright, past the wastebasket",
            Command::FileAssoc => "what could open this file",
            Command::FileViewAlt => "read this file with something that is not us",
            Command::FileEditAlt => "write this file with something that is not us",
            Command::FileChecksum => "write a list of digests for what is selected",
            Command::FileRecode => "write these files with another code page or line ending",
            Command::FileChecksumVerify => "check the files beside a list of digests",
            Command::FileSplit => "cut a file into pieces, with a .crc to join them by",
            Command::FileDupes => "files with the same content, grouped",
            Command::FileCombine => "join a split file's pieces, checked against their .crc",
            Command::FileEncode => "write these files as base64, UUencode, yEnc or another text encoding",
            Command::FileDecode => "decode these files, joining the parts of a split one",
            Command::FileApply => "run a command over each selected file",
            Command::FileLink => "make a link",
            Command::FileWipe => "delete, overwriting the bytes first",
            Command::FileClipNames => "copy the names to the clipboard",
            Command::FileClipPaths => "copy the full paths to the clipboard",
            Command::FileAttributes => "the permissions and the times of what is selected",

            Command::CmdRun => "run what is typed on the command line",
            Command::CmdClear => "empty the command line",
            Command::CmdHistoryPrev => "the command before this one",
            Command::CmdHistoryNext => "the command after this one",
            Command::CmdHistory => "the commands that have run",
            Command::CmdFileHistory => "the files that have been read or edited, as a list",
            Command::CmdClip => "copy the command line to the clipboard",
            Command::CmdComplete => "finish what is typed on the command line",
            Command::CmdInsert(what, which) => match (what, which) {
                (Insert::Name, Which::Active) => {
                    "put the name under the cursor on the command line"
                }
                (Insert::Name, _) => "the same, from the panel named",
                (Insert::Path, Which::Active) => "put this panel's path on the command line",
                (Insert::Path, _) => "the same, from the panel named",
                (Insert::Full, Which::Active) => {
                    "put the full name under the cursor on the command line"
                }
                (Insert::Full, _) => "the same, from the panel named",
                (Insert::Unc, _) => "put the full name in its network form on the command line",
            },

            Command::FileMultiRename => "rename what is selected from one pattern, with a preview",
            Command::FileMultiRenameUndo => "put back the names the last multi-rename changed",
            Command::FileUndo => {
                "undo the last copy, move, delete to the wastebasket or new folder"
            }
            Command::FileStripMeta => {
                "take the metadata out of the selected pictures, the picture untouched"
            }
            Command::FilePack => "put what is selected into a new archive",
            Command::FileUnpack => "take an archive apart",
            Command::ArcCommands => "what can be done with this archive",
            Command::ArcTest => "read every entry and say what does not come out whole",

            Command::NetTunnel => "open a tunnel over the connection this panel is on",
            Command::NetTunnels => "the tunnels that are open",
            Command::NetLinkAccept => {
                "accept Link calls from the local network, sharing this panel's folder read only"
            }
            Command::NetLinkHangUp => "end every Link session open on this machine",
            Command::NetLinkPeers => "who is reading this machine over the Link, and its ID and address",
            Command::NetS3Profile => {
                "choose the AWS profile an object storage service signs its requests with"
            }
            Command::NetS3Link => {
                "copy a link that reads this object without keys for an hour, a day or a week"
            }
            Command::ToolUserMenu => "your own menu of commands",
            Command::ToolUserMenuLast => "your own menu, on the row you took last",
            Command::ToolCompareDirs => "compare the two panels by name, size and time",
            Command::ToolCompare => "compare the two panels, with the options dialog first",
            Command::ToolDuplicates => "find the files under this directory that are copies",
            Command::ToolTaskList => "the running processes, as a panel",
            Command::ToolGit => "the repository: what changed, the log, blame, branches",
            Command::GitCommitDraft => "commit what is staged, with a message the model drafted",
            Command::GitBrowse => {
                "another branch, a tag or a commit in the other panel, read only, not checked out"
            }
            Command::AiExplain => {
                "ask the model what the marked block or the screen is, or why the last command failed"
            }
            Command::AiRewrite => "rewrite the marked block as told in words: the model's version as a diff, applied on Enter",
            Command::AiRename => "rename what is selected from words: the model's pattern, previewed in the multi-rename dialog",
            Command::AiFind => "find files from words: the model's answer fills the find dialog, and nothing is searched until OK",
            Command::AiLocalOnly => "ask only the AI services on this machine: on or off",
            Command::AiRedact => {
                "mask keys, tokens and passwords in what is sent to the model: on or off"
            }
            Command::ToolSysLog => "the system log, the latest entries, in the viewer",
            Command::ToolAi => "the AI services: add, change, remove, choose the one asked",
            Command::ToolTrash => "the wastebasket as a panel: put back, or delete for good",
            Command::ToolTrashEmpty => "delete everything in the wastebasket for good",
            Command::ToolGrab => "copy a piece of the screen as it stands",
            Command::ToolSyncDirs => "make the two directories hold the same thing",
            Command::ToolSyncSaved => "the synchronisations saved under a name, to run again",
            Command::ToolCompareContents => "compare them by what is in the files",
            Command::ToolDiff => "the two files under the cursors, side by side",
            Command::ToolCalculator => "a calculator, in every base at once",
            Command::ToolTerminal => "a real terminal, with a shell in it",
            Command::ToolFind => "find files, by name or by what is in them",
            Command::ToolFindFolder => "a folder, by name, out of the tree",
            Command::ToolFindSaved => "the searches kept under a name, each one a panel",
            Command::ToolReplace => "replace across the selected files",
            Command::ShellOutputShow => "the panels off, and the screen the commands printed on",
            Command::NetSites => "the stored connections",
            Command::NetSitesImport => "import the sessions in the file under the cursor",
            Command::NetConnect => "connect to a server",
            Command::NetDisconnect => "close this connection",

            Command::ViewerQuit => "close the viewer",
            Command::ViewerWrap => "wrap the long lines, or leave them long",
            Command::ViewerHex => "between the text and the bytes",
            Command::ViewerMarkdown => "between Markdown laid out to be read and its source",
            Command::ViewerTable => "between a tabular file as a table and its source",
            Command::ViewerDecode => "decode an encoded file: base64, UUencode, yEnc and the rest",
            Command::ViewerDecodeSave => "save what was decoded to a file",
            Command::ViewerTableSort => "sort the table by the column the cursor is in",
            Command::ViewerTableFilter => "keep only the table's rows that hold what you type",
            Command::ViewerTableMark => "mark the table row under the cursor, and move down",
            Command::ViewerTableMarkUp => "mark the table row under the cursor, and move up",
            Command::ViewerTableCopy => "the marked rows of the table onto the clipboard",
            Command::ViewerTableHeader => "the table's first line is its heading, or data",
            Command::ViewerTableSheetNext => "the next sheet of the workbook",
            Command::ViewerTableSheetPrev => "the sheet before in the workbook",
            Command::ViewerDbfEdit => "type a new value over a cell of a dBase table",
            Command::ViewerDbfAppend => "append an empty record to a dBase table",
            Command::ViewerDbfDelete => "delete the record of a dBase table, or recall it",
            Command::ViewerDbfPack => "take the deleted records out of a dBase table for good",
            Command::ViewerTableMarkedOnly => "show the marked rows of the table only, or every row again",
            Command::ViewerDbfMemo => "read the whole text of a memo cell of a dBase table",
            Command::ViewerDbfSums => "sum the numeric columns of a dBase table over the marked rows",
            Command::ViewerDbfCodepage => "the next code page for a dBase table that names none",
            Command::ViewerDbfDeleteMarked => "delete the marked records of a dBase table",
            Command::ViewerDbfRecallMarked => "recall the marked records of a dBase table",
            Command::ViewerDbfExport => "export the marked rows of a dBase table to a new CSV or DBF file",
            Command::ViewerModeNext => "the next way of reading this file",
            Command::ViewerSearch => "search: what, as what, and which way",
            Command::ViewerSearchNext => "the next hit",
            Command::ViewerSearchPrev => "the hit before",
            Command::ViewerGoto => "go to an offset or a percentage",
            Command::ViewerCodepageNext => "read the bytes as another encoding",
            Command::ViewerCodepageList => "the code pages, as a list",
            Command::ViewerFollow => "follow the file as it grows",
            Command::ViewerLeft => "left, or eight bytes narrower in hex",
            Command::ViewerRight => "right, or eight bytes wider in hex",
            Command::ViewerUndoPosition => "back to where you were reading",
            Command::ViewerShiftBack => "shift the bytes one back",
            Command::ViewerShiftForward => "shift the bytes one on",
            Command::ViewerBytesLess => "fewer bytes to the row",
            Command::ViewerBytesMore => "more bytes to the row",
            Command::ViewerFollowBranch => "follow the jump under the cursor",
            Command::ViewerBack => "back from the jump you followed",
            Command::ViewerStructure => "the file's own structure, beside it",
            Command::ViewerChromeKeyBar => "take the key bar away, or put it back",
            Command::ViewerChromeStatus => "take the top line away, or put it back",
            Command::ViewerChromeScrollbar => "the scrollbar, on or off",
            Command::ViewerPaneNext => "move between the file and its structure",
            Command::ViewerDisasm => "read the bytes as instructions",
            Command::ViewerToEditor => "open the same place in the editor",
            Command::ViewerNextFile => "the next file of the panel",
            Command::ViewerPrevFile => "the file before",
            Command::ViewerToPanel => "make the panel catch up with what you are reading",
            Command::ViewerDecompile => "decompile, where a tool for it exists",
            Command::ViewerFilter => "read the output of a command instead of the file",
            Command::ViewerBlame => "who changed each line of the file, and when (git blame)",
            Command::ViewerPlay => "play the sound, or pause it (ffplay or mpv)",
            Command::ViewerStop => "stop the sound",

            Command::EditorQuit => "close the editor",
            Command::EditorSave => "save",
            Command::EditorSaveAs => "save under another name",
            Command::EditorSaveQuit => "save and leave",
            Command::EditorReload => "read the file again, losing the changes",
            Command::EditorUndo => "undo",
            Command::EditorRedo => "redo",
            Command::EditorSearch => "search: what, as what, and which way",
            Command::EditorSearchNext => "the next hit",
            Command::EditorSearchPrev => "the hit before",
            Command::EditorReplace => "replace",
            Command::EditorGoto => "go to a line",
            Command::EditorSelectAll => "mark the whole file",
            Command::EditorToViewer => "open the same place in the viewer",
            Command::EditorHexToggle => "between the text and the bytes",
            Command::EditorBlockMark => "start or end a marked block",
            Command::EditorBlockOps => "what can be done with the marked bytes",
            Command::EditorAssemble => "assemble an instruction over the bytes",
            Command::EditorCopy => "copy the block",
            Command::EditorCut => "cut the block",
            Command::EditorPaste => "paste",
            Command::EditorDeleteLine => "delete this line",
            Command::EditorDuplicateLine => "duplicate this line",
            Command::EditorMatchBracket => "go to the bracket that matches this one",
            Command::EditorJoinLine => "join the next line to this one",
            Command::EditorSortLines => "sort the lines of the block",
            Command::EditorUniqueLines => "drop the lines of the block that repeat one above",
            Command::EditorReverseLines => "the lines of the block in the opposite order",
            Command::EditorNumberLines => "number the lines of the block from 1",
            Command::EditorTrimTrailing => "take the blanks off the end of every line",
            Command::EditorComplete => "finish the word with another one in the file",
            Command::EditorDeleteMatching => {
                "take out the lines that match a pattern (or, with !, that don't)"
            }
            Command::EditorCharMap => "a character to insert, from a list",
            Command::EditorReplaceTemplates => "a kept or recent replacement, to run again",
            Command::EditorMoveLineUp => "move this line up",
            Command::EditorMoveLineDown => "move this line down",
            Command::EditorIndent => "indent the block",
            Command::EditorShiftRight => "move the block or the line one indent right",
            Command::EditorAppend => "add the block to the clipboard",
            Command::EditorLiteral => "insert the next key as itself",
            Command::EditorScreenTop => "the cursor to the first line on the screen",
            Command::EditorScreenBottom => "the cursor to the last line on the screen",
            Command::EditorOutdent => "take one level of indent off the block",
            Command::EditorDeleteToEnd => "delete to the end of the line",
            Command::EditorDeleteWordLeft => "delete the word before the cursor",
            Command::EditorDeleteWordRight => "delete the word after the cursor",
            Command::EditorToggleReadOnly => "allow changes, or refuse them",
            Command::EditorConvert => "convert the end of line, the BOM or the code page",
            Command::EditorTools => "the editor's own commands, as a list",
            Command::EditorInsertPath => "insert the path of the file being edited",
            Command::EditorInsertName => "insert the name of the file being edited",
            Command::EditorInsertDate => "insert the date and time",
            Command::EditorReflow => "lay the paragraph out again to a width",
            Command::EditorWordPrev => "the previous place the word under the cursor is written",
            Command::EditorWordNext => "the next place the word under the cursor is written",
            Command::EditorSearchIncremental => "search as you type",
            Command::EditorCaseToggle => "swap capitals and small letters in the block",
            Command::EditorCaseTitle => "a capital at the start of every word of the block",
            Command::EditorCaseLower => "the block in lower case",
            Command::EditorCaseUpper => "the block in upper case",
            Command::EditorCase => "change the case of the block, from a list",
            Command::EditorCodec => "encode or decode the block, from a list",
            Command::EditorSyntax => "choose the language the file is coloured as",
            Command::EditorWriteBlock => "write the block to a file",
            Command::EditorInsertFile => "insert a file at the cursor",
            Command::EditorInsertOutput => "insert what a command prints at the cursor",
            Command::FilePrint => "print the file under the cursor, or the selected files",
            Command::ViewerPrint => "print the file being viewed",
            Command::EditorPrint => "print the marked block, or the whole text as it stands",
            Command::ViewerQr => {
                "a QR code of the file, or of a table's marked rows, drawn on the screen"
            }
            Command::EditorQr => {
                "a QR code of the marked block, or of the whole text, drawn on the screen"
            }
            Command::EditorPipe => "run the block, or the whole file, through a command",
            Command::EditorLineNumbers => "number the lines in the margin, or stop",

            Command::PluginCommands => "the commands the plugins provide",
            Command::MacroRecord => "start or stop recording a macro",
            Command::MacroList => "the macros that are recorded",
            Command::AppScreens => "everything that is open",
            Command::AppUpdateCheck => "is there a newer release?",
            Command::AppScreenNext => "the next open screen",
            Command::AppScreenPrev => "the screen before",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every command has to say something, and nothing may say it twice in a way that reads
    /// like a copy-and-paste left unfinished.
    #[test]
    fn every_command_says_what_it_does() {
        for cmd in Command::all() {
            let text = cmd.describe();
            assert!(!text.is_empty(), "{} says nothing", cmd.id());
            assert!(
                text.chars().next().is_some_and(|c| c.is_lowercase()),
                "{}: `{text}` should read as the end of a sentence, in lower case",
                cmd.id()
            );
            assert!(
                !text.ends_with('.'),
                "{}: `{text}` is a clause, not a sentence",
                cmd.id()
            );
        }
    }

    #[test]
    fn a_command_with_an_argument_describes_that_argument() {
        assert_eq!(
            Command::PanelSortBy(SortKey::Size).describe(),
            "sort by size"
        );
        assert_ne!(
            Command::PanelToggle(Side::Left).describe(),
            Command::PanelToggle(Side::Right).describe()
        );
        assert_ne!(
            Command::PanelSplit(-1).describe(),
            Command::PanelSplit(1).describe()
        );
    }
}
