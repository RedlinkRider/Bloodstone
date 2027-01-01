//! Work on the bytes of text, with the same results while loading and while
//! running.
//!
//! A text is a row of bytes, which scripts usually mean as UTF-8. Nothing
//! makes sure that it is.

/// How two texts are compared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(not(test), expect(dead_code, reason = "scripts have no text yet"))]
pub(crate) enum TextRelation {
    Equal,
    NotEqual,
    /// Equal, but the letters A to Z are the same in upper and lower case.
    Like,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl TextRelation {
    /// Whether it holds for these texts.
    // QUIRK(texts-are-ordered-by-their-bytes): seen in UZDoom 5.0.4.
    pub(crate) fn holds(self, left: &[u8], right: &[u8]) -> bool {
        match self {
            Self::Equal => left == right,
            Self::NotEqual => left != right,
            Self::Like => left.eq_ignore_ascii_case(right),
            Self::Less => left < right,
            Self::LessEqual => left <= right,
            Self::Greater => left > right,
            Self::GreaterEqual => left >= right,
        }
    }
}

#[cfg(test)]
mod tests;
