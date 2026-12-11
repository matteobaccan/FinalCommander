use std::collections::HashMap;

use std::sync::Arc;

use fcmd_core::sort::SortGroups;
use fcmd_core::SortKey;
use fcmd_core::{Entry, EntryId, EntryKind, Listing, Selection, Sort, VPath, ViewMode};

/// A panel made of a list somebody handed us rather than of a directory: find results,
/// `panelize`, and later a plugin's own list. The rows are files wherever they live, so the
/// panel cannot work out a path by joining its own directory onto a name — it has to be told,
/// and the map is keyed by entry id because the listing re-sorts under it.
#[derive(Debug, Clone)]
pub struct TempList {
    /// What the panel says it is showing, in its frame.
    pub title: String,
    pub paths: HashMap<EntryId, VPath>,
    /// Which row of the change-drive dialog made this panel, where one did: `:netbox`,
    /// `:processes`, `:temp`. The dialog reads it back to put its cursor on the panel one is
    /// actually looking at, rather than on the drive one happened to be on before.
    pub origin: Option<String>,
}

impl TempList {
    /// One row per path. The id is the hash of the whole path rather than of the name, because
    /// two results of a search are very often the same name in different directories.
    pub fn new(title: String, items: Vec<(VPath, Entry)>) -> (TempList, Vec<Entry>) {
        let ids = temp_ids(items.iter().map(|(path, _)| path));
        let mut paths = HashMap::with_capacity(items.len());
        let mut entries = Vec::with_capacity(items.len());
        for ((path, mut entry), id) in items.into_iter().zip(ids) {
            entry.id = id;
            paths.insert(entry.id, path);
            entries.push(entry);
        }
        (
            TempList {
                title,
                paths,
                origin: None,
            },
            entries,
        )
    }
}

/// The ids the rows of a list get, in order: the hash of each path, and the next free number
/// after it for a path that is in the list more than once — what changed has a file twice when
/// part of it is staged and part is not, and two rows with one id would be one row to select.
pub fn temp_ids<'a>(paths: impl Iterator<Item = &'a VPath>) -> Vec<EntryId> {
    let mut seen = std::collections::HashSet::new();
    paths
        .map(|path| {
            let mut id = path_hash(path);
            while !seen.insert(id) {
                id = id.wrapping_add(1);
            }
            EntryId::Name(id)
        })
        .collect()
}

fn path_hash(path: &VPath) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.to_string().hash(&mut hasher);
    hasher.finish()
}

/// What a panel is showing (SPEC 02 §7).
///
/// FAR's rule, and ours: all three special kinds live in the *passive* panel, the key that
/// turns one on turns it off again, and what the panel shows follows the other panel's
/// cursor. The special kinds have no rows of their own, so nothing that acts on a selection
/// has anything to act on — which is why the focus goes to the file panel when one opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Content {
    /// Rows: a directory, or a list of files from anywhere.
    #[default]
    Files,
    /// The viewer, on whatever the other panel's cursor is on (`Ctrl+Q`).
    QuickView,
    /// Facts about the device, the directory and the selection (`Ctrl+L`).
    Info,
    /// The directory tree (`Ctrl+T`). The one special kind that takes the focus, because
    /// moving its cursor is how it changes the other panel's directory.
    Tree,
}

