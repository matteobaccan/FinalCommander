//! An animated GIF as a folder of its frames.
//!
//! The idea is the GIF plugin of Total Commander's; none of its code is used. Going into an
//! animation lists `frame-0001.gif`, `frame-0002.gif`, … and each is a still picture of its
//! own — the frame **as it is seen**, not as it is stored. The difference is most of the
//! format: a frame in the file is often a small rectangle, with holes in it, meant to be
//! drawn over what the frames before left on the screen, and each says what becomes of it
//! once its time is up (stay, be wiped, give way to what was there before). So the frames
//! are played from the first, onto a canvas the size the file declares, and what a still
//! holds is the canvas after its frame was drawn.
//!
//! A still is written with the colours on the canvas as its palette, exactly, whenever
//! there are 256 or fewer — every animation with one palette for all its frames, which is
//! nearly all of them. A canvas that has gathered more, from frames with palettes of their
//! own, is reduced to 256 by the encoder.
//!
//! A GIF of one frame is a picture and not a folder: it is refused, and whoever asked is
//! told why. Read only.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::Path;

use fcmd_core::{CancelToken, EntryKind};
use gif::{ColorOutput, DecodeOptions, Decoder, DisposalMethod, MemoryLimit};

use crate::archive::ArcEntry;
use crate::limits::Limits;
use crate::{ArcError, Result};

/// What every GIF starts with, before the `7a` or `9a` of its version.
pub(crate) const MAGIC: &[u8] = b"GIF8";

/// The largest canvas played: its pixels are held twice over, four bytes each, and the
/// format lets a file of a hundred bytes declare one of four thousand million.
const MAX_PIXELS: usize = 1 << 25;

/// What is done with a frame's rectangle before the next frame is drawn.
enum After {
    Stay,
    /// Wiped back to nothing: `left`, `top`, `width`, `height`, already inside the canvas.
    Wipe(usize, usize, usize, usize),
    /// The canvas as it was before the frame was drawn.
    Restore(Vec<u8>),
}

/// An animation being played: the decoder, and the canvas its frames are drawn on.
struct Player<R: Read> {
    decoder: Decoder<R>,
    width: usize,
    height: usize,
    /// RGBA, a pixel nothing has drawn being all zeroes.
    canvas: Vec<u8>,
    after: After,
}

impl<R: Read> Player<R> {
    fn new(source: R) -> std::result::Result<Player<R>, String> {
        let mut options = DecodeOptions::new();
        options.set_color_output(ColorOutput::RGBA);
        options.set_memory_limit(MemoryLimit::Bytes(
            std::num::NonZeroU64::new(MAX_PIXELS as u64 * 4).unwrap_or(std::num::NonZeroU64::MIN),
        ));
        let decoder = options.read_info(source).map_err(|e| e.to_string())?;
        let (width, height) = (usize::from(decoder.width()), usize::from(decoder.height()));
        if width == 0 || height == 0 {
            return Err("it declares a picture with no size".to_string());
        }
        if width * height > MAX_PIXELS {
            return Err(format!(
                "it declares a picture of {width} × {height}, which is too large to play"
            ));
        }
        Ok(Player {
            decoder,
            width,
            height,
            canvas: vec![0; width * height * 4],
            after: After::Stay,
        })
    }

    /// Draw the next frame. `false` when there is none.
    fn step(&mut self) -> std::result::Result<bool, String> {
        match std::mem::replace(&mut self.after, After::Stay) {
            After::Stay => {}
            After::Wipe(left, top, width, height) => {
                for y in top..top + height {
                    let row = (y * self.width + left) * 4;
                    self.canvas[row..row + width * 4].fill(0);
                }
            }
            After::Restore(before) => self.canvas = before,
        }
        let Some(frame) = self.decoder.read_next_frame().map_err(|e| e.to_string())? else {
            return Ok(false);
        };
        // A frame may say it lies partly, or wholly, outside the canvas: what is inside is
        // drawn, as a browser draws it.
        let (left, top) = (usize::from(frame.left), usize::from(frame.top));
        let (frame_width, frame_height) = (usize::from(frame.width), usize::from(frame.height));
        let width = frame_width.min(self.width.saturating_sub(left));
        let height = frame_height.min(self.height.saturating_sub(top));
        let before = (frame.dispose == DisposalMethod::Previous).then(|| self.canvas.clone());
        let on_canvas = width > 0 && height > 0;
        if on_canvas && frame.buffer.len() >= frame_width * frame_height * 4 {
            for y in 0..height {
                let from = &frame.buffer[y * frame_width * 4..][..width * 4];
                let to = &mut self.canvas[((top + y) * self.width + left) * 4..][..width * 4];
                let pixels = to.as_chunks_mut::<4>().0.iter_mut();
                for (pixel, drawn) in pixels.zip(from.as_chunks::<4>().0) {
                    // The frame's transparent colour is a hole: what was there shows.
                    if drawn[3] != 0 {
                        *pixel = *drawn;
                    }
                }
            }
        }
        self.after = match (frame.dispose, before) {
            (DisposalMethod::Background, _) if on_canvas => After::Wipe(left, top, width, height),
            (DisposalMethod::Previous, Some(before)) => After::Restore(before),
            _ => After::Stay,
        };
        Ok(true)
    }

