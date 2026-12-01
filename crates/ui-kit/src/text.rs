//! Small, backend-free text helpers.
//!
//! These stay outside the `widgets` feature so a headless consumer can use them
//! and, more importantly, so their tests run under the default `cargo test`
//! that CI runs for this crate.

/// Two letters for a person's name, used as the marker on an avatar.
///
/// First letters of the first two words; a single word yields its first two
/// letters. Names with no letters get `??`, which is a marker rather than a
/// guess. No locale rules: this is a visual index, not a transliteration.
pub fn initials(name: &str) -> String {
    let letters: Vec<char> = name
        .split_whitespace()
        .filter_map(|word| word.chars().find(|ch| ch.is_alphanumeric()))
        .collect();
    let mut out: String = letters.iter().take(2).collect();
    if out.is_empty() {
        out = name
            .chars()
            .filter(|ch| ch.is_alphanumeric())
            .take(2)
            .collect();
    } else if out.chars().count() == 1
        && let Some(ch) = name.chars().filter(|ch| ch.is_alphanumeric()).nth(1)
    {
        out.push(ch);
    }
    if out.is_empty() {
        "??".to_owned()
    } else {
        out.to_uppercase().chars().take(2).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_the_name() {
        assert_eq!(initials("Amina Banda"), "AB");
        assert_eq!(initials("Amina"), "AM");
        assert_eq!(initials("  joy   "), "JO");
        assert_eq!(initials(""), "??");
        assert_eq!(initials("李 小龍"), "李小");
    }
}
