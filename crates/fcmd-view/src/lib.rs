//! The internal viewer: text, dump and hex, on files of any size.
//!
//! Position is a **byte offset**, never a line number, so opening a 40 GB log costs one read
//! and `End` costs one seek — there is no index to build and no line count to compute. See
//! `docs/spec/05-viewer-editor.md` §1.

mod aigen;
pub mod asm;
pub mod bindiff;
#[cfg(feature = "dbf")]
pub mod dbf;
#[cfg(not(feature = "dbf"))]
#[path = "dbf_none.rs"]
pub mod dbf;
#[cfg(feature = "dbf")]
pub mod dbf_write;
pub mod decode;
pub mod dfm;
pub mod diff;
pub mod disasm;
pub mod document;
mod ebcdic;
pub mod guides;
pub mod il;
pub mod jvm;
pub mod markdown;
pub mod media;
mod meta;
mod mime;
pub mod nav;
mod office;
mod ole;
pub mod pdf;
pub mod picture;
pub mod pixels;
pub mod playlist;
pub mod qr;
pub mod search;
#[cfg(feature = "shortcuts")]
pub mod shortcut;
pub mod source;
pub mod strip;
pub mod structure;
pub mod table;
mod tags;
pub mod view;
#[cfg(feature = "wasm")]
pub mod wasm;
#[cfg(not(feature = "wasm"))]
#[path = "wasm_none.rs"]
pub mod wasm;

/// Where a Windows shortcut leads, from its bytes; `None` for what is not one, and always
/// in the compact build, which has no shortcuts.
pub fn shortcut_target(bytes: &[u8]) -> Option<String> {
    #[cfg(feature = "shortcuts")]
    {
        shortcut::target(bytes)
    }
    #[cfg(not(feature = "shortcuts"))]
    {
        let _ = bytes;
        None
    }
}

pub use asm::{assemble, AsmError, Assembled};
pub use bindiff::BinDiff;
pub use decode::{detect, looks_binary, sniff_bom, Codepage, Ebcdic};
pub use diff::{Diff, Side};
pub use disasm::{
    analyze, disassemble, probe, resolve_targets, Arch, Binary, DisasmError, Format, Line, Target,
    TargetKind,
};
pub use document::DocumentError;
pub use search::{compile, Match, Pattern, SearchError, SearchMode};
pub use source::{BytesSource, FileSource, Source};
pub use table::Table;
pub use view::{
    film_in, DecodedView, FilmState, Mode, Row, RowKind, Started, Status, Viewer, Wrap,
};
#[cfg(feature = "dbf")]
pub use view::{DbfHere, MemoShown};
