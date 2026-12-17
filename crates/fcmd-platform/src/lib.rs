//! The handful of answers the standard library does not have.
//!
//! How much room is left on a device, how big its clusters are, how much memory the machine
//! has: a file manager has to show all three and `std` exposes none of them. Each platform
//! has its own call — `statvfs`, `GetDiskFreeSpaceEx`, `sysctl`, `/proc/meminfo` — and this
//! crate is the one place that makes them, so that the rest of the workspace can stay free of
//! `unsafe` and of `#[cfg]`.
//!
//! Everything here answers `Option`: a device that will not say, a platform that has no such
//! call, a path that has gone away. A file manager that guesses at these numbers is worse than
//! one that leaves the line blank, because a wrong free-space figure is the one a copy is
//! planned against.

pub mod copy;
pub mod device;
pub mod eventlog;
mod mount;
pub mod process;
mod programs;
pub mod pty;
#[cfg(feature = "registry")]
pub mod regfile;
#[cfg(feature = "registry")]
pub mod registry;
pub mod service;
mod socket;
pub mod startup;
#[cfg(unix)]
mod unix;
mod volume;
#[cfg(windows)]
mod windows;
pub mod xattr;
pub mod zone;

pub use copy::{have_system_copy, system_copy};
pub use device::{geometry, is_device_path, Geometry};
pub use eventlog::{EventLevel, EventLogError, LogEvent};
pub use mount::{max_file_size, mount_of, Mount};
pub use process::{details, kill, processes, Details, Process};
pub use programs::{programs, Program};
pub use service::{
    control, services, Service, ServiceAction, ServiceError, ServiceStart, ServiceState,
};
pub use socket::{sockets, Socket};
pub use startup::{remove_startup, set_startup, startup, Startup, StartupError, StartupWhere};
pub use volume::{drive_kind, volume, Volume, VolumeKind};

use std::path::Path;

/// What a device has, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disk {
    /// Everything on it, used and free.
    pub total: u64,
    /// What an ordinary user may still write. Not the same as "unused": a Unix keeps a
    /// reserve only root can touch, and it is not room anybody else can plan a copy against.
    pub free: u64,
    /// The allocation unit: the smallest number of bytes a file can take. Zero when the
    /// platform will not say.
    pub cluster: u64,
}

/// What the machine has, in bytes. `available` is what could be given to a program now,
/// which is not the same as unused — a page cache that can be dropped counts as available —
/// and is `None` where the platform does not offer the figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub total: u64,
    pub available: Option<u64>,
}

/// The device a local path is on. `None` for a path that is not local, has gone away, or sits
/// on something that does not answer.
pub fn disk(path: &Path) -> Option<Disk> {
    #[cfg(unix)]
    {
        unix::disk(path)
    }
    #[cfg(windows)]
    {
        windows::disk(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        None
    }
}

/// Who a file belongs to, as names rather than numbers — what a panel row has room for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Owner {
    pub user: String,
    pub group: String,
}

/// What a run of `owner` calls learns on the way, so that it is learned once.
///
/// A directory listing is nearly always one or two accounts repeated, and turning an id or a
/// SID into a name can mean a directory server on the other side of a network. The cache is
/// handed in rather than kept in a static: the caller — one worker reading one directory —
/// owns it, which keeps this crate free of state and of locks.
#[derive(Debug, Default)]
pub struct OwnerCache {
    /// Unix: user ids to names.
    pub users: std::collections::HashMap<u32, String>,
    /// Unix: group ids to names.
    pub groups: std::collections::HashMap<u32, String>,
    /// Windows: SIDs, as text, to `DOMAIN\name`.
    pub sids: std::collections::HashMap<String, String>,
}

/// The number a user name stands for, and the same for a group — the two halves of what the
/// attributes dialog's owner row was typed as.
///
/// `None` everywhere but Unix, and the dialog does not offer the row there: ownership on
/// Windows is an entry in a security descriptor rather than a pair of numbers, and handing a
/// file to somebody else needs a privilege the shell's own property sheet asks for properly.
pub fn user_id(name: &str) -> Option<u32> {
    #[cfg(unix)]
    {
        unix::user_id(name)
    }
    #[cfg(not(unix))]
    {
        let _ = name;
        None
    }
}

