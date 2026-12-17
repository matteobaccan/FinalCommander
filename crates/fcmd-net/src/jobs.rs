//! The job engine's filesystem, routed per path.
//!
//! [`fcmd_jobs`] is synchronous by design — one job, one worker thread, no executor in the
//! middle — while a remote provider is asynchronous. This is where the two meet: the remote
//! calls are driven with [`tokio::runtime::Handle::block_on`], which is why a job must run on
//! a blocking thread (`spawn_blocking`) and never inside an async task.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fcmd_core::VPath;
use fcmd_jobs::fs::{CopyHow, Facts, JobFs, LocalFs};
use fcmd_jobs::Preserve;
use tokio::runtime::Handle;

use crate::error::NetError;
use crate::pool::Pool;
use crate::remote::{copy_between, Remote};

/// Local paths go to [`LocalFs`]; remote paths go to their connection.
#[derive(Debug, Clone)]
pub struct RoutedFs {
    local: LocalFs,
    pool: Arc<Pool>,
    handle: Handle,
}

impl RoutedFs {
    /// `handle` is the runtime the connections live on.
    pub fn new(pool: Arc<Pool>, handle: Handle) -> RoutedFs {
        RoutedFs {
            local: LocalFs,
            pool,
            handle,
        }
    }

    fn remote(&self, path: &VPath) -> io::Result<Remote> {
        self.pool.require(path).map_err(NetError::into_io)
    }

    /// Run a remote call to completion from this blocking thread.
    fn run<T>(&self, future: impl std::future::Future<Output = crate::Result<T>>) -> io::Result<T> {
        self.handle.block_on(future).map_err(NetError::into_io)
    }
}

impl JobFs for RoutedFs {
    fn facts(&self, path: &VPath) -> io::Result<Facts> {
        if path.is_local() {
            return self.local.facts(path);
        }
        let remote = self.remote(path)?;
        self.run(async move { remote.facts(path, false).await })
    }

    fn facts_following(&self, path: &VPath) -> io::Result<Facts> {
        if path.is_local() {
            return self.local.facts_following(path);
        }
        let remote = self.remote(path)?;
        self.run(async move { remote.facts(path, true).await })
    }

    fn exists(&self, path: &VPath) -> bool {
        if path.is_local() {
            return self.local.exists(path);
        }
        match self.remote(path) {
            Ok(remote) => self.handle.block_on(remote.exists(path)),
            Err(_) => false,
        }
    }

    fn read_dir(&self, path: &VPath) -> io::Result<Vec<(OsString, Facts)>> {
        if path.is_local() {
            return self.local.read_dir(path);
        }
        let remote = self.remote(path)?;
        let entries = self.run(async move { remote.read_dir_facts(path).await })?;
        Ok(entries
            .into_iter()
            .map(|(name, facts)| (OsString::from(name), facts))
            .collect())
    }

    fn create_dir(&self, path: &VPath) -> io::Result<()> {
        if path.is_local() {
            return self.local.create_dir(path);
        }
        let remote = self.remote(path)?;
        self.run(async move { remote.create_dir(path).await })
    }

    fn create_dir_all(&self, path: &VPath) -> io::Result<()> {
        if path.is_local() {
            return self.local.create_dir_all(path);
        }
        let remote = self.remote(path)?;
        self.run(async move { remote.create_dir_all(path).await })
    }

    fn rename(&self, from: &VPath, to: &VPath) -> io::Result<()> {
        if from.is_local() && to.is_local() {
            return self.local.rename(from, to);
        }
        if !from.same_provider(to) {
            // The engine falls back to copy-then-delete, which is what a cross-host move is.
            return Err(NetError::Unsupported {
                path: to.to_string(),
                detail: format!("a rename cannot cross from {from} to another filesystem"),
            }
            .into_io());
        }
        let remote = self.remote(from)?;
        self.run(async move { remote.rename(from, to).await })
    }

    fn remove_file(&self, path: &VPath) -> io::Result<()> {
        if path.is_local() {
            return self.local.remove_file(path);
        }
        let remote = self.remote(path)?;
        self.run(async move { remote.remove_file(path).await })
    }

    fn remove_dir(&self, path: &VPath) -> io::Result<()> {
        if path.is_local() {
            return self.local.remove_dir(path);
        }
        let remote = self.remote(path)?;
        self.run(async move { remote.remove_dir(path).await })
    }

