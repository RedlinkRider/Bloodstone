//! Makes text from strangers harmless to show.

/// Replaces control characters, and the invisible ones that change the
/// direction of text, by their code.
pub(crate) fn escaped(characters: impl Iterator<Item = char>) -> String {
    let mut result = String::new();
    for character in characters {
        match character {
            '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {
                result.extend(character.escape_unicode());
            }
            _ if character.is_control() => result.extend(character.escape_default()),
            _ => result.push(character),
        }
    }
    result
}