pub fn group_id(name: &str) -> Option<u32> {
    #[cfg(unix)]
    {
        unix::group_id(name)
    }
    #[cfg(not(unix))]
    {
        let _ = name;
        None
    }
}

/// Hand a local file to somebody else. `None` for either half leaves that half as it is.
///
/// Unix only, for the reason above; everywhere else this says so rather than reporting a
/// success nothing performed.
pub fn set_owner(path: &Path, uid: Option<u32>, gid: Option<u32>) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        unix::set_owner(path, uid, gid)
    }
    #[cfg(not(unix))]
    {
        let _ = (path, uid, gid);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "this system has no owner to set",
        ))
    }
}

/// Who a local file belongs to. `None` for a path that has gone away, a filesystem that
/// carries no ownership at all, or a platform with no way to ask.
pub fn owner(path: &Path, cache: &mut OwnerCache) -> Option<Owner> {
    #[cfg(unix)]
    {
        unix::owner(path, cache)
    }
    #[cfg(windows)]
    {
        windows::owner(path, cache)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (path, cache);
        None
    }
}

/// How many names a file has: its hard-link count (FAR's links view, `Ctrl+9`).
///
/// One for an ordinary file, two or more for one that is in two directories at once, and a
/// number that nobody can read as "wasted space" — a hundred copies of a file that is really
/// one file take the room of one. `None` for a path that has gone away or a platform that
/// does not keep the count.
///
/// The link of a symbolic link is counted, not what it points at: the row on the screen is
/// the link, as it is everywhere else in a listing.
pub fn links(path: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::symlink_metadata(path).ok().map(|m| m.nlink())
    }
    #[cfg(windows)]
    {
        windows::links(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        None
    }
}

