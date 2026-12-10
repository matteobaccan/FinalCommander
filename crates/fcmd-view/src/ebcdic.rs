//! EBCDIC: the three IBM pages a file off a mainframe or an AS/400 is most likely to be in.
//!
//! `encoding_rs` implements the encodings of the web, and EBCDIC was never one of them, so
//! these are tables of our own, as CP437 is. Each is the whole page, 256 entries from byte to
//! character, written out rather than derived from one another: the three differ in nine
//! places — the brackets, the caret, the not sign, the bar and the exclamation mark among
//! them — and those are exactly the places somebody will come here to check.
//!
//! The control half follows IBM's own mapping: `0x25` is the line feed, `0x15` the next
//! line (U+0085), `0x0D` the carriage return.

/// Which EBCDIC page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ebcdic {
    /// CCSID 37: the United States and Canada.
    Cp037,
    /// CCSID 500: "International", Western Europe's Latin-1 countries.
    Cp500,
    /// CCSID 1047: Latin-1 for open systems, what z/OS UNIX and its C compiler use.
    Cp1047,
}

impl Ebcdic {
    pub const ALL: [Ebcdic; 3] = [Ebcdic::Cp037, Ebcdic::Cp500, Ebcdic::Cp1047];

    pub fn name(self) -> &'static str {
        match self {
            Ebcdic::Cp037 => "CP037 (EBCDIC US)",
            Ebcdic::Cp500 => "CP500 (EBCDIC International)",
            Ebcdic::Cp1047 => "CP1047 (EBCDIC Latin-1 Open Systems)",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Ebcdic::Cp037 => "ibm037",
            Ebcdic::Cp500 => "ibm500",
            Ebcdic::Cp1047 => "ibm1047",
        }
    }

    /// Read a lower-cased id: `ibm037`, `cp037`, `cp-037`, `ibm-037`, and the bare number
    /// with or without its leading zero.
    pub fn parse(id: &str) -> Option<Ebcdic> {
        let number = id
            .strip_prefix("ibm")
            .or_else(|| id.strip_prefix("cp"))
            .unwrap_or(id);
        let number = number.strip_prefix('-').unwrap_or(number);
        match number {
            "037" | "37" => Some(Ebcdic::Cp037),
            "500" => Some(Ebcdic::Cp500),
            "1047" => Some(Ebcdic::Cp1047),
            _ => None,
        }
    }

    fn table(self) -> &'static [char; 256] {
        match self {
            Ebcdic::Cp037 => &CP037,
            Ebcdic::Cp500 => &CP500,
            Ebcdic::Cp1047 => &CP1047,
        }
    }

    pub fn decode(self, bytes: &[u8]) -> String {
        let table = self.table();
        bytes.iter().map(|b| table[*b as usize]).collect()
    }

    /// Every one of the 256 bytes is a character of Latin-1, so what the page can hold is
    /// exactly Latin-1.
    pub fn can_encode(self, text: &str) -> bool {
        text.chars().all(|c| (c as u32) < 0x100)
    }

    /// What cannot be written becomes the page's own question mark, `0x6F`.
    pub fn encode(self, text: &str) -> Vec<u8> {
        let table = self.table();
        text.chars()
            .map(|c| {
                table
                    .iter()
                    .position(|t| *t == c)
                    .map(|i| i as u8)
                    .unwrap_or(0x6F)
            })
            .collect()
    }
}

