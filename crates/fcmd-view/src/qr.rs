//! A QR code of a piece of text, as rows of half blocks a terminal can show (SPEC 05 §1.18).
//!
//! The way a line of text gets from this screen to a telephone when the two share nothing
//! but a camera: an address, a key, a command. The symbol is made by `qrcodegen`; what is
//! here is the choice of what to ask it for — bytes, the lowest error correction, which is
//! what fits most on a screen that is not scratched or folded — and the drawing.
//!
//! One row of text is two rows of modules, the upper half of a cell and the lower: `▀`, `▄`,
//! `█` and a space, to be drawn black on white. A cell is about twice as tall as it is wide,
//! so the modules come out square.

use qrcodegen::{QrCode, QrCodeEcc, QrSegment, Version};

/// The most a QR code holds as bytes at the lowest error correction: version 40.
pub const MAX_BYTES: usize = 2953;

/// The light border a reader needs around the symbol, in modules. The standard's four.
pub const QUIET: usize = 4;

/// A QR code's modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Qr {
    size: usize,
    version: u8,
    dark: Vec<bool>,
}

impl Qr {
    /// The code for these bytes; `None` when they are more than a QR code holds.
    ///
    /// The text is always one byte segment at error correction L, in the smallest version
    /// that takes it, with the mask the standard's penalty rules choose.
    pub fn of(data: &[u8]) -> Option<Qr> {
        if data.len() > MAX_BYTES {
            return None;
        }
        let segments = [QrSegment::make_bytes(data)];
        let code = QrCode::encode_segments_advanced(
            &segments,
            QrCodeEcc::Low,
            Version::MIN,
            Version::MAX,
            None,
            false,
        )
        .ok()?;
        let size = code.size() as usize;
        let mut dark = Vec::with_capacity(size * size);
        for y in 0..size {
            for x in 0..size {
                dark.push(code.get_module(x as i32, y as i32));
            }
        }
        Some(Qr {
            size,
            version: code.version().value(),
            dark,
        })
    }

    /// Modules per side, without the border: 21 for version 1, four more for each after.
    pub fn size(&self) -> usize {
        self.size
    }

    /// The version, 1 to 40.
    pub fn version(&self) -> u8 {
        self.version
    }

    /// Is the module in column `x` of row `y` dark? Anything outside the symbol is light.
    pub fn dark(&self, x: usize, y: usize) -> bool {
        x < self.size && y < self.size && self.dark[y * self.size + x]
    }

    /// How many columns the drawing takes: the symbol and its border on both sides.
    pub fn columns(&self) -> usize {
        self.size + 2 * QUIET
    }

