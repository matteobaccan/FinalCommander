//! The mark a system puts on a file that came from the internet, carried to the files made
//! from it.
//!
//! A browser that saves a download marks it: on Windows with a `Zone.Identifier` stream beside
//! the file's data (the *Mark of the Web*), on macOS with the `com.apple.quarantine` extended
//! attribute. The system reads the mark before it runs or opens the file, and warns; Office
//! opens the document in its protected view; SmartScreen and Gatekeeper look at the program.
//! A file manager that writes a new file out of a marked one and leaves the mark behind is a
//! way round all of that, which is why the Explorer and 7-Zip carry it — and why muCommander
//! was told it does not (its issue #1546).
//!
//! Two places make a file out of another one here:
//!
//! - **A copy.** The engine reads and writes the bytes itself, which takes the data and not
//!   the streams beside it; the extended attributes that macOS keeps the mark in are carried
//!   by the engine already, NTFS streams are not (`docs/BACKLOG.md`, *Settled*), so on
//!   Windows this is the only way the mark goes with the file.
//! - **A file out of an archive**, unpacked by a copy or for opening it. Every entry of a
//!   marked archive came from the internet with it, so each one gets the archive's own mark,
//!   word for word — what 7-Zip does when it is told to, and the Explorer always.
//!
//! Nothing is invented: a file with no mark gives none, and Linux has no such mark at all.

use std::io;
use std::path::Path;

/// The mark is a few lines of text. Anything longer than this is not one, and is not copied.
#[cfg(windows)]
const LIMIT: u64 = 64 * 1024;

/// Give `to` the mark `from` has, if it has one. `Ok(true)` when a mark was written.
///
/// `from` is the file the new one was made of — the source of a copy, or the archive an
/// entry came out of. A source that cannot be read for its mark counts as one without it; a
/// destination that cannot keep it (a FAT stick has no streams) is the error that comes back,
/// and the caller decides whether that matters.
pub fn carry(from: &Path, to: &Path) -> io::Result<bool> {
    #[cfg(windows)]
    {
        use std::io::{Read, Write};
        let mut mark = Vec::new();
        match std::fs::File::open(stream(from)) {
            Ok(file) => {
                if file.take(LIMIT + 1).read_to_end(&mut mark).is_err() {
                    return Ok(false);
                }
            }
            Err(_) => return Ok(false),
        }
        if mark.is_empty() || mark.len() as u64 > LIMIT {
            return Ok(false);
        }
        std::fs::File::create(stream(to))?.write_all(&mark)?;
        Ok(true)
    }
    #[cfg(target_os = "macos")]
    {
        let name = std::ffi::OsStr::new(QUARANTINE);
        let Ok(mark) = crate::xattr::get(from, name) else {
            return Ok(false);
        };
        crate::xattr::set(to, name, &mark)?;
        Ok(true)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (from, to);
        Ok(false)
    }
}

/// The attribute macOS keeps the mark in.
#[cfg(target_os = "macos")]
const QUARANTINE: &str = "com.apple.quarantine";

/// The name of the stream Windows keeps the mark in: the file's own name with
/// `:Zone.Identifier` after it. A verbatim path (`\\?\C:\…`) takes it the same way.
#[cfg(any(windows, test))]
fn stream(path: &Path) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(":Zone.Identifier");
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stream_is_named_after_the_file() {
        assert_eq!(
            stream(Path::new(r"C:\Users\me\Downloads\setup.exe")),
            Path::new(r"C:\Users\me\Downloads\setup.exe:Zone.Identifier")
        );
        assert_eq!(
            stream(Path::new(r"\\?\C:\a\b.zip")),
            Path::new(r"\\?\C:\a\b.zip:Zone.Identifier")
        );
    }

    #[test]
    fn a_file_without_a_mark_gives_none() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("plain.txt"), dir.path().join("copy.txt"));
        std::fs::write(&from, b"x").unwrap();
        std::fs::write(&to, b"x").unwrap();
        assert!(!carry(&from, &to).unwrap());
        assert!(!carry(&dir.path().join("gone"), &to).unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn the_mark_of_the_web_goes_with_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("setup.exe"), dir.path().join("copy.exe"));
        std::fs::write(&from, b"MZ").unwrap();
        std::fs::write(&to, b"MZ").unwrap();
        let mark = b"[ZoneTransfer]\r\nZoneId=3\r\n";
        if std::fs::write(stream(&from), mark).is_err() {
            return; // a filesystem with no streams: nothing to carry, nothing to test
        }
        assert!(carry(&from, &to).unwrap());
        assert_eq!(std::fs::read(stream(&to)).unwrap(), mark);
        assert_eq!(std::fs::read(&to).unwrap(), b"MZ", "the data is left alone");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_quarantine_goes_with_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("app.zip"), dir.path().join("app"));
        std::fs::write(&from, b"PK").unwrap();
        std::fs::write(&to, b"x").unwrap();
        let mark = b"0083;00000000;Safari;";
        crate::xattr::set(&from, QUARANTINE.as_ref(), mark).unwrap();
        assert!(carry(&from, &to).unwrap());
        assert_eq!(crate::xattr::get(&to, QUARANTINE.as_ref()).unwrap(), mark);
    }
}