/// What the machine has. `None` where there is no way to ask.
pub fn memory() -> Option<Memory> {
    #[cfg(unix)]
    {
        unix::memory()
    }
    #[cfg(windows)]
    {
        windows::memory()
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// The modifier keys held down at this moment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldKeys {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

/// Which modifiers are held down, where the terminal cannot say so itself.
///
/// A terminal that speaks the keyboard protocol reports Shift, Ctrl and Alt going down on
/// their own, and the key bar changes with them; the Windows console never does. There they
/// are read from the keyboard — but only while this console's window is the one in front,
/// so that holding Shift in another program changes nothing here. `None` on every other
/// platform, and while another window has the keyboard.
pub fn held_keys() -> Option<HeldKeys> {
    #[cfg(windows)]
    {
        windows::held_keys()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// `Alt+F9`, FAR's toggle of the window size: maximise the window the program runs in, or
/// give it back the size it had. `Some(true)` when it is now maximised, `Some(false)` when it
/// was put back; `None` where there is no window this program can reach — every platform but
/// Windows, where the terminal is asked instead with a control sequence (`fcmd-tui`).
pub fn toggle_window_size() -> Option<bool> {
    #[cfg(windows)]
    {
        windows::toggle_window_size()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// What became of a request for a larger or smaller font.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStep {
    /// The console's font is now this many pixels high.
    Set(u16),
    /// The console is ours to change and would not take the size.
    Refused,
    /// The window belongs to a terminal that keeps its font to itself — Windows Terminal,
    /// whose own zoom is the only way — or there is no console at all.
    Terminal,
    /// Not Windows: there is no console to change, and the terminal is asked instead with a
    /// control sequence (`fcmd-tui`), which some honour and most ignore.
    Asked,
}

/// `Ctrl++`, `Ctrl+-` and `Ctrl+Alt+0`: the console's font a step larger, a step smaller, or
/// back to the one it had when the program started. Only the old Windows console host lets
/// a program do this; see [`FontStep`] for the rest.
pub fn font_step(by: i8) -> FontStep {
    #[cfg(windows)]
    {
        windows::font_step(by)
    }
    #[cfg(not(windows))]
    {
        let _ = by;
        FontStep::Asked
    }
}

/// The next height on the way up or down from `now`: the sizes the console's own dialog
/// offers, so a step lands on one a person could also have picked there. `0` is the height
/// the program started with.
pub fn next_font_height(now: u16, by: i8, first: u16) -> u16 {
    const HEIGHTS: [u16; 17] = [
        6, 8, 10, 12, 14, 16, 18, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72,
    ];
    match by {
        0 => first,
        by if by > 0 => HEIGHTS.iter().copied().find(|&h| h > now).unwrap_or(now),
        _ => HEIGHTS
            .iter()
            .rev()
            .copied()
            .find(|&h| h < now)
            .unwrap_or(now),
    }
}

/// What the console has for the keyboard reader, asked before the terminal library reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleKey {
    /// Nothing arrived in the time given.
    Nothing,
    /// Something did, and it is the terminal library's to read as usual.
    Other,
    /// The keypad's `Clear` — the 5 with Num Lock off, FAR's `Ctrl+Clear` — taken off the
    /// console here, with the modifiers held, because the terminal library drops it: it has
    /// no character and no name there.
    Clear(HeldKeys),
}

/// Wait up to `wait` for console input and take a keypad `Clear` off it if that is what came
/// (issue 45). On every platform but Windows there is no console to ask, and the answer is
/// [`ConsoleKey::Other`] at once: the terminal library reads as it always did.
pub fn console_key(wait: std::time::Duration) -> ConsoleKey {
    #[cfg(windows)]
    {
        windows::console_key(wait)
    }
    #[cfg(not(windows))]
    {
        let _ = wait;
        ConsoleKey::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_step_lands_on_the_next_size_the_console_offers() {
        assert_eq!(next_font_height(16, 1, 16), 18);
        assert_eq!(next_font_height(16, -1, 16), 14);
        // A size between two of the list goes to the nearer one in the direction asked.
        assert_eq!(next_font_height(15, 1, 16), 16);
        assert_eq!(next_font_height(15, -1, 16), 14);
        // At either end it stays, and zero is the size the program started with.
        assert_eq!(next_font_height(72, 1, 16), 72);
        assert_eq!(next_font_height(6, -1, 16), 6);
        assert_eq!(next_font_height(40, 0, 16), 16);
    }

    /// The owner of a file this test has just written is whoever is running the test, and the
    /// cache has learned one name by the time the second file is asked about.
    #[test]
    fn a_file_belongs_to_somebody_and_the_name_is_learned_once() {
        let dir = std::env::temp_dir().join(format!(
            "fcmd-owner-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let one = dir.join("one");
        let two = dir.join("two");
        std::fs::write(&one, b"x").expect("write");
        std::fs::write(&two, b"y").expect("write");

        let mut cache = OwnerCache::default();
        let first = owner(&one, &mut cache).expect("a file has an owner");
        assert!(!first.user.is_empty(), "{first:?}");
        let second = owner(&two, &mut cache).expect("a file has an owner");
        assert_eq!(first, second, "two files written by one process");
        #[cfg(unix)]
        assert_eq!(cache.users.len(), 1, "the name should be learned once");

        // A path that is not there has no owner, rather than an empty one.
        assert_eq!(owner(&dir.join("gone"), &mut cache), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_device_this_test_runs_on_answers() {
        let here = std::env::temp_dir();
        let Some(d) = disk(&here) else {
            // A platform with no call of its own is allowed to say nothing; the three we
            // build for all have one, and CI runs this on each of them.
            if cfg!(any(unix, windows)) {
                panic!("a platform we support said nothing about {here:?}");
            }
            return;
        };
        assert!(d.total > 0, "a device with no size: {d:?}");
        assert!(d.free <= d.total, "{d:?}");
        assert!(d.cluster > 0, "the allocation unit: {d:?}");
        assert!(
            d.cluster.is_power_of_two(),
            "clusters come in powers of two: {d:?}"
        );
    }

    #[test]
    fn a_path_that_is_not_there_says_nothing_rather_than_zero() {
        assert_eq!(disk(Path::new("/no/such/place/at/all/here")), None);
    }

    #[test]
    fn the_machine_says_how_much_memory_it_has() {
        let Some(m) = memory() else {
            if cfg!(any(target_os = "linux", target_os = "macos", windows)) {
                panic!("a platform we support said nothing about its memory");
            }
            return;
        };
        assert!(m.total > 0, "{m:?}");
        if let Some(available) = m.available {
            assert!(available <= m.total, "{m:?}");
        }
    }
}
