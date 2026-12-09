//! Word lists that tell an English word typed in Vietnamese mode from a Vietnamese one.

use crate::keys::*;
use crate::tables::key_code_to_character;
use std::collections::HashSet;

/// Until the lists are loaded no word is known.
#[derive(Default)]
pub struct WordLists {
    english_words: HashSet<Box<[u8]>>,
    /// The English words given back even when their keys also type a Vietnamese syllable.
    english_over_vietnamese: HashSet<Box<[u8]>>,
    vietnamese_syllables: HashSet<Box<[u8]>>,
}

/// Follows an English word of the list that wins over a Vietnamese syllable.
const OVER_VIETNAMESE_MARK: &[u8] = b"!";

fn lines(data: &[u8]) -> impl Iterator<Item = &[u8]> + Clone {
    data.split(|&byte| byte == b'\n' || byte == b'\r')
        .filter(|line| !line.is_empty())
}

fn word_set<'a>(words: impl Iterator<Item = &'a [u8]> + Clone) -> HashSet<Box<[u8]>> {
    // Sized before it is filled: a set that grows as it fills frees each table it outgrows, and
    // the app keeps those pages.
    let mut set = HashSet::with_capacity(words.clone().count());
    set.extend(words.map(Box::from));
    set
}

impl WordLists {
    pub fn new() -> Self {
        Self::default()
    }

    /// One word per line, lowercase a-z. "!" after a word makes it win over a Vietnamese
    /// syllable typed with the same keys: "of!" gives "of", not "ò".
    pub fn load_english_words(&mut self, data: &[u8]) {
        let marked_words = lines(data).filter_map(|line| line.strip_suffix(OVER_VIETNAMESE_MARK));
        self.english_over_vietnamese = word_set(marked_words);
        self.english_words = word_set(lines(data).map(|line| line.strip_suffix(OVER_VIETNAMESE_MARK).unwrap_or(line)));
    }

    /// One syllable per line, in the spelling of [`write_spelling`].
    pub fn load_vietnamese_syllables(&mut self, data: &[u8]) {
        self.vietnamese_syllables = word_set(lines(data));
    }

    pub fn is_english_word(&self, letters: &[u8]) -> bool {
        self.english_words.contains(letters)
    }

    pub fn is_english_over_vietnamese(&self, letters: &[u8]) -> bool {
        self.english_over_vietnamese.contains(letters)
    }

    pub fn is_vietnamese_syllable(&self, spelling: &[u8]) -> bool {
        self.vietnamese_syllables.contains(spelling)
    }

    /// The list leaves out syllables without marks ("can"), so this looks for the same letters
    /// with one ("cạn").
    pub fn is_syllable_without_mark(&self, letters: &mut Vec<u8>) -> bool {
        (b'1'..=b'5').any(|mark| {
            letters.push(mark);
            let is_syllable = self.is_vietnamese_syllable(letters);
            letters.pop();
            is_syllable
        })
    }
}

/// Adds the lowercase ASCII spelling of an engine word to `spelling`: "^" follows a letter with
/// a hat or đ, "+" follows ư, ơ and ă, and the number of the mark ends the word (được is
/// d^u+o+c5). The place of the mark is left out, so "hòa" and "hoà" are spelled the same.
pub fn write_spelling(word: &[u32], spelling: &mut Vec<u8>) {
    let mut mark = 0;
    for &data in word {
        spelling.push(key_code_to_character(data & CHAR_MASK) as u8);
        if data & TONE_MASK != 0 {
            spelling.push(b'^');
        }
        if data & TONEW_MASK != 0 {
            spelling.push(b'+');
        }
        for (mask, digit) in [
            (MARK1_MASK, b'1'),
            (MARK2_MASK, b'2'),
            (MARK3_MASK, b'3'),
            (MARK4_MASK, b'4'),
            (MARK5_MASK, b'5'),
        ] {
            if data & mask != 0 {
                mark = digit;
            }
        }
    }
    if mark != 0 {
        spelling.push(mark);
    }
}
