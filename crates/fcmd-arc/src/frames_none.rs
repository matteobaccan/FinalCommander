//! The frames of an animated GIF, left out of this build (the compact one,
//! `--no-default-features`, which has no pictures either): a GIF is an ordinary file, and
//! going into one says why there is nothing to go into.

use std::io::Write;
use std::path::Path;

use fcmd_core::CancelToken;

use crate::archive::ArcEntry;
use crate::limits::Limits;
use crate::{ArcError, Result};

/// What every GIF starts with, before the `7a` or `9a` of its version.
pub(crate) const MAGIC: &[u8] = b"GIF8";

fn absent(name: &str) -> ArcError {
    ArcError::Refused {
        path: name.to_string(),
        reason: "the frames of a GIF are not in this build of FinalCommander".into(),
    }
}

/// No frames to list.
pub(crate) fn index(
    _path: &Path,
    name: &str,
    _limits: &Limits,
    _cancel: &CancelToken,
) -> Result<Vec<ArcEntry>> {
    Err(absent(name))
}

/// No frame to copy out.
pub(crate) fn copy_out(
    _path: &Path,
    name: &str,
    _number: u64,
    _out: &mut dyn Write,
    _cancel: &CancelToken,
) -> Result<u64> {
    Err(absent(name))
}