    /// The canvas as one frame whose palette is exactly the colours on it, or `None` when
    /// there are more than a palette holds.
    fn exact(&self) -> Option<gif::Frame<'static>> {
        let mut numbers: HashMap<[u8; 4], u8> = HashMap::new();
        let mut palette: Vec<u8> = Vec::new();
        let mut transparent = None;
        let mut buffer = Vec::with_capacity(self.width * self.height);
        // Pictures are made of runs: the pixel before is usually the answer.
        let mut last: Option<([u8; 4], u8)> = None;
        for pixel in self.canvas.as_chunks::<4>().0 {
            let colour = if pixel[3] == 0 {
                [0; 4]
            } else {
                [pixel[0], pixel[1], pixel[2], 0xFF]
            };
            let number = match last {
                Some((same, number)) if same == colour => number,
                _ => match numbers.get(&colour) {
                    Some(number) => *number,
                    None => {
                        let number = u8::try_from(numbers.len()).ok()?;
                        numbers.insert(colour, number);
                        palette.extend_from_slice(&colour[..3]);
                        if colour[3] == 0 {
                            transparent = Some(number);
                        }
                        number
                    }
                },
            };
            last = Some((colour, number));
            buffer.push(number);
        }
        Some(gif::Frame {
            width: self.width as u16,
            height: self.height as u16,
            buffer: buffer.into(),
            palette: Some(palette),
            transparent,
            ..gif::Frame::default()
        })
    }

    /// The canvas as it stands, as a GIF of one frame.
    fn still(&self) -> std::result::Result<Vec<u8>, String> {
        let (width, height) = (self.width as u16, self.height as u16);
        let frame = self.exact().unwrap_or_else(|| {
            // More colours than one palette: the encoder chooses 256. It rewrites the
            // pixels it is given, so it gets a copy.
            let mut pixels = self.canvas.clone();
            gif::Frame::from_rgba_speed(width, height, &mut pixels, 10)
        });
        let mut encoder =
            gif::Encoder::new(Vec::new(), width, height, &[]).map_err(|e| e.to_string())?;
        encoder.write_frame(&frame).map_err(|e| e.to_string())?;
        encoder.into_inner().map_err(|e| e.to_string())
    }
}

fn player(path: &Path, name: &str) -> Result<Player<BufReader<File>>> {
    let file = File::open(path).map_err(|e| ArcError::Io {
        path: name.to_string(),
        source: e,
    })?;
    Player::new(BufReader::new(file)).map_err(|reason| ArcError::Broken {
        path: name.to_string(),
        reason,
    })
}

/// The name of frame `number` (from 1) of `count`: four digits, or as many as the last
/// frame's number takes, so that the names sort in the order the frames play.
fn frame_name(number: usize, count: usize) -> String {
    let digits = count.to_string().len().max(4);
    format!("/frame-{number:0digits$}.gif")
}