/// One panel's state. Pure data plus cursor arithmetic — no I/O, so it is easy to test.
#[derive(Debug, Clone)]
pub struct Panel {
    pub cwd: VPath,
    pub listing: Listing,
    pub cursor: usize,
    pub top: usize,
    pub selection: Selection,
    pub sort: Sort,
    /// The sort groups, which are one list for the whole program: the panel holds a handle
    /// to it so that a rebuild needs nothing passed in. `sort.groups` says whether they are
    /// applied; this is what they are.
    pub groups: Arc<SortGroups>,
    pub view: ViewMode,
    /// The view and sort the panel had before it went into a folder that keeps its own
    /// (`panel.remember_view`): what comes back on leaving for one that does not.
    pub base_look: Option<(ViewMode, SortKey, bool)>,
    pub show_hidden: bool,
    /// Which code page the *names* in this panel are read as (SPEC 02 §6b).
    ///
    /// `None`, which is the default, means the system's own answer: on Unix the bytes are
    /// taken as UTF-8 and anything that is not becomes a replacement character. A page set
    /// here is for a directory that came off another machine — a tree copied from a Russian
    /// Windows, a zip unpacked without its code page — where those bytes *are* a name, in
    /// CP866 or CP1251, and the question marks are ours rather than the filesystem's.
    ///
    /// Only what is on the screen changes. The real path of each row is kept beside it and
    /// that is what is opened, copied and renamed, so a panel showing a readable name still
    /// works on the file the system has.
    pub name_page: Option<fcmd_view::Codepage>,
    /// The real path of each row, where [`Panel::name_page`] has made the name on the screen
    /// something the filesystem would not recognise. `None` when no page is set, which is the
    /// usual case and costs nothing.
    real_paths: Option<HashMap<EntryId, VPath>>,
    /// What was typed in the filter bar, for the status line.
    pub filter: Option<String>,
    /// The same thing compiled. Both are set together, or neither is.
    pub filter_set: Option<fcmd_core::filter::Filter>,
    pub history: Vec<VPath>,
    pub history_pos: usize,
    pub generation: u64,
    pub loading: bool,
    pub error: Option<String>,
    pub message: Option<String>,
    /// A name to put the cursor on when the next listing arrives — `goto:` asks for this, and
    /// the read it waits for has not happened yet.
    pub want_cursor: Option<String>,
    /// The device this directory is on, as the last read reported it: what is free, what it
    /// holds in all, and how big its allocation unit is. `None` where the platform or the
    /// provider cannot say — a server reports nothing of the sort.
    pub disk: Option<fcmd_platform::Disk>,
    /// What this directory is sitting on: the filesystem's name and how it was mounted, which
    /// is the other half of "where am I" and the usual reason a write is refused. Read once
    /// per directory, and only while something on screen is asking (SPEC 02 §9).
    pub mount: Option<fcmd_platform::Mount>,
    /// The git repository this directory is in, as its own files say: the branch, the commit,
    /// whether a merge or a rebase is halfway through, and how much differs from the index.
    pub git: Option<fcmd_core::git::Repo>,
    /// Columns the name column is scrolled by, for names wider than it.
    pub name_scroll: usize,
    /// Set when this panel is a list rather than a directory.
    pub temp: Option<TempList>,
    /// What this panel shows: rows, or one of the special kinds.
    pub content: Content,
    /// What this panel's tab is called, if it was given a name. A tab is a panel
    /// (`crate::tabs`), so what the tab remembers is what the panel remembers.
    pub name: Option<String>,
    /// A locked tab stays on its directory: it is how a tab becomes a place one keeps rather
    /// than a place one is passing through.
    pub locked: bool,
    /// Who each row belongs to — by name, to the user and the group — for the owners view.
    ///
    /// Empty until that view is the one on screen: finding out costs a lookup per file, and
    /// on Windows a call into the security API, so a worker fills it in when the mode is
    /// chosen and the read that follows it clears it again (SPEC 02 §3).
    pub owners: std::collections::HashMap<String, (String, String)>,
    /// What this directory's own `descript.ion` says about its files (SPEC 02 §9), read by a
    /// worker while a view that shows it is on screen. Empty everywhere else.
    pub descriptions: fcmd_core::descriptions::Descriptions,
    /// How many names each file has, counted by a worker while the links view is on screen
    /// (SPEC 02 §3). Empty everywhere else, as the owners are.
    pub links: std::collections::HashMap<String, u64>,
    /// Where each row stands in its git repository, by name (the `git` column and sort key).
    pub git_status: std::collections::HashMap<String, String>,
    /// What the plugins' columns say about the rows, by column and name (SPEC 08 §1d):
    /// `None` while the program has been asked and has not answered. Filled only while a
    /// view that draws such a column is on screen.
    pub plugin_cells: std::collections::HashMap<(u8, String), Option<String>>,
    /// Raised when the rows change, so that a worker still asking a plugin about the old
    /// ones stops at the next file instead of running the program for nobody.
    pub plugin_cancel: Arc<std::sync::atomic::AtomicBool>,
    /// The marks of the directories left for an archive inside them, by name, outermost
    /// first: coming back out finds them as they were (the author, 11 December 2026). Going
    /// anywhere that is neither inside those archives nor back to their directory drops them.
    pub kept_marks: Vec<(VPath, Vec<std::ffi::OsString>)>,
}

