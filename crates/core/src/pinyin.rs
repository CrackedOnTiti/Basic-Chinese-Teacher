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

/// The syllable of each character of a word: `túshūguǎn` for 图书馆 gives tú, shū and guǎn. An r
/// at the end stands for 儿. None when the pinyin does not fit the word.
pub fn syllables(word: &str, pinyin: &str) -> Option<Vec<String>> {
    let vowel = |c: Option<&char>| c.is_some_and(|c| "aeiou".contains(plain(*c)));
    let mut out: Vec<String> = Vec::new();
    for part in pinyin.to_lowercase().split([' ', '\'']) {
        let chars: Vec<char> = part.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let start = i;
            while i < chars.len() && !vowel(chars.get(i)) {
                i += 1;
            }
            while vowel(chars.get(i)) {
                i += 1;
            }
            // A consonant before a vowel belongs to the next syllable.
            let ends = |s: &[char]| chars[i..].starts_with(s) && !vowel(chars.get(i + s.len()));
            i += [&['n', 'g'][..], &['n'], &['r']]
                .into_iter()
                .find(|s| ends(s))
                .map_or(0, <[char]>::len);
            out.push(chars[start..i].iter().collect());
        }
    }
    let count = word.chars().count();
    if out.len() + 1 == count && word.ends_with('儿') {
        out.last_mut()?.pop();
        out.push("r".into());
    }
    (out.len() == count).then_some(out)
}

/// Whether two syllables could be written the same. One without a tone mark matches any tone.
pub fn same_sound(a: &str, b: &str) -> bool {
    let (ta, tb) = (toneless(a), toneless(b));
    ta == tb && (a == b || ta == a || tb == b)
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
    fn words_split_into_one_syllable_for_each_character() {
        for (word, pinyin, expected) in [
            ("图书馆", "túshūguǎn", "tú shū guǎn"),
            ("女儿", "nǚ'ér", "nǚ ér"),
            ("哪儿", "nǎr", "nǎ r"),
            ("一下儿", "yíxiàr", "yí xià r"),
            ("名字", "míngzi", "míng zi"),
            ("可爱", "kě'ài", "kě ài"),
        ] {
            assert_eq!(syllables(word, pinyin).unwrap().join(" "), expected);
        }
        for w in crate::content::words().unwrap() {
            assert!(syllables(&w.hanzi, &w.pinyin).is_some(), "{}", w.hanzi);
        }
    }

    #[test]
    fn a_neutral_tone_sounds_like_any_other() {
        assert!(same_sound("shēng", "sheng"));
        assert!(same_sound("tā", "tā"));
        assert!(!same_sound("mǎi", "mài"));
        assert!(!same_sound("nǎ", "nǎr"));
    }

    #[test]
    fn joined_keeps_tones() {
        assert_ne!(joined("nǎr"), joined("nàr"));
        assert_eq!(joined("Hànyǔ"), joined("hàn yǔ"));
    }
}