pub(crate) fn index(
    path: &Path,
    name: &str,
    limits: &Limits,
    cancel: &CancelToken,
) -> Result<Vec<ArcEntry>> {
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let mut player = player(path, name)?;
    let broken = |reason: String| ArcError::Broken {
        path: name.to_string(),
        reason,
    };
    // Each frame is written out once here, for its size: a listing that showed no sizes
    // would have nothing to say about a frame but its number.
    let mut sizes: Vec<u64> = Vec::new();
    loop {
        if cancel.is_cancelled() {
            return Err(ArcError::Cancelled);
        }
        match player.step() {
            Ok(true) => {}
            Ok(false) => break,
            // An animation that stops in the middle of a frame — cut short in a download,
            // or never given its last byte — is still the frames before it.
            Err(_) if sizes.len() >= 2 => break,
            Err(reason) => return Err(broken(reason)),
        }
        if sizes.len() >= limits.entries {
            return Err(ArcError::Refused {
                path: name.to_string(),
                reason: format!("it has more than {} frames", limits.entries),
            });
        }
        sizes.push(player.still().map_err(broken)?.len() as u64);
    }
    if sizes.len() < 2 {
        return Err(ArcError::Refused {
            path: name.to_string(),
            reason: if sizes.is_empty() {
                "it has no frame in it".to_string()
            } else {
                crate::ONE_FRAME.to_string()
            },
        });
    }
    let count = sizes.len();
    Ok(sizes
        .into_iter()
        .enumerate()
        .map(|(i, size)| ArcEntry {
            path: frame_name(i + 1, count),
            size,
            packed: None,
            mtime,
            mode: Some(0o444),
            kind: EntryKind::File,
            link_target: None,
            // Which frame, from 0.
            at: Some(i as u64),
        })
        .collect())
}