impl Panel {
    pub fn new(cwd: VPath, sort: Sort, view: ViewMode, show_hidden: bool) -> Self {
        Panel {
            history: vec![cwd.clone()],
            cwd,
            listing: Listing::default(),
            cursor: 0,
            top: 0,
            selection: Selection::default(),
            sort,
            groups: Arc::new(SortGroups::default()),
            descriptions: Default::default(),
            links: Default::default(),
            git_status: Default::default(),
            plugin_cells: Default::default(),
            plugin_cancel: Default::default(),
            kept_marks: Vec::new(),
            view,
            base_look: None,
            show_hidden,
            name_page: None,
            real_paths: None,
            filter: None,
            filter_set: None,
            want_cursor: None,
            disk: None,
            mount: None,
            git: None,
            name_scroll: 0,
            temp: None,
            content: Content::default(),
            name: None,
            locked: false,
            owners: std::collections::HashMap::new(),
            history_pos: 0,
            generation: 0,
            loading: true,
            error: None,
            message: None,
        }
    }

    pub fn current(&self) -> Option<&Entry> {
        self.listing.row(self.cursor)
    }

    /// The rows are new: what the plugins said about the old ones is not about these, and
    /// whoever is still asking about them can stop.
    pub fn forget_plugin_cells(&mut self) {
        self.plugin_cells.clear();
        self.plugin_cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.plugin_cancel = Default::default();
    }

    /// Hand the panel the sort groups the program was started with.
    pub fn with_groups(mut self, groups: &Arc<SortGroups>) -> Self {
        self.groups = groups.clone();
        self
    }

    pub fn rebuild(&mut self) {
        // Sorting by description or by owner reads what the workers put beside the listing.
        // The two maps are keyed by name, and they are cloned rather than borrowed because
        // the listing is being sorted through `&mut self.listing` at the same moment; both
        // are small — one entry per row of one directory — and this happens only for the two
        // keys that ask (SPEC 02 §4).
        if self.sort.needs_side() {
            let (descriptions, owners, git) = (
                self.descriptions.clone(),
                self.owners.clone(),
                self.git_status.clone(),
            );
            let side = move |e: &fcmd_core::Entry| -> (String, String, String) {
                let name = e.name_str();
                (
                    descriptions.get(&name).unwrap_or("").to_string(),
                    owners
                        .get(name.as_ref())
                        .map(|(user, _)| user.clone())
                        .unwrap_or_default(),
                    git.get(name.as_ref()).cloned().unwrap_or_default(),
                )
            };
            self.listing.rebuild_with(
                self.sort,
                self.show_hidden,
                self.filter_set.as_ref(),
                &self.selection,
                &self.groups,
                Some(&side),
            );
            self.clamp();
            return;
        }
        self.listing.rebuild(
            self.sort,
            self.show_hidden,
            self.filter_set.as_ref(),
            &self.selection,
            &self.groups,
        );
        self.clamp();
    }