    /// The drawing, border included: every row [`Qr::columns`] characters wide, and half
    /// as many rows as columns, rounded up. To be put black on white.
    pub fn rows(&self) -> Vec<String> {
        let side = self.columns();
        // A module of the border, or past the last row when the side is odd, is light.
        let at = |x: usize, y: usize| x >= QUIET && y >= QUIET && self.dark(x - QUIET, y - QUIET);
        (0..side.div_ceil(2))
            .map(|row| {
                (0..side)
                    .map(|x| match (at(x, 2 * row), at(x, 2 * row + 1)) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        (false, false) => ' ',
                    })
                    .collect()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A finder pattern with its corner at `(x, y)`: a dark ring, a light ring, a dark
    /// three-by-three heart.
    fn finder_at(qr: &Qr, x: usize, y: usize) -> bool {
        (0..7).all(|dy| {
            (0..7).all(|dx| {
                let ring = dx.min(dy).min(6 - dx).min(6 - dy);
                qr.dark(x + dx, y + dy) == (ring != 1)
            })
        })
    }

    /// The fifteen format bits beside the top-left finder, as the standard lays them out.
    fn format_bits(qr: &Qr) -> u32 {
        let mut bits = 0u32;
        for i in 0..15 {
            let (x, y) = match i {
                0..=5 => (8, i),
                6 => (8, 7),
                7 => (8, 8),
                8 => (7, 8),
                _ => (14 - i, 8),
            };
            bits |= u32::from(qr.dark(x, y)) << i;
        }
        bits ^ 0x5412
    }

    /// Is the mask of this number on at `(x, y)`?
    fn masked(mask: u32, x: usize, y: usize) -> bool {
        match mask {
            0 => (x + y).is_multiple_of(2),
            1 => y.is_multiple_of(2),
            2 => x.is_multiple_of(3),
            3 => (x + y).is_multiple_of(3),
            4 => (x / 3 + y / 2).is_multiple_of(2),
            5 => x * y % 2 + x * y % 3 == 0,
            6 => (x * y % 2 + x * y % 3).is_multiple_of(2),
            _ => ((x + y) % 2 + x * y % 3).is_multiple_of(2),
        }
    }

    /// Read a version 1 symbol the way a reader does, short of correcting errors: take the
    /// mask off, walk the columns in pairs from the right, and read the byte segment out
    /// of the codewords. Version 1 has one block and no alignment pattern, so the data
    /// codewords are simply the first ones.
    fn read_version_1(qr: &Qr) -> Vec<u8> {
        assert_eq!(qr.size(), 21);
        let size = 21usize;
        let function = |x: usize, y: usize| {
            (x < 9 && y < 9) || (x >= 13 && y < 9) || (x < 9 && y >= 13) || x == 6 || y == 6
        };
        let mask = (format_bits(qr) >> 10) & 7;
        let mut bits: Vec<bool> = Vec::new();
        let mut right = size as i32 - 1;
        while right >= 1 {
            if right == 6 {
                right = 5;
            }
            for vert in 0..size {
                for j in 0..2 {
                    let x = (right - j) as usize;
                    let upward = ((right + 1) & 2) == 0;
                    let y = if upward { size - 1 - vert } else { vert };
                    if !function(x, y) {
                        bits.push(qr.dark(x, y) != masked(mask, x, y));
                    }
                }
            }
            right -= 2;
        }
        let number = |from: usize, len: usize| {
            bits[from..from + len]
                .iter()
                .fold(0usize, |n, bit| (n << 1) | usize::from(*bit))
        };
        assert_eq!(number(0, 4), 0b0100, "a byte segment");
        let count = number(4, 8);
        (0..count).map(|i| number(12 + 8 * i, 8) as u8).collect()
    }

    #[test]
    fn a_short_text_is_a_version_1_symbol_that_reads_back() {
        for text in ["HELLO", "https://e.example", "città"] {
            let qr = Qr::of(text.as_bytes()).expect("short enough");
            assert_eq!((qr.version(), qr.size()), (1, 21), "{text}");
            assert_eq!(read_version_1(&qr), text.as_bytes(), "{text}");
        }
        // Seventeen bytes are what version 1 holds at this level; one more is version 2.
        assert_eq!(Qr::of(&[b'x'; 17]).unwrap().version(), 1);
        assert_eq!(Qr::of(&[b'x'; 18]).unwrap().version(), 2);
    }

    #[test]
    fn the_symbol_has_what_a_reader_looks_for() {
        for len in [0usize, 5, 100, 1000, MAX_BYTES] {
            let data: Vec<u8> = (0..len).map(|i| b'a' + (i % 26) as u8).collect();
            let qr = Qr::of(&data).expect("it fits");
            let size = qr.size();
            assert_eq!(size, 17 + 4 * qr.version() as usize, "{len}");
            // The three finders, and no fourth.
            assert!(finder_at(&qr, 0, 0), "{len}");
            assert!(finder_at(&qr, size - 7, 0), "{len}");
            assert!(finder_at(&qr, 0, size - 7), "{len}");
            assert!(!finder_at(&qr, size - 7, size - 7), "{len}");
            // The light separators inside them, the timing lines between them, and the
            // one module that is always dark.
            assert!((0..8).all(|i| !qr.dark(7, i) && !qr.dark(i, 7)), "{len}");
            assert!(
                (8..size - 8).all(|i| qr.dark(i, 6) == (i % 2 == 0)),
                "{len}"
            );
            assert!(
                (8..size - 8).all(|i| qr.dark(6, i) == (i % 2 == 0)),
                "{len}"
            );
            assert!(qr.dark(8, size - 8), "{len}");
            // The format: error correction L, written `01`, and its check bits right —
            // a multiple of the generator leaves no remainder.
            let format = format_bits(&qr);
            assert_eq!(format >> 13, 0b01, "{len}");
            let mut rest = format;
            for bit in (10..15).rev() {
                if (rest >> bit) & 1 == 1 {
                    rest ^= 0x537 << (bit - 10);
                }
            }
            assert_eq!(rest, 0, "{len}");
        }
        assert_eq!(Qr::of(&[b'x'; 100]).unwrap().version(), 5);
        assert_eq!(Qr::of(&vec![b'x'; MAX_BYTES]).unwrap().version(), 40);
        assert_eq!(Qr::of(&vec![b'x'; MAX_BYTES + 1]), None);
    }

    #[test]
    fn the_drawing_is_two_modules_to_a_row_inside_its_border() {
        let qr = Qr::of(b"HELLO").unwrap();
        let rows = qr.rows();
        // 21 modules and four of border each side, two module rows to a row of text.
        assert_eq!(qr.columns(), 29);
        assert_eq!(rows.len(), 15);
        assert!(rows.iter().all(|r| r.chars().count() == 29), "{rows:?}");
        let blank = " ".repeat(29);
        assert_eq!(rows[0], blank);
        assert_eq!(rows[1], blank);
        // Module rows 0 and 1: the top of the finders — a full line over a hollow one.
        assert!(rows[2].starts_with("    █▀▀▀▀▀█ "), "{:?}", rows[2]);
        assert!(rows[2].ends_with(" █▀▀▀▀▀█    "), "{:?}", rows[2]);
        // Module rows 2 and 3: the heart of the finder, three dark between two light.
        assert!(rows[3].starts_with("    █ ███ █ "), "{:?}", rows[3]);
        // Module rows 6 and 7: the foot of the finders over the separator.
        assert!(rows[5].starts_with("    ▀▀▀▀▀▀▀ "), "{:?}", rows[5]);
        // The symbol ends on module row 20, the upper half of row 12; then the border.
        assert!(rows[12].starts_with("    ▀▀▀▀▀▀▀ "), "{:?}", rows[12]);
        assert!(
            rows[12].chars().all(|c| c == ' ' || c == '▀'),
            "{:?}",
            rows[12]
        );
        assert_eq!(rows[13], blank);
        assert_eq!(rows[14], blank);
        // Every row keeps the border at both ends.
        assert!(rows
            .iter()
            .all(|r| r.starts_with("    ") && r.ends_with("    ")));
        // And every cell says what its two modules are.
        for (row, text) in rows.iter().enumerate() {
            for (x, c) in text.chars().enumerate() {
                let at = |y: usize| x >= QUIET && y >= QUIET && qr.dark(x - QUIET, y - QUIET);
                let want = match (at(2 * row), at(2 * row + 1)) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                };
                assert_eq!(c, want, "row {row}, column {x}");
            }
        }
    }
}