/// Frame `number` (from 0), as the picture the index measured.
///
/// The animation is played again up to it: a frame is what the ones before it left, plus
/// itself, and nothing shorter than playing them says what that is.
pub(crate) fn copy_out(
    path: &Path,
    name: &str,
    number: u64,
    out: &mut dyn Write,
    cancel: &CancelToken,
) -> Result<u64> {
    let mut player = player(path, name)?;
    let broken = |reason: String| ArcError::Broken {
        path: name.to_string(),
        reason,
    };
    for _ in 0..=number {
        if cancel.is_cancelled() {
            return Err(ArcError::Cancelled);
        }
        if !player.step().map_err(broken)? {
            return Err(ArcError::NoEntry {
                path: name.to_string(),
                entry: format!("frame {}", number + 1),
            });
        }
    }
    let bytes = player.still().map_err(broken)?;
    out.write_all(&bytes).map_err(|e| ArcError::Io {
        path: name.to_string(),
        source: e,
    })?;
    Ok(bytes.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Archive, Format};

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const NOTHING: [u8; 4] = [0, 0, 0, 0];

    /// One frame to write: where it goes, how big it is, one palette index for all of it
    /// (or holes, with `None`), and what becomes of it afterwards.
    struct Drawn {
        left: u16,
        top: u16,
        width: u16,
        height: u16,
        colour: Option<u8>,
        dispose: DisposalMethod,
    }

    fn drawn(left: u16, top: u16, width: u16, height: u16, colour: Option<u8>) -> Drawn {
        Drawn {
            left,
            top,
            width,
            height,
            colour,
            dispose: DisposalMethod::Keep,
        }
    }

    /// An animation on a 4 × 4 canvas whose palette is red, blue, green, and a fourth
    /// colour used as the transparent one.
    fn animation(frames: &[Drawn]) -> Vec<u8> {
        let palette = [255, 0, 0, 0, 0, 255, 0, 255, 0, 9, 9, 9];
        let mut encoder = gif::Encoder::new(Vec::new(), 4, 4, &palette).unwrap();
        encoder.set_repeat(gif::Repeat::Infinite).unwrap();
        for f in frames {
            let frame = gif::Frame {
                left: f.left,
                top: f.top,
                width: f.width,
                height: f.height,
                delay: 5,
                dispose: f.dispose,
                transparent: Some(3),
                buffer: vec![f.colour.unwrap_or(3); usize::from(f.width) * usize::from(f.height)]
                    .into(),
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).unwrap();
        }
        encoder.into_inner().unwrap()
    }

    /// A GIF's only picture, as RGBA, with its width and height.
    fn picture(bytes: &[u8]) -> (u16, u16, Vec<u8>) {
        let mut options = DecodeOptions::new();
        options.set_color_output(ColorOutput::RGBA);
        let mut decoder = options.read_info(bytes).unwrap();
        let frame = decoder.read_next_frame().unwrap().unwrap().clone();
        assert!(
            decoder.read_next_frame().unwrap().is_none(),
            "a still has one frame"
        );
        assert_eq!((frame.left, frame.top), (0, 0));
        (frame.width, frame.height, frame.buffer.into_owned())
    }

    /// A 4 × 4 canvas from sixteen pixels.
    fn canvas(rows: [[[u8; 4]; 4]; 4]) -> Vec<u8> {
        rows.iter().flatten().flatten().copied().collect()
    }

    fn write(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn open(path: &Path) -> Result<Archive> {
        Archive::open(path, &Limits::default(), &CancelToken::new())
    }

    fn frames_of(archive: &Archive) -> Vec<Vec<u8>> {
        let mut names: Vec<&str> = archive.entries().iter().map(|e| e.path.as_str()).collect();
        names.sort();
        names
            .iter()
            .map(|name| {
                let bytes = archive.read(name, &CancelToken::new()).unwrap();
                assert_eq!(
                    archive.entry(name).unwrap().size,
                    bytes.len() as u64,
                    "{name}: the size listed is the size read"
                );
                let (width, height, pixels) = picture(&bytes);
                assert_eq!((width, height), (4, 4), "{name} is the whole canvas");
                pixels
            })
            .collect()
    }

    #[test]
    fn an_animation_is_a_folder_of_its_frames_as_they_are_seen() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(
            dir.path(),
            // Whatever it is called: what is inside decides.
            "spinner.bin",
            &animation(&[
                drawn(0, 0, 4, 4, Some(0)),
                // A patch over the first frame, which stays where it was not covered.
                drawn(1, 1, 2, 2, Some(1)),
                // All holes: nothing changes.
                drawn(0, 0, 4, 4, None),
                // Half off the canvas: the half that is on it is drawn.
                drawn(3, 3, 2, 2, Some(2)),
            ]),
        );
        let archive = open(&path).unwrap();
        assert_eq!(archive.format(), Some(Format::Gif));
        let mut names: Vec<String> = archive
            .list("/")
            .iter()
            .map(|e| e.name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "frame-0001.gif",
                "frame-0002.gif",
                "frame-0003.gif",
                "frame-0004.gif"
            ]
        );
        let (r, b, g) = (RED, BLUE, GREEN);
        let second = canvas([[r, r, r, r], [r, b, b, r], [r, b, b, r], [r, r, r, r]]);
        assert_eq!(
            frames_of(&archive),
            [
                canvas([[r; 4]; 4]),
                second.clone(),
                second,
                canvas([[r, r, r, r], [r, b, b, r], [r, b, b, r], [r, r, r, g]]),
            ]
        );
        // And the whole of it comes out when it is tested.
        let report = archive
            .verify(&CancelToken::new(), &mut |_, _, _| {})
            .unwrap();
        assert!(report.is_whole(), "{:?}", report.bad);
        assert_eq!(report.members, 4);
    }

    #[test]
    fn what_a_frame_leaves_behind_is_what_it_says_it_leaves() {
        let dir = tempfile::tempdir().unwrap();
        let (r, b, g, n) = (RED, BLUE, GREEN, NOTHING);
        let path = write(
            dir.path(),
            "dispose.gif",
            &animation(&[
                drawn(0, 0, 4, 4, Some(0)),
                // Wiped once shown: the next frame finds a hole where it was.
                Drawn {
                    dispose: DisposalMethod::Background,
                    ..drawn(0, 0, 2, 2, Some(1))
                },
                // Gone once shown, and what it covered is back.
                Drawn {
                    dispose: DisposalMethod::Previous,
                    ..drawn(2, 2, 2, 2, Some(2))
                },
                drawn(0, 3, 1, 1, Some(1)),
            ]),
        );
        let archive = open(&path).unwrap();
        assert_eq!(
            frames_of(&archive),
            [
                canvas([[r; 4]; 4]),
                canvas([[b, b, r, r], [b, b, r, r], [r, r, r, r], [r, r, r, r]]),
                canvas([[n, n, r, r], [n, n, r, r], [r, r, g, g], [r, r, g, g]]),
                canvas([[n, n, r, r], [n, n, r, r], [r, r, r, r], [b, r, r, r]]),
            ]
        );
    }

    #[test]
    fn a_still_picture_is_not_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(
            dir.path(),
            "still.gif",
            &animation(&[drawn(0, 0, 4, 4, Some(0))]),
        );
        match open(&path) {
            Err(refusal @ ArcError::Refused { .. }) => {
                // Said in the words the panel knows it by.
                assert!(crate::one_frame(&refusal.to_string()), "{refusal}")
            }
            other => panic!("{:?}", other.map(|a| a.entries().len())),
        }
    }

    #[test]
    fn more_colours_than_a_palette_holds_still_make_a_picture() {
        let dir = tempfile::tempdir().unwrap();
        // Two frames side by side on a 32 × 16 canvas, each with 256 colours of its own.
        let mut encoder = gif::Encoder::new(Vec::new(), 32, 16, &[]).unwrap();
        for (left, tint) in [(0u16, 0u8), (16, 1)] {
            let palette: Vec<u8> = (0..=255u8).flat_map(|i| [i, tint * 255, 255 - i]).collect();
            let frame = gif::Frame {
                left,
                width: 16,
                height: 16,
                palette: Some(palette),
                buffer: (0..=255u8).collect::<Vec<u8>>().into(),
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).unwrap();
        }
        let path = write(dir.path(), "many.gif", &encoder.into_inner().unwrap());
        let archive = open(&path).unwrap();
        let first = archive
            .read("/frame-0001.gif", &CancelToken::new())
            .unwrap();
        let second = archive
            .read("/frame-0002.gif", &CancelToken::new())
            .unwrap();
        // 256 colours and the half not drawn yet is one too many to keep exactly, and the
        // second frame has 512: the picture is still the size of the canvas, the half not
        // drawn yet still a hole, and a colour still close to the one it was.
        for bytes in [&first, &second] {
            let (width, height, pixels) = picture(bytes);
            assert_eq!((width, height), (32, 16));
            assert_eq!(pixels.len(), 32 * 16 * 4);
        }
        let (_, _, pixels) = picture(&first);
        assert_eq!(pixels[3], 0xFF, "the first frame's half is drawn");
        assert_eq!(pixels[16 * 4 + 3], 0, "and the other half is not yet");
        let (_, _, pixels) = picture(&second);
        let last = &pixels[(15 * 32 + 31) * 4..];
        // Index 255 of the second palette: (255, 255, 0).
        assert!(last[0] > 200 && last[1] > 200 && last[2] < 55, "{last:?}");
    }

    #[test]
    fn the_frames_are_numbered_so_that_they_sort_as_they_play() {
        assert_eq!(frame_name(1, 2), "/frame-0001.gif");
        assert_eq!(frame_name(9999, 9999), "/frame-9999.gif");
        assert_eq!(frame_name(7, 12_345), "/frame-00007.gif");
    }

    #[test]
    fn an_animation_cut_short_is_the_frames_before_the_cut_and_never_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let whole = animation(&[
            drawn(0, 0, 4, 4, Some(0)),
            drawn(1, 1, 2, 2, Some(1)),
            drawn(0, 0, 4, 4, Some(2)),
        ]);
        // Without its last byte, which says "the end": all three frames.
        let path = write(dir.path(), "open.gif", &whole[..whole.len() - 1]);
        assert_eq!(open(&path).unwrap().entries().len(), 3);
        for cut in 0..whole.len() {
            let path = write(dir.path(), "cut.gif", &whole[..cut]);
            if let Ok(archive) = open(&path) {
                assert!(archive.entries().len() >= 2);
                for entry in archive.entries() {
                    let _ = archive.read(&entry.path, &CancelToken::new());
                }
            }
        }
        for at in 0..whole.len() {
            let mut bytes = whole.clone();
            bytes[at] ^= 0xFF;
            let path = write(dir.path(), "bad.gif", &bytes);
            if let Ok(archive) = open(&path) {
                for entry in archive.entries() {
                    let _ = archive.read(&entry.path, &CancelToken::new());
                }
            }
        }
    }

    #[test]
    fn a_canvas_too_large_to_play_is_refused_before_it_is_made() {
        let dir = tempfile::tempdir().unwrap();
        let mut bytes = animation(&[drawn(0, 0, 4, 4, Some(0)), drawn(0, 0, 4, 4, Some(1))]);
        // The declared size of the canvas: 65 535 × 65 535.
        bytes[6..10].copy_from_slice(&[0xFF; 4]);
        let path = write(dir.path(), "huge.gif", &bytes);
        let refusal = open(&path).unwrap_err().to_string();
        assert!(refusal.contains("too large"), "{refusal}");
    }

    #[test]
    fn a_frame_asked_for_past_the_end_is_not_there() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(
            dir.path(),
            "two.gif",
            &animation(&[drawn(0, 0, 4, 4, Some(0)), drawn(0, 0, 4, 4, Some(1))]),
        );
        let mut out = Vec::new();
        match copy_out(&path, "two.gif", 2, &mut out, &CancelToken::new()) {
            Err(ArcError::NoEntry { .. }) => {}
            other => panic!("{other:?}"),
        }
        let cancelled = CancelToken::new();
        cancelled.cancel();
        assert!(matches!(
            copy_out(&path, "two.gif", 1, &mut out, &cancelled),
            Err(ArcError::Cancelled)
        ));
    }
}