    /// Sort the listing again, keeping the cursor on the file it is on.
    ///
    /// What `rebuild` alone would do is keep the cursor on its *row*, and a row is a
    /// different file once the order has changed — which is what happens when the
    /// descriptions or the owners a sort was waiting for arrive.
    pub fn resort(&mut self) {
        let keep = self.current().map(|e| e.name_str().into_owned());
        self.rebuild();
        if let Some(row) = keep.and_then(|name| self.listing.row_of_name(&name)) {
            self.cursor = row;
        }
        self.clamp();
    }

    /// Read the names of a fresh listing in this panel's code page, in place.
    ///
    /// The real path of each row is taken *first*, from the bytes the filesystem gave, and
    /// comes back to be kept beside the listing; then the name on the row becomes the text
    /// those bytes mean in that page. A name that already reads as UTF-8 and comes out of the
    /// page unchanged is left alone and gets no entry in the map, so a directory of ordinary
    /// names costs an allocation nobody keeps.
    ///
    /// `None` when there is no page set, which is the usual case: the names are then whatever
    /// the system said they were, as they always were.
    ///
    /// Unix only. A name on Windows is already UTF-16 — there are no bytes to read a second
    /// way — and the menu says so there rather than offering a page that would do nothing.
    fn read_names(&self, entries: &mut [Entry]) -> Option<HashMap<EntryId, VPath>> {
        let page = self.name_page?;
        if !cfg!(unix) {
            return None;
        }
        let mut real = HashMap::new();
        for entry in entries.iter_mut() {
            if entry.kind == EntryKind::Parent {
                continue;
            }
            let Some(bytes) = os_bytes(&entry.name) else {
                continue;
            };
            let text = page.decode(bytes);
            if text.as_bytes() == bytes {
                continue;
            }
            real.insert(entry.id, self.cwd.join(&entry.name));
            entry.name = std::ffi::OsString::from(text);
        }
        Some(real)
    }

    /// Replace the listing after a read, keeping the cursor on the same name when possible.
    pub fn set_listing(&mut self, mut entries: Vec<Entry>, generation: u64) {
        let keep = self.current().map(|e| e.name_str().into_owned());
        // Where the cursor was standing, for the case where the name it was on has gone.
        // Entering a directory sets this to zero first (`go`), so it is the top of the list
        // there and the row one was on here.
        let here = self.cursor;
        self.real_paths = self.read_names(&mut entries);
        self.listing = Listing::new(entries, generation);
        self.selection.retain_existing(&self.listing);
        // Back in a directory left for an archive in it: its marks again, on the names that
        // are still there.
        let here_now = self.cwd.normalised();
        if let Some(at) = self.kept_marks.iter().position(|(dir, _)| *dir == here_now) {
            let (_, names) = self.kept_marks.remove(at);
            for entry in &self.listing.entries {
                if entry.kind != EntryKind::Parent && names.contains(&entry.name) {
                    self.selection.set(entry.id, true);
                }
            }
        }
        self.rebuild();
        // A name somebody asked for wins over the one we were on, once.
        let wanted = self.want_cursor.take();
        // And when neither name is in the new listing — the file under the cursor was just
        // deleted, or renamed out of the filter — the *row* is kept rather than the top of
        // the list: what one does after deleting a file is look at the next one, and being
        // thrown back to `..` means scrolling down to where one was. `clamp` pulls the row
        // back in when the listing got shorter than it.
        self.cursor = wanted
            .and_then(|name| self.listing.row_of_name(&name))
            .or_else(|| keep.and_then(|name| self.listing.row_of_name(&name)))
            .unwrap_or(here);
        self.loading = false;
        self.error = None;
        self.clamp();
    }

    /// How many entries fit on screen, given the rows available and the view mode.
    pub fn capacity(&self, rows: usize, columns: usize) -> usize {
        match self.view {
            ViewMode::Brief | ViewMode::Wide => rows * columns.max(1),
            _ => rows,
        }
        .max(1)
    }