const CP037: [char; 256] = [
    '\u{00}', '\u{01}', '\u{02}', '\u{03}', '\u{9c}', '\u{09}', '\u{86}', '\u{7f}', '\u{97}',
    '\u{8d}', '\u{8e}', '\u{0b}', '\u{0c}', '\u{0d}', '\u{0e}', '\u{0f}', '\u{10}', '\u{11}',
    '\u{12}', '\u{13}', '\u{9d}', '\u{85}', '\u{08}', '\u{87}', '\u{18}', '\u{19}', '\u{92}',
    '\u{8f}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{1f}', '\u{80}', '\u{81}', '\u{82}', '\u{83}',
    '\u{84}', '\u{0a}', '\u{17}', '\u{1b}', '\u{88}', '\u{89}', '\u{8a}', '\u{8b}', '\u{8c}',
    '\u{05}', '\u{06}', '\u{07}', '\u{90}', '\u{91}', '\u{16}', '\u{93}', '\u{94}', '\u{95}',
    '\u{96}', '\u{04}', '\u{98}', '\u{99}', '\u{9a}', '\u{9b}', '\u{14}', '\u{15}', '\u{9e}',
    '\u{1a}', ' ', '\u{a0}', 'â', 'ä', 'à', 'á', 'ã', 'å', 'ç', 'ñ', '¢', '.', '<', '(', '+', '|',
    '&', 'é', 'ê', 'ë', 'è', 'í', 'î', 'ï', 'ì', 'ß', '!', '$', '*', ')', ';', '¬', '-', '/', 'Â',
    'Ä', 'À', 'Á', 'Ã', 'Å', 'Ç', 'Ñ', '¦', ',', '%', '_', '>', '?', 'ø', 'É', 'Ê', 'Ë', 'È', 'Í',
    'Î', 'Ï', 'Ì', '`', ':', '#', '@', '\'', '=', '"', 'Ø', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h',
    'i', '«', '»', 'ð', 'ý', 'þ', '±', '°', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 'ª', 'º',
    'æ', '¸', 'Æ', '¤', 'µ', '~', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '¡', '¿', 'Ð', 'Ý', 'Þ',
    '®', '^', '£', '¥', '·', '©', '§', '¶', '¼', '½', '¾', '[', ']', '¯', '¨', '´', '×', '{', 'A',
    'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', '\u{ad}', 'ô', 'ö', 'ò', 'ó', 'õ', '}', 'J', 'K', 'L',
    'M', 'N', 'O', 'P', 'Q', 'R', '¹', 'û', 'ü', 'ù', 'ú', 'ÿ', '\\', '÷', 'S', 'T', 'U', 'V', 'W',
    'X', 'Y', 'Z', '²', 'Ô', 'Ö', 'Ò', 'Ó', 'Õ', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
    '³', 'Û', 'Ü', 'Ù', 'Ú', '\u{9f}',
];

const CP500: [char; 256] = [
    '\u{00}', '\u{01}', '\u{02}', '\u{03}', '\u{9c}', '\u{09}', '\u{86}', '\u{7f}', '\u{97}',
    '\u{8d}', '\u{8e}', '\u{0b}', '\u{0c}', '\u{0d}', '\u{0e}', '\u{0f}', '\u{10}', '\u{11}',
    '\u{12}', '\u{13}', '\u{9d}', '\u{85}', '\u{08}', '\u{87}', '\u{18}', '\u{19}', '\u{92}',
    '\u{8f}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{1f}', '\u{80}', '\u{81}', '\u{82}', '\u{83}',
    '\u{84}', '\u{0a}', '\u{17}', '\u{1b}', '\u{88}', '\u{89}', '\u{8a}', '\u{8b}', '\u{8c}',
    '\u{05}', '\u{06}', '\u{07}', '\u{90}', '\u{91}', '\u{16}', '\u{93}', '\u{94}', '\u{95}',
    '\u{96}', '\u{04}', '\u{98}', '\u{99}', '\u{9a}', '\u{9b}', '\u{14}', '\u{15}', '\u{9e}',
    '\u{1a}', ' ', '\u{a0}', 'â', 'ä', 'à', 'á', 'ã', 'å', 'ç', 'ñ', '[', '.', '<', '(', '+', '!',
    '&', 'é', 'ê', 'ë', 'è', 'í', 'î', 'ï', 'ì', 'ß', ']', '$', '*', ')', ';', '^', '-', '/', 'Â',
    'Ä', 'À', 'Á', 'Ã', 'Å', 'Ç', 'Ñ', '¦', ',', '%', '_', '>', '?', 'ø', 'É', 'Ê', 'Ë', 'È', 'Í',
    'Î', 'Ï', 'Ì', '`', ':', '#', '@', '\'', '=', '"', 'Ø', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h',
    'i', '«', '»', 'ð', 'ý', 'þ', '±', '°', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 'ª', 'º',
    'æ', '¸', 'Æ', '¤', 'µ', '~', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '¡', '¿', 'Ð', 'Ý', 'Þ',
    '®', '¢', '£', '¥', '·', '©', '§', '¶', '¼', '½', '¾', '¬', '|', '¯', '¨', '´', '×', '{', 'A',
    'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', '\u{ad}', 'ô', 'ö', 'ò', 'ó', 'õ', '}', 'J', 'K', 'L',
    'M', 'N', 'O', 'P', 'Q', 'R', '¹', 'û', 'ü', 'ù', 'ú', 'ÿ', '\\', '÷', 'S', 'T', 'U', 'V', 'W',
    'X', 'Y', 'Z', '²', 'Ô', 'Ö', 'Ò', 'Ó', 'Õ', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
    '³', 'Û', 'Ü', 'Ù', 'Ú', '\u{9f}',
];

