//! Upper and lower case.
// The standard library knows more characters, and others with each version of
// Unicode. Scripts are to have the same results as in UZDoom.

use std::sync::LazyLock;

use super::{encoded, first_character};

/// Small letters: the first and last of a range, the distance between two of them,
/// and how far behind each its capital is.
// All numbers were seen in UZDoom 5.0.4, with `CharUpper` and `CharLower`.
#[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
const SMALL_LETTERS: &[(u16, u16, usize, i32)] = &[
    (0x61, 0x7A, 1, -32),
    (0xDF, 0xDF, 1, 7615),
    (0xE0, 0xF6, 1, -32),
    (0xF8, 0xFE, 1, -32),
    (0xFF, 0xFF, 1, 121),
    (0x101, 0x12F, 2, -1),
    (0x133, 0x137, 2, -1),
    (0x13A, 0x148, 2, -1),
    (0x14B, 0x177, 2, -1),
    (0x17A, 0x17E, 2, -1),
    (0x183, 0x185, 2, -1),
    (0x188, 0x188, 1, -1),
    (0x18C, 0x18C, 1, -1),
    (0x192, 0x192, 1, -1),
    (0x199, 0x199, 1, -1),
    (0x1A1, 0x1A5, 2, -1),
    (0x1A8, 0x1A8, 1, -1),
    (0x1AD, 0x1AD, 1, -1),
    (0x1B0, 0x1B0, 1, -1),
    (0x1B4, 0x1B6, 2, -1),
    (0x1B9, 0x1B9, 1, -1),
    (0x1BD, 0x1BD, 1, -1),
    (0x1C6, 0x1C6, 1, -2),
    (0x1C9, 0x1C9, 1, -2),
    (0x1CC, 0x1CC, 1, -2),
    (0x1CE, 0x1DC, 2, -1),
    (0x1DF, 0x1EF, 2, -1),
    (0x1F3, 0x1F3, 1, -2),
    (0x1F5, 0x1F5, 1, -1),
    (0x1FB, 0x217, 2, -1),
    (0x253, 0x253, 1, -210),
    (0x254, 0x254, 1, -206),
    (0x257, 0x257, 1, -205),
    (0x258, 0x259, 1, -202),
    (0x25B, 0x25B, 1, -203),
    (0x260, 0x260, 1, -205),
    (0x263, 0x263, 1, -207),
    (0x268, 0x268, 1, -209),
    (0x269, 0x269, 1, -211),
    (0x26F, 0x26F, 1, -211),
    (0x272, 0x272, 1, -213),
    (0x275, 0x275, 1, -214),
    (0x283, 0x283, 1, -218),
    (0x288, 0x288, 1, -218),
    (0x28A, 0x28B, 1, -217),
    (0x292, 0x292, 1, -219),
    (0x3AC, 0x3AC, 1, -38),
    (0x3AD, 0x3AF, 1, -37),
    (0x3B1, 0x3C1, 1, -32),
    (0x3C3, 0x3CB, 1, -32),
    (0x3CC, 0x3CC, 1, -64),
    (0x3CD, 0x3CE, 1, -63),
    (0x3E3, 0x3EF, 2, -1),
    (0x430, 0x44F, 1, -32),
    (0x451, 0x45C, 1, -80),
    (0x45E, 0x45F, 1, -80),
    (0x461, 0x481, 2, -1),
    (0x491, 0x4BF, 2, -1),
    (0x4C2, 0x4C4, 2, -1),
    (0x4C8, 0x4C8, 1, -1),
    (0x4CC, 0x4CC, 1, -1),
    (0x4D1, 0x4EB, 2, -1),
    (0x4EF, 0x4F5, 2, -1),
    (0x4F9, 0x4F9, 1, -1),
    (0x561, 0x586, 1, -48),
    (0x10D0, 0x10FA, 1, 3008),
    (0x10FD, 0x10FF, 1, 3008),
    (0x1E01, 0x1E95, 2, -1),
    (0x1EA1, 0x1EF9, 2, -1),
    (0x1F00, 0x1F07, 1, 8),
    (0x1F10, 0x1F15, 1, 8),
    (0x1F20, 0x1F27, 1, 8),
    (0x1F30, 0x1F37, 1, 8),
    (0x1F40, 0x1F45, 1, 8),
    (0x1F51, 0x1F57, 2, 8),
    (0x1F60, 0x1F67, 1, 8),
    (0x1F80, 0x1F87, 1, 8),
    (0x1F90, 0x1F97, 1, 8),
    (0x1FA0, 0x1FA7, 1, 8),
    (0x1FB0, 0x1FB1, 1, 8),
    (0x1FD0, 0x1FD1, 1, 8),
    (0x1FE0, 0x1FE1, 1, 8),
    (0x24D0, 0x24E9, 1, -26),
    (0x2D00, 0x2D25, 1, -7264),
    (0x2D27, 0x2D27, 1, -7264),
    (0x2D2D, 0x2D2D, 1, -7264),
    (0xFF41, 0xFF5A, 1, -32),
];