    pub fn move_cursor(&mut self, delta: isize) {
        let len = self.listing.len();
        if len == 0 {
            self.cursor = 0;
            return;
        }
        let next = self.cursor as isize + delta;
        self.cursor = next.clamp(0, len as isize - 1) as usize;
    }

    pub fn cursor_to(&mut self, row: usize) {
        let len = self.listing.len();
        self.cursor = if len == 0 { 0 } else { row.min(len - 1) };
    }

    /// Keep the cursor inside the listing and the view scrolled onto the cursor.
    pub fn clamp(&mut self) {
        let len = self.listing.len();
        if len == 0 {
            self.cursor = 0;
            self.top = 0;
            return;
        }
        self.cursor = self.cursor.min(len - 1);
    }

    pub fn scroll_into_view(&mut self, rows: usize, columns: usize) {
        let cap = self.capacity(rows, columns);
        if self.cursor < self.top {
            self.top = self.cursor;
        } else if self.cursor >= self.top + cap {
            self.top = self.cursor + 1 - cap;
        }
        let len = self.listing.len();
        if len <= cap {
            self.top = 0;
        } else if self.top + cap > len {
            self.top = len - cap;
        }
        // In brief view the top must stay on a column boundary, or rows shuffle while scrolling.
        if matches!(self.view, ViewMode::Brief | ViewMode::Wide) && rows > 0 {
            self.top -= self.top % rows;
        }
    }

    /// Change directory, recording history. `push_history` is false when walking history.
    ///
    /// A locked tab refuses, and says so by returning `false`: the caller has a status line
    /// to put the reason in, and this has nothing but the panel.
    pub fn go(&mut self, path: VPath, push_history: bool) -> bool {
        if self.locked && path.normalised() != self.cwd.normalised() {
            return false;
        }
        if push_history && path != self.cwd {
            self.history.truncate(self.history_pos + 1);
            self.history.push(path.clone());
            self.history_pos = self.history.len() - 1;
        }
        // Into an archive from here: this directory's marks are kept for the way back out.
        // Anywhere else, the ones kept for a directory this is not inside are let go.
        let entering = path.depth() > self.cwd.depth() && self.temp.is_none();
        if entering && !self.selection.is_empty() {
            let names = self
                .listing
                .entries
                .iter()
                .filter(|e| self.selection.contains(e.id))
                .map(|e| e.name.clone())
                .collect();
            self.kept_marks.push((self.cwd.normalised(), names));
        }
        let target = path.normalised();
        if !target.in_container() {
            self.kept_marks.retain(|(dir, _)| *dir == target);
        }
        self.cwd = path;
        self.temp = None;
        self.cursor = 0;
        self.top = 0;
        self.filter = None;
        self.filter_set = None;
        self.name_scroll = 0;
        self.disk = None;
        self.mount = None;
        self.git = None;
        self.selection.clear();
        self.loading = true;
        self.listing = Listing::default();
        true
    }

    pub fn history_back(&mut self) -> Option<VPath> {
        if self.history_pos == 0 {
            return None;
        }
        self.history_pos -= 1;
        Some(self.history[self.history_pos].clone())
    }

    pub fn history_forward(&mut self) -> Option<VPath> {
        if self.history_pos + 1 >= self.history.len() {
            return None;
        }
        self.history_pos += 1;
        Some(self.history[self.history_pos].clone())
    }

    /// Where a row's file actually is. For a directory panel that is the panel's own path with
    /// the name on the end; for a list panel it is whatever the list said, which is the whole
    /// reason this method exists rather than `cwd.join(name)` spread across the program.
    pub fn path_of(&self, e: &Entry) -> VPath {
        if let Some(list) = &self.temp {
            return list
                .paths
                .get(&e.id)
                .cloned()
                .unwrap_or_else(|| self.cwd.join(&e.name));
        }
        // A name read in another code page is not the name the filesystem has: the real one
        // was kept when the listing arrived, and this is the only way back to it.
        if let Some(real) = self.real_paths.as_ref().and_then(|m| m.get(&e.id)) {
            return real.clone();
        }
        self.cwd.join(&e.name)
    }