const CP1047: [char; 256] = [
    '\u{00}', '\u{01}', '\u{02}', '\u{03}', '\u{9c}', '\u{09}', '\u{86}', '\u{7f}', '\u{97}',
    '\u{8d}', '\u{8e}', '\u{0b}', '\u{0c}', '\u{0d}', '\u{0e}', '\u{0f}', '\u{10}', '\u{11}',
    '\u{12}', '\u{13}', '\u{9d}', '\u{85}', '\u{08}', '\u{87}', '\u{18}', '\u{19}', '\u{92}',
    '\u{8f}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{1f}', '\u{80}', '\u{81}', '\u{82}', '\u{83}',
    '\u{84}', '\u{0a}', '\u{17}', '\u{1b}', '\u{88}', '\u{89}', '\u{8a}', '\u{8b}', '\u{8c}',
    '\u{05}', '\u{06}', '\u{07}', '\u{90}', '\u{91}', '\u{16}', '\u{93}', '\u{94}', '\u{95}',
    '\u{96}', '\u{04}', '\u{98}', '\u{99}', '\u{9a}', '\u{9b}', '\u{14}', '\u{15}', '\u{9e}',
    '\u{1a}', ' ', '\u{a0}', 'â', 'ä', 'à', 'á', 'ã', 'å', 'ç', 'ñ', '¢', '.', '<', '(', '+', '|',
    '&', 'é', 'ê', 'ë', 'è', 'í', 'î', 'ï', 'ì', 'ß', '!', '$', '*', ')', ';', '^', '-', '/', 'Â',
    'Ä', 'À', 'Á', 'Ã', 'Å', 'Ç', 'Ñ', '¦', ',', '%', '_', '>', '?', 'ø', 'É', 'Ê', 'Ë', 'È', 'Í',
    'Î', 'Ï', 'Ì', '`', ':', '#', '@', '\'', '=', '"', 'Ø', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h',
    'i', '«', '»', 'ð', 'ý', 'þ', '±', '°', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 'ª', 'º',
    'æ', '¸', 'Æ', '¤', 'µ', '~', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '¡', '¿', 'Ð', '[', 'Þ',
    '®', '¬', '£', '¥', '·', '©', '§', '¶', '¼', '½', '¾', 'Ý', '¨', '¯', ']', '´', '×', '{', 'A',
    'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', '\u{ad}', 'ô', 'ö', 'ò', 'ó', 'õ', '}', 'J', 'K', 'L',
    'M', 'N', 'O', 'P', 'Q', 'R', '¹', 'û', 'ü', 'ù', 'ú', 'ÿ', '\\', '÷', 'S', 'T', 'U', 'V', 'W',
    'X', 'Y', 'Z', '²', 'Ô', 'Ö', 'Ò', 'Ó', 'Õ', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
    '³', 'Û', 'Ü', 'Ù', 'Ú', '\u{9f}',
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_digits_and_space_are_where_every_ebcdic_page_has_them() {
        for page in Ebcdic::ALL {
            assert_eq!(page.decode(&[0xC1, 0x81, 0xF0, 0x40]), "Aa0 ", "{page:?}");
            assert_eq!(page.decode(&[0xC9, 0xD1, 0xE2, 0xE9]), "IJSZ", "{page:?}");
            assert_eq!(page.decode(&[0x89, 0x91, 0xA2, 0xA9]), "ijsz", "{page:?}");
            assert_eq!(page.decode(&[0xF9, 0x4B, 0x6B, 0x60]), "9.,-", "{page:?}");
            // "Hello, World" as a mainframe would write it.
            assert_eq!(
                page.decode(&[
                    0xC8, 0x85, 0x93, 0x93, 0x96, 0x6B, 0x40, 0xE6, 0x96, 0x99, 0x93, 0x84
                ]),
                "Hello, World"
            );
            // The line feed and the carriage return are not where ASCII has them.
            assert_eq!(page.decode(&[0x25, 0x0D, 0x05]), "\n\r\t", "{page:?}");
        }
    }

    #[test]
    fn the_three_pages_differ_where_ibm_says_they_do() {
        // (byte, 037, 500, 1047)
        let table = [
            (0x4A, '¢', '[', '¢'),
            (0x4F, '|', '!', '|'),
            (0x5A, '!', ']', '!'),
            (0x5F, '¬', '^', '^'),
            (0xAD, 'Ý', 'Ý', '['),
            (0xB0, '^', '¢', '¬'),
            (0xBA, '[', '¬', 'Ý'),
            (0xBB, ']', '|', '¨'),
            (0xBD, '¨', '¨', ']'),
        ];
        for (byte, us, international, open) in table {
            assert_eq!(Ebcdic::Cp037.decode(&[byte]), us.to_string(), "{byte:#x}");
            assert_eq!(
                Ebcdic::Cp500.decode(&[byte]),
                international.to_string(),
                "{byte:#x}"
            );
            assert_eq!(
                Ebcdic::Cp1047.decode(&[byte]),
                open.to_string(),
                "{byte:#x}"
            );
        }
        // And nowhere else.
        for byte in 0..=255u8 {
            if table.iter().any(|row| row.0 == byte) {
                continue;
            }
            let us = Ebcdic::Cp037.decode(&[byte]);
            assert_eq!(Ebcdic::Cp500.decode(&[byte]), us, "{byte:#x}");
            assert_eq!(Ebcdic::Cp1047.decode(&[byte]), us, "{byte:#x}");
        }
    }

    #[test]
    fn every_page_is_latin_1_shuffled_so_every_byte_comes_back() {
        let all: Vec<u8> = (0..=255).collect();
        for page in Ebcdic::ALL {
            let text = page.decode(&all);
            let mut seen: Vec<u32> = text.chars().map(|c| c as u32).collect();
            seen.sort_unstable();
            assert_eq!(seen, (0..256).collect::<Vec<u32>>(), "{page:?}");
            assert_eq!(page.encode(&text), all, "{page:?}");
            assert!(page.can_encode(&text));
        }
    }

    #[test]
    fn what_a_page_cannot_hold_is_said_and_written_as_its_question_mark() {
        assert!(Ebcdic::Cp037.can_encode("café [1]"));
        assert!(!Ebcdic::Cp037.can_encode("€"));
        assert_eq!(Ebcdic::Cp500.encode("a€"), [0x81, 0x6F]);
        assert_eq!(Ebcdic::Cp500.decode(&[0x6F]), "?");
    }
}
