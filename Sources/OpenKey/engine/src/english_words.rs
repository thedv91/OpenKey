//! Word lists that tell an English word typed in Vietnamese mode from a Vietnamese one.

use crate::keys::*;
use crate::tables::key_code_to_character;
use std::collections::HashSet;

/// Until the lists are loaded no word is known.
#[derive(Default)]
pub struct WordLists {
    english_words: HashSet<Box<[u8]>>,
    vietnamese_syllables: HashSet<Box<[u8]>>,
}

fn read_lines(data: &[u8]) -> HashSet<Box<[u8]>> {
    let lines = || {
        data.split(|&byte| byte == b'\n' || byte == b'\r')
            .filter(|line| !line.is_empty())
    };
    // Sized before it is filled: a set that grows as it fills frees each table it outgrows, and
    // the app keeps those pages.
    let mut set = HashSet::with_capacity(lines().count());
    set.extend(lines().map(Box::from));
    set
}

impl WordLists {
    pub fn new() -> Self {
        Self::default()
    }

    /// One word per line, lowercase a-z.
    pub fn load_english_words(&mut self, data: &[u8]) {
        self.english_words = read_lines(data);
    }

    /// One syllable per line, in the spelling of [`write_spelling`].
    pub fn load_vietnamese_syllables(&mut self, data: &[u8]) {
        self.vietnamese_syllables = read_lines(data);
    }

    pub fn is_english_word(&self, letters: &[u8]) -> bool {
        self.english_words.contains(letters)
    }

    pub fn is_vietnamese_syllable(&self, spelling: &[u8]) -> bool {
        self.vietnamese_syllables.contains(spelling)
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