    /// The path under the cursor, if the cursor is on something addressable.
    pub fn current_path(&self) -> Option<VPath> {
        let e = self.current()?;
        (e.kind != EntryKind::Parent).then(|| self.path_of(e))
    }

    /// Become a list of files rather than a directory. The paths are kept beside the rows, so
    /// sorting, selecting, copying and deleting all work on the real files.
    pub fn set_temp(&mut self, title: String, items: Vec<(VPath, Entry)>, generation: u64) {
        let (list, entries) = TempList::new(title, items);
        self.temp = Some(list);
        self.selection.clear();
        self.filter = None;
        self.filter_set = None;
        self.name_scroll = 0;
        self.set_listing(entries, generation);
    }

    /// Say which row of the change-drive dialog this panel came from, so the dialog can find
    /// its way back to it.
    pub fn set_temp_origin(&mut self, origin: impl Into<String>) {
        if let Some(list) = &mut self.temp {
            list.origin = Some(origin.into());
        }
    }

    /// That row's value, where this panel came from one.
    pub fn temp_origin(&self) -> Option<&str> {
        self.temp.as_ref()?.origin.as_deref()
    }

    /// Every path the list holds, in listing order: what a re-read starts from.
    pub fn temp_paths(&self) -> Vec<VPath> {
        let Some(list) = &self.temp else {
            return Vec::new();
        };
        (0..self.listing.len())
            .filter_map(|row| self.listing.row(row))
            .filter_map(|e| list.paths.get(&e.id).cloned())
            .collect()
    }

    /// The directory a row *names*, for a drop that lands on it (SPEC 02 §12): the parent
    /// for `..`, the directory itself for a directory, and `None` for anything else — a file
    /// is not somewhere to copy into, and a drop on one means the panel it is in.
    pub fn dir_at(&self, row: usize) -> Option<VPath> {
        let e = self.listing.row(row)?;
        match e.kind {
            EntryKind::Parent => self.cwd.parent().map(|p| p.normalised()),
            EntryKind::Dir | EntryKind::Symlink => Some(self.path_of(e)),
            _ => None,
        }
    }

    /// Target of `Enter` / `Ctrl+PgDn`: `Some(path)` for a directory, `None` for a file.
    pub fn enter_target(&self) -> Option<VPath> {
        let e = self.current()?;
        match e.kind {
            EntryKind::Parent => self.cwd.parent().map(|p| p.normalised()),
            // On a list panel, `Enter` on a file goes to the directory it lives in — the point
            // of a result is to take you there (FAR's temporary panel does the same).
            EntryKind::Dir | EntryKind::Symlink => Some(self.path_of(e)),
            _ if self.temp.is_some() => self.path_of(e).parent().map(|p| p.normalised()),
            _ => None,
        }
    }

    /// First row whose name starts with (then contains) `needle`, from the cursor onwards.
    pub fn find_row(&self, needle: &str, from: usize) -> Option<usize> {
        if needle.is_empty() {
            return None;
        }
        let needle = needle.to_lowercase();
        let len = self.listing.len();
        for pass in 0..2 {
            for i in 0..len {
                let row = (from + i) % len;
                let name = self.listing.row(row)?.name_str().to_lowercase();
                let hit = if pass == 0 {
                    name.starts_with(&needle)
                } else {
                    name.contains(&needle)
                };
                if hit {
                    return Some(row);
                }
            }
        }
        None
    }
}