/// The capital of each character below 65536, and its small letter.
#[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
struct Letters {
    capitals: Vec<u16>,
    small: Vec<u16>,
}

#[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
static LETTERS: LazyLock<Letters> = LazyLock::new(|| {
    let same: Vec<_> = (0..=u16::MAX).collect();
    let (mut capitals, mut small) = (same.clone(), same);
    let mut set = |letter: u16, capital: u16| {
        if let Some(entry) = capitals.get_mut(usize::from(letter)) {
            *entry = capital;
        }
        if let Some(entry) = small.get_mut(usize::from(capital)) {
            *entry = letter;
        }
    };
    // Two small letters have a capital that belongs to another one, which comes
    // later. One is the I without a dot, the other a sigma at the end of a word.
    set(0x131, 0x49);
    set(0x3C2, 0x3A3);
    for &(first, last, step, distance) in SMALL_LETTERS {
        for letter in (first..=last).step_by(step) {
            if let Ok(capital) = u16::try_from(i32::from(letter) + distance) {
                set(letter, capital);
            }
        }
    }
    // The I with a dot, which is the capital of no other.
    if let Some(entry) = small.get_mut(0x130) {
        *entry = 0x69;
    }
    Letters { capitals, small }
});

/// Whether letters become capitals or small.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
pub(crate) enum Case {
    Upper,
    Lower,
}

#[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
impl Case {
    /// The same letter in this case. Other numbers stay as they are.
    // QUIRK(upper-and-lower-case-of-few-characters): seen in UZDoom 5.0.4.
    pub(crate) fn of(self, character: i32) -> i32 {
        let letters = match self {
            Self::Upper => &LETTERS.capitals,
            Self::Lower => &LETTERS.small,
        };
        let index = usize::try_from(character).ok();
        let found = index.and_then(|it| letters.get(it));
        found.map_or(character, |it| i32::from(*it))
    }

    /// Gives a text in this case to a function, in parts. Bytes that are no UTF-8
    /// become characters of their own.
    // QUIRK(other-functions-repair-utf-8): seen in UZDoom 5.0.4.
    fn convert(self, mut text: &[u8], mut give: impl FnMut(&[u8])) {
        while let Some((character, length)) = first_character(text) {
            text = text.get(length..).unwrap_or_default();
            let character = self.of(character);
            match u8::try_from(character) {
                Ok(byte) if byte.is_ascii() => give(&[byte]),
                _ => give(&encoded(character)),
            }
        }
    }

    /// How long a text is in this case.
    pub(crate) fn length(self, text: &[u8]) -> usize {
        let mut length = 0;
        self.convert(text, |part| length += part.len());
        length
    }

    pub(crate) fn write(self, text: &[u8], to: &mut Vec<u8>) {
        self.convert(text, |part| to.extend_from_slice(part));
    }
}

#[cfg(test)]
mod tests;
