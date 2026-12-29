//! Pinyin helpers for search and for telling two readings apart.

/// The plain letter under a tone mark. `ü` becomes `u`, so `nü`, `nv` and `nu` all match.
fn plain(c: char) -> char {
    match c {
        'ā' | 'á' | 'ǎ' | 'à' => 'a',
        'ē' | 'é' | 'ě' | 'è' => 'e',
        'ī' | 'í' | 'ǐ' | 'ì' => 'i',
        'ō' | 'ó' | 'ǒ' | 'ò' => 'o',
        'ū' | 'ú' | 'ǔ' | 'ù' | 'ü' | 'ǖ' | 'ǘ' | 'ǚ' | 'ǜ' => 'u',
        _ => c,
    }
}

/// Lowercase letters with their tone marks, without spaces or apostrophes.
pub fn joined(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect()
}

/// Lowercase letters without tone marks, spaces, apostrophes or tone numbers.
pub fn toneless(s: &str) -> String {
    joined(s).chars().map(plain).collect()
}

/// What the learner typed in the search box, in the same form as [`toneless`].
pub fn query(s: &str) -> String {
    toneless(s).replace('v', "u")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_spaces_and_apostrophes_go() {
        assert_eq!(toneless("nǚ'ér"), "nuer");
        assert_eq!(toneless("bú kèqi"), "bukeqi");
        assert_eq!(toneless("Tiān'ānmén"), "tiananmen");
    }

    #[test]
    fn every_way_to_type_u_umlaut_matches() {
        assert_eq!(query("nver"), "nuer");
        assert_eq!(query("nü er"), "nuer");
        assert_eq!(query("nu3 er2"), "nuer");
    }

    #[test]
    fn joined_keeps_tones() {
        assert_ne!(joined("nǎr"), joined("nàr"));
        assert_eq!(joined("Hànyǔ"), joined("hàn yǔ"));
    }
}