    /// The wastebasket is this machine's, so a local path gets the real one.
    ///
    /// Everything in this impl that is not routed falls back to the trait's refusal, and for
    /// a while that is what `F8` got even on the local disk: this layer sits between the
    /// panel and [`LocalFs`] for *every* job, so a method it forgets is a method the program
    /// has not got. A server, an archive and a bucket still have no wastebasket, and the
    /// refusal there says which path it is about.
    fn trash(&self, path: &VPath) -> io::Result<()> {
        if path.is_local() {
            return self.local.trash(path);
        }
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{path}: there is no wastebasket on a server"),
        ))
    }

    fn append_file(
        &self,
        src: &VPath,
        dst: &VPath,
        buffer: usize,
        on_bytes: &mut dyn FnMut(u64) -> bool,
    ) -> io::Result<u64> {
        if src.is_local() && dst.is_local() {
            return self.local.append_file(src, dst, buffer, on_bytes);
        }
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{dst}: appending to a file on a server is not supported"),
        ))
    }

    fn hard_link(&self, target: &VPath, link: &VPath) -> io::Result<()> {
        if target.is_local() && link.is_local() {
            return self.local.hard_link(target, link);
        }
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{link}: a server has no hard links"),
        ))
    }

    fn read_chunks(
        &self,
        path: &VPath,
        buffer: usize,
        on_chunk: &mut dyn FnMut(&[u8]) -> bool,
    ) -> io::Result<u64> {
        if path.is_local() {
            return self.local.read_chunks(path, buffer, on_chunk);
        }
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{path}: a file on a server is copied, not read a chunk at a time"),
        ))
    }

    fn wipe_file(
        &self,
        path: &VPath,
        buffer: usize,
        on_bytes: &mut dyn FnMut(u64) -> bool,
    ) -> io::Result<()> {
        if path.is_local() {
            return self.local.wipe_file(path, buffer, on_bytes);
        }
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{path}: a wipe can only overwrite a file on a local filesystem"),
        ))
    }

    fn replace_in_file(
        &self,
        path: &VPath,
        matcher: &fcmd_jobs::replace::Matcher,
        pass: fcmd_jobs::replace::ReplacePass,
        buffer: usize,
        on_bytes: &mut dyn FnMut(u64) -> bool,
    ) -> io::Result<fcmd_jobs::replace::Replaced> {
        if path.is_local() {
            return self
                .local
                .replace_in_file(path, matcher, pass, buffer, on_bytes);
        }
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{path}: a replacement can only rewrite a file on a local filesystem"),
        ))
    }

    fn read_link(&self, path: &VPath) -> io::Result<PathBuf> {
        if path.is_local() {
            return self.local.read_link(path);
        }
        let remote = self.remote(path)?;
        let target = self.run(async move { remote.read_link(path).await })?;
        Ok(PathBuf::from(target))
    }

    fn symlink(&self, target: &Path, link: &VPath) -> io::Result<()> {
        if link.is_local() {
            return self.local.symlink(target, link);
        }
        let remote = self.remote(link)?;
        let target = target.to_string_lossy().replace('\\', "/");
        self.run(async move { remote.symlink(&target, link).await })
    }

    fn same_file(&self, a: &VPath, b: &VPath) -> bool {
        if a.is_local() && b.is_local() {
            return self.local.same_file(a, b);
        }
        // Without an inode, "the same file" is the same connection and the same path.
        a.same_provider(b) && a.normalised() == b.normalised()
    }

    fn apply_meta(&self, path: &VPath, facts: &Facts, preserve: Preserve) -> io::Result<()> {
        if path.is_local() {
            return self.local.apply_meta(path, facts, preserve);
        }
        if !preserve.mtime && !preserve.mode {
            return Ok(());
        }
        let remote = self.remote(path)?;
        let facts = facts.clone();
        self.run(async move { remote.apply_meta(path, &facts).await })
    }

    /// Between two local files only. SFTP version 3 has no call for extended attributes, FTP
    /// and WebDAV have no such idea, so a copy with a server at either end carries none.
    fn copy_xattrs(&self, src: &VPath, dst: &VPath) -> io::Result<()> {
        if src.is_local() && dst.is_local() {
            return self.local.copy_xattrs(src, dst);
        }
        Ok(())
    }

    /// Between two local files only: a server keeps no mark of the internet to give, and a
    /// file sent to one cannot take it along.
    fn carry_mark(&self, src: &VPath, dst: &VPath) -> io::Result<()> {
        if src.is_local() && dst.is_local() {
            return self.local.carry_mark(src, dst);
        }
        Ok(())
    }

    /// A file on a server has a mode and a modification time, and SFTP can set both. There
    /// is nothing there for Windows' four bits, so those rows are not offered for a remote
    /// path; read-only is, because it is the write bits.
    fn set_attrs(&self, path: &VPath, change: &fcmd_jobs::attrs::Change) -> io::Result<()> {
        if path.is_local() {
            return self.local.set_attrs(path, change);
        }
        let remote = self.remote(path)?;
        // Not the owner. SFTP would take a pair of numbers, but the dialog's row is typed as
        // names and the names on the other side are the server's, not this machine's — a
        // lookup this program cannot make. So it is refused rather than applied to whoever
        // happens to hold that number here.
        if change.touches_owner() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("{path}: the owner of a file on a server is the server's to name"),
            ));
        }
        // The same two masks over the file's own mode as locally: what the dialog did not
        // answer stays as the server has it, which takes one round trip to read.
        let mut mode = if change.touches_mode() || change.readonly.is_some() {
            let current = self.facts(path)?.mode.unwrap_or(0o644);
            Some(change.mode_over(current))
        } else {
            None
        };
        if let Some(readonly) = change.readonly {
            let current = mode.unwrap_or(0o644);
            mode = Some(if readonly {
                current & !0o222
            } else {
                current | 0o200
            });
        }
        if mode.is_none() && change.mtime.is_none() {
            // Nothing SFTP can carry: the dialog asked for something a server does not have.
            return Ok(());
        }
        let facts = Facts {
            kind: fcmd_core::EntryKind::File,
            size: 0,
            mtime: change.mtime,
            mode,
            readonly: false,
        };
        self.run(async move { remote.apply_meta(path, &facts).await })
    }

    fn copy_file(
        &self,
        src: &VPath,
        dst: &VPath,
        how: CopyHow,
        on_bytes: &mut dyn FnMut(u64) -> bool,
    ) -> io::Result<u64> {
        // The copies below report how far they have got; the job adds up what each call
        // reports, so it is told the bytes since the last call. Handing it the running
        // total made a 25 MB file count as a gigabyte.
        let mut so_far = 0u64;
        let mut by_step = |total: u64| {
            let step = total.saturating_sub(so_far);
            so_far = so_far.max(total);
            on_bytes(step)
        };
        match (src.is_local(), dst.is_local()) {
            (true, true) => self.local.copy_file(src, dst, how, on_bytes),
            // Upload.
            (true, false) => {
                let remote = self.remote(dst)?;
                self.handle
                    .block_on(remote.upload(src.as_path(), dst, &mut by_step))
                    .map_err(NetError::into_io)
            }
            // Download.
            (false, true) => {
                let remote = self.remote(src)?;
                self.handle
                    .block_on(remote.download(src, dst.as_path(), &mut by_step))
                    .map_err(NetError::into_io)
            }
            // Server to server: one connection, or two.
            (false, false) => {
                let from = self.remote(src)?;
                if src.same_provider(dst) {
                    return self
                        .handle
                        .block_on(from.copy_within(src, dst, &mut by_step))
                        .map_err(NetError::into_io);
                }
                let to = self.remote(dst)?;
                self.handle
                    .block_on(copy_between(&from, src, &to, dst, &mut by_step))
                    .map_err(NetError::into_io)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryFs;
    use crate::site::Site;
    use fcmd_core::{CancelToken, EntryKind};
    use fcmd_jobs::{ConflictPolicy, JobKind, JobOptions, JobSpec, Reporter};
    use tokio::runtime::Runtime;

    struct Silent;
    impl Reporter for Silent {
        fn progress(&mut self, _p: &fcmd_jobs::Progress) {}
        fn ask(&mut self, _q: fcmd_jobs::Question) -> fcmd_jobs::Decision {
            fcmd_jobs::Decision::Overwrite
        }
    }

    /// A runtime, a pool with one fake server, and the routed filesystem over both.
    fn setup() -> (Runtime, Arc<Pool>, Arc<MemoryFs>, RoutedFs, Site) {
        let runtime = Runtime::new().unwrap();
        let pool = Pool::new();
        let site = Site::parse_url("sftp://mb@host:22/srv").unwrap();
        let fs = MemoryFs::new().with_dir("/srv");
        pool.insert(Remote::new(site.clone(), fs.clone()));
        let routed = RoutedFs::new(pool.clone(), runtime.handle().clone());
        (runtime, pool, fs, routed, site)
    }

    /// Every job in the program goes through [`RoutedFs`], so a method it does not route is a
    /// method the program has not got — and for a while `trash` was one of them: `F8` on a
    /// local file answered "there is no wastebasket here", which is the refusal meant for a
    /// server. These two check the local half really arrives at [`LocalFs`].
    #[test]
    fn a_local_file_still_reaches_the_systems_own_wastebasket() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("rubbish.txt");
        std::fs::write(&file, b"out").unwrap();
        let (_rt, _pool, _server, routed, _site) = setup();

        routed
            .trash(&VPath::local(&file))
            .expect("the wastebasket took it");
        assert!(!file.exists(), "it is no longer where it was");
    }

    #[test]
    fn a_local_file_can_still_be_read_a_chunk_at_a_time_and_wiped() {
        let dir = tempfile::tempdir().unwrap();
        let file = VPath::local(dir.path().join("secret.bin"));
        std::fs::write(file.as_path(), vec![9u8; 5_000]).unwrap();
        let (_rt, _pool, _server, routed, site) = setup();

        let mut read = 0usize;
        let bytes = routed
            .read_chunks(&file, 1024, &mut |chunk| {
                read += chunk.len();
                true
            })
            .expect("a local file reads in chunks");
        assert_eq!(bytes, 5_000);
        assert_eq!(read, 5_000);

        routed
            .wipe_file(&file, 1024, &mut |_| true)
            .expect("a local file can be wiped");
        assert!(!file.as_path().exists(), "the wipe unlinked it");

        // The server half of each is still a refusal, and it says which path it is about.
        let remote = site.start().join("a.txt");
        let refused = routed.trash(&remote).unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::Unsupported);
        assert!(refused.to_string().contains("server"), "{refused}");
    }

    /// The job adds up the bytes each step reports, so a copy to or from a server must
    /// report steps: the sum is the file's size, not the sum of every running total — which
    /// made a 25 MB copy show a gigabyte.
    #[test]
    fn a_remote_copy_reports_its_bytes_once() {
        let dir = tempfile::tempdir().unwrap();
        let (_rt, _pool, server, routed, site) = setup();
        let size = crate::remote::CHUNK * 3 + 1234;
        server.with_file("/srv/big.bin", &vec![5u8; size]);
        let local = dir.path().join("big.bin");
        let how = fcmd_jobs::CopyHow::buffered(64 * 1024);
        let mut sum = 0u64;
        routed
            .copy_file(
                &site.start().join("big.bin"),
                &VPath::local(&local),
                how,
                &mut |n| {
                    sum += n;
                    true
                },
            )
            .unwrap();
        assert_eq!(sum, size as u64, "down");
        let mut sum = 0u64;
        routed
            .copy_file(
                &VPath::local(&local),
                &site.start().join("again.bin"),
                how,
                &mut |n| {
                    sum += n;
                    true
                },
            )
            .unwrap();
        assert_eq!(sum, size as u64, "up");
    }

    #[test]
    fn an_upload_and_a_download_go_through_the_job_engine() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a.txt"), b"alpha").unwrap();
        std::fs::write(dir.path().join("src/b.bin"), vec![3u8; 100_000]).unwrap();
        let (_rt, _pool, server, routed, site) = setup();

        // Copy a local directory up to the server.
        let spec = JobSpec {
            kind: JobKind::Copy,
            sources: vec![VPath::local(dir.path().join("src"))],
            target: Some(site.start()),
            options: JobOptions::default(),
            replace: None,
        };
        let plan = fcmd_jobs::plan(&routed, &spec, &CancelToken::new()).unwrap();
        let outcome = execute_now(&routed, &spec, plan);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(server.file("/srv/src/a.txt").unwrap(), b"alpha");
        assert_eq!(server.file("/srv/src/b.bin").unwrap().len(), 100_000);
        assert_eq!(outcome.files, 2);

        // And back down into another local directory.
        let down = dir.path().join("down");
        std::fs::create_dir(&down).unwrap();
        let spec = JobSpec {
            kind: JobKind::Copy,
            sources: vec![site.start().join("src")],
            target: Some(VPath::local(&down)),
            options: JobOptions::default(),
            replace: None,
        };
        let plan = fcmd_jobs::plan(&routed, &spec, &CancelToken::new()).unwrap();
        let outcome = execute_now(&routed, &spec, plan);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(
            std::fs::read_to_string(down.join("src/a.txt")).unwrap(),
            "alpha"
        );
    }

    #[test]
    fn a_remote_move_is_a_rename_and_moves_no_bytes() {
        let (_rt, _pool, server, routed, site) = setup();
        server
            .with_file("/srv/one/a.txt", b"x")
            .with_dir("/srv/two");
        let spec = JobSpec {
            kind: JobKind::Move,
            sources: vec![site.start().join("one")],
            target: Some(site.start().join("two")),
            options: JobOptions::default(),
            replace: None,
        };
        let plan = fcmd_jobs::plan(&routed, &spec, &CancelToken::new()).unwrap();
        let outcome = execute_now(&routed, &spec, plan);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(outcome.renamed, 1, "a same-host move must not copy bytes");
        assert!(server.paths().contains(&"/srv/two/one/a.txt".to_string()));
        assert!(!server.paths().contains(&"/srv/one".to_string()));
    }

    #[test]
    fn a_cross_filesystem_move_copies_then_deletes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("gone.txt"), b"bye").unwrap();
        let (_rt, _pool, server, routed, site) = setup();
        let spec = JobSpec {
            kind: JobKind::Move,
            sources: vec![VPath::local(dir.path().join("gone.txt"))],
            target: Some(site.start()),
            options: JobOptions::default(),
            replace: None,
        };
        let plan = fcmd_jobs::plan(&routed, &spec, &CancelToken::new()).unwrap();
        let outcome = execute_now(&routed, &spec, plan);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(outcome.renamed, 0, "a rename cannot cross filesystems");
        assert_eq!(server.file("/srv/gone.txt").unwrap(), b"bye");
        assert!(
            !dir.path().join("gone.txt").exists(),
            "the source should be gone after a move"
        );
    }

    #[test]
    fn deleting_a_remote_tree_walks_it_in_post_order() {
        let (_rt, _pool, server, routed, site) = setup();
        server
            .with_file("/srv/tree/deep/a.txt", b"a")
            .with_file("/srv/tree/b.txt", b"b");
        let spec = JobSpec {
            kind: JobKind::Delete,
            sources: vec![site.start().join("tree")],
            target: None,
            options: JobOptions::default(),
            replace: None,
        };
        let plan = fcmd_jobs::plan(&routed, &spec, &CancelToken::new()).unwrap();
        let outcome = execute_now(&routed, &spec, plan);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert!(!server.paths().iter().any(|p| p.starts_with("/srv/tree")));
    }

    #[test]
    fn facts_and_listings_cross_the_bridge_unchanged() {
        let (_rt, _pool, server, routed, site) = setup();
        server
            .with_file("/srv/a.txt", b"12345")
            .with_dir("/srv/sub");
        let facts = routed.facts(&site.start().join("a.txt")).unwrap();
        assert_eq!(facts.kind, EntryKind::File);
        assert_eq!(facts.size, 5);
        assert!(routed.exists(&site.start().join("sub")));
        assert!(!routed.exists(&site.start().join("nope")));
        let mut names: Vec<String> = routed
            .read_dir(&site.start())
            .unwrap()
            .into_iter()
            .map(|(n, _)| n.to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["a.txt", "sub"]);
    }

    #[test]
    fn the_server_s_refusal_reaches_the_job_engine_as_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("x.txt"), b"x").unwrap();
        let (_rt, _pool, server, routed, site) = setup();
        server.break_path("/srv/x.txt", "permission denied");
        let spec = JobSpec {
            kind: JobKind::Copy,
            sources: vec![VPath::local(dir.path().join("x.txt"))],
            target: Some(site.start()),
            options: JobOptions {
                on_conflict: ConflictPolicy::Overwrite,
                ..JobOptions::default()
            },
            replace: None,
        };
        let plan = fcmd_jobs::plan(&routed, &spec, &CancelToken::new()).unwrap();
        let outcome = execute_now(&routed, &spec, plan);
        assert_eq!(outcome.errors.len(), 1, "{outcome:?}");
        let (path, message) = &outcome.errors[0];
        assert!(path.to_string().contains("x.txt"), "{path}");
        assert!(message.contains("permission denied"), "{message}");
    }

    #[test]
    fn a_rename_across_providers_is_refused_with_both_paths() {
        let (_rt, _pool, _server, routed, site) = setup();
        let err = routed
            .rename(&VPath::local("/tmp/a"), &site.start().join("a"))
            .unwrap_err();
        let text = err.to_string();
        assert!(text.contains("/tmp/a"), "{text}");
        assert!(text.contains("mb@host:22"), "{text}");
    }

    /// `execute` is synchronous; the remote calls inside it block on the runtime handle, which
    /// is exactly how the application runs a job (on a blocking thread).
    fn execute_now(fs: &RoutedFs, spec: &JobSpec, plan: fcmd_jobs::Plan) -> fcmd_jobs::Outcome {
        fcmd_jobs::execute(fs, spec, plan, &mut Silent, &CancelToken::new())
    }
}