/// The bytes behind a name, where the system keeps names as bytes.
///
/// `None` on Windows, where a name is UTF-16 and there is no second way to read it. Every
/// `#[cfg]` in this file is this one function, which is what keeps the panel itself free of
/// them.
fn os_bytes(name: &std::ffi::OsStr) -> Option<&[u8]> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(name.as_bytes())
    }
    #[cfg(not(unix))]
    {
        let _ = name;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fcmd_core::{EntryFlags, EntryId};
    use std::ffi::OsString;

    fn entry(name: &str, kind: EntryKind) -> Entry {
        Entry {
            name: OsString::from(name),
            kind,
            size: 1,
            mtime: None,
            btime: None,
            atime: None,
            flags: EntryFlags::empty(),
            id: EntryId::Name(name.bytes().map(u64::from).sum()),
            link_target: None,
        }
    }

    fn panel() -> Panel {
        let mut p = Panel::new(
            VPath::local("/home/mb"),
            Sort::default(),
            ViewMode::Full,
            false,
        );
        p.set_listing(
            vec![
                Entry::parent_entry(),
                entry("docs", EntryKind::Dir),
                entry("alpha.txt", EntryKind::File),
                entry("beta.txt", EntryKind::File),
                entry("gamma.txt", EntryKind::File),
            ],
            1,
        );
        p
    }

    /// After deleting the file under the cursor, the cursor stays on the row it was on —
    /// which is now the file that came after it — rather than falling back to `..`.
    #[test]
    fn a_name_that_has_gone_leaves_the_cursor_on_its_row() {
        let mut p = panel();
        p.cursor_to(3); // beta.txt
        assert_eq!(p.current().unwrap().name_str(), "beta.txt");

        // The listing comes back without it, as it does after a delete.
        p.set_listing(
            vec![
                Entry::parent_entry(),
                entry("docs", EntryKind::Dir),
                entry("alpha.txt", EntryKind::File),
                entry("gamma.txt", EntryKind::File),
            ],
            2,
        );
        assert_eq!(p.cursor, 3);
        assert_eq!(p.current().unwrap().name_str(), "gamma.txt");

        // The last row deleted leaves the cursor on the new last one, not at the top.
        p.set_listing(
            vec![
                Entry::parent_entry(),
                entry("docs", EntryKind::Dir),
                entry("alpha.txt", EntryKind::File),
            ],
            3,
        );
        assert_eq!(p.cursor, 2);
        assert_eq!(p.current().unwrap().name_str(), "alpha.txt");

        // And a name that is still there still wins: the row it moved to is the one.
        p.cursor_to(1);
        p.set_listing(
            vec![
                Entry::parent_entry(),
                entry("aaa.txt", EntryKind::File),
                entry("docs", EntryKind::Dir),
            ],
            4,
        );
        assert_eq!(p.current().unwrap().name_str(), "docs");
    }

    #[test]
    fn cursor_stays_inside_the_listing() {
        let mut p = panel();
        p.move_cursor(-5);
        assert_eq!(p.cursor, 0);
        p.move_cursor(100);
        assert_eq!(p.cursor, 4);
    }

    #[test]
    fn scrolling_follows_the_cursor() {
        let mut p = panel();
        p.cursor_to(4);
        p.scroll_into_view(2, 1);
        assert_eq!(p.top, 3);
        p.cursor_to(0);
        p.scroll_into_view(2, 1);
        assert_eq!(p.top, 0);
    }

    #[test]
    fn brief_view_scrolls_by_whole_columns() {
        let mut p = panel();
        p.view = ViewMode::Brief;
        p.cursor_to(4);
        p.scroll_into_view(2, 2); // 2 rows, 2 columns = 4 visible
        assert_eq!(p.top % 2, 0, "top must stay on a column boundary");
    }

    #[test]
    fn enter_target_handles_parent_dirs_and_files() {
        let mut p = panel();
        p.cursor_to(0);
        assert_eq!(p.enter_target(), Some(VPath::local("/home")));
        p.cursor_to(1);
        assert_eq!(p.enter_target(), Some(VPath::local("/home/mb/docs")));
        p.cursor_to(2);
        assert_eq!(p.enter_target(), None);
    }

    #[test]
    fn history_walks_back_and_forward() {
        let mut p = panel();
        p.go(VPath::local("/home/mb/docs"), true);
        p.go(VPath::local("/home/mb/docs/sub"), true);
        assert_eq!(p.history_back(), Some(VPath::local("/home/mb/docs")));
        assert_eq!(p.history_back(), Some(VPath::local("/home/mb")));
        assert_eq!(p.history_back(), None);
        assert_eq!(p.history_forward(), Some(VPath::local("/home/mb/docs")));
    }

    #[test]
    fn quick_search_prefers_prefixes_then_substrings() {
        let p = panel();
        assert_eq!(p.find_row("be", 0), p.listing.row_of_name("beta.txt"));
        assert_eq!(p.find_row("amma", 0), p.listing.row_of_name("gamma.txt"));
        assert_eq!(p.find_row("zzz", 0), None);
    }

    #[test]
    fn a_reread_keeps_the_cursor_on_the_same_name() {
        let mut p = panel();
        p.cursor_to(3); // beta.txt
        let before = p.current().unwrap().name_str().into_owned();
        p.set_listing(
            vec![
                Entry::parent_entry(),
                entry("docs", EntryKind::Dir),
                entry("alpha.txt", EntryKind::File),
                entry("beta.txt", EntryKind::File),
                entry("new.txt", EntryKind::File),
            ],
            2,
        );
        assert_eq!(p.current().unwrap().name_str(), before);
    }

    /// Marks made here, an archive entered and left: the marks are there again, on the names
    /// that still are. Somewhere else entirely, they are forgotten.
    #[test]
    fn the_marks_are_back_after_a_visit_to_an_archive() {
        let mut p = panel();
        let listing = p.listing.clone();
        for name in ["alpha.txt", "gamma.txt"] {
            let id = listing.entries.iter().find(|e| e.name == name).unwrap().id;
            p.selection.set(id, true);
        }
        let home = p.cwd.clone();
        let relist = |p: &mut Panel, generation| {
            p.set_listing(
                vec![
                    Entry::parent_entry(),
                    entry("docs", EntryKind::Dir),
                    entry("alpha.txt", EntryKind::File),
                    entry("beta.txt", EntryKind::File),
                    entry("gamma.txt", EntryKind::File),
                ],
                generation,
            )
        };
        let marked = |p: &Panel| {
            let mut names: Vec<String> = p
                .listing
                .entries
                .iter()
                .filter(|e| p.selection.contains(e.id))
                .map(|e| e.name_str().into_owned())
                .collect();
            names.sort();
            names
        };

        let archive = home.join("pack.zip").enter("/");
        p.go(archive.clone(), true);
        assert!(p.selection.is_empty());
        p.set_listing(vec![entry("inner.txt", EntryKind::File)], 2);
        p.go(archive.with_inner("/sub"), true);
        p.set_listing(vec![entry("deeper.txt", EntryKind::File)], 3);
        p.go(home.clone(), true);
        relist(&mut p, 4);
        assert_eq!(marked(&p), ["alpha.txt", "gamma.txt"]);
        assert!(p.kept_marks.is_empty());

        // Into the archive again, then out to another directory: nothing comes back later.
        p.go(archive, true);
        p.go(VPath::local("/tmp"), true);
        p.set_listing(vec![entry("other.txt", EntryKind::File)], 5);
        p.go(home, true);
        relist(&mut p, 6);
        assert!(marked(&p).is_empty());
    }

    #[test]
    fn changing_directory_clears_selection_and_filter() {
        let mut p = panel();
        p.selection
            .select_all(&p.listing.clone(), fcmd_core::MaskScope::FilesAndDirs);
        p.filter = Some("txt".into());
        p.go(VPath::local("/tmp"), true);
        assert!(p.selection.is_empty());
        assert!(p.filter.is_none());
        assert!(p.loading);
    }
}
