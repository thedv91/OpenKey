//! The text typed in English mode, for the automatic switch to Vietnamese.

use crate::keys::*;
use crate::tables::key_code_to_character;

/// Keys kept for Backspace to go back into; older ones are dropped in halves.
const MAX_KEYS: usize = 256;

/// The keys typed in English mode since the cursor last moved.
#[derive(Default)]
pub struct EnglishLine {
    keys: Vec<u32>,
    /// The first key follows text that is not in `keys`, so a word that starts there may be the
    /// end of an older one.
    is_joined_to_older_text: bool,
}

pub fn is_letter(key: u32) -> bool {
    matches!(key_code_to_character(key & CHAR_MASK), 0x61..=0x7A)
}

impl EnglishLine {
    pub fn clear(&mut self) {
        self.keys.clear();
        self.is_joined_to_older_text = false;
    }

    /// `separator` came right after a word that was typed in Vietnamese mode.
    pub fn start_after_older_text(&mut self, separator: u32) {
        self.keys.clear();
        self.keys.push(separator);
        self.is_joined_to_older_text = true;
    }

    pub fn push(&mut self, key: u32) {
        if self.keys.len() == MAX_KEYS {
            self.keys.drain(..MAX_KEYS / 2);
            self.is_joined_to_older_text = true;
        }
        self.keys.push(key);
    }

    pub fn pop(&mut self) {
        if self.keys.pop().is_none() {
            self.is_joined_to_older_text = true;
        }
    }

    pub fn ends_with_letter(&self) -> bool {
        self.keys.last().is_some_and(|&key| is_letter(key))
    }

    pub fn keys(&self) -> &[u32] {
        &self.keys
    }

    /// The letters before `end`, unless they are the end of something longer, such as a path, a file
    /// name, a contraction or a code with digits.
    pub fn word_before(&self, end: usize) -> Option<&[u32]> {
        let start = self.keys[..end]
            .iter()
            .rposition(|&key| !is_letter(key))
            .map_or(0, |index| index + 1);
        let is_whole = match start.checked_sub(1) {
            None => !self.is_joined_to_older_text,
            Some(before) => matches!(
                char::from_u32(key_code_to_character(self.keys[before]) as u32),
                Some(' ' | '"' | '(' | '[')
            ),
        };
        is_whole.then_some(&self.keys[start..end])
    }

    /// The word that only spaces separate from the one at `word_start`, and where it starts.
    pub fn word_before_spaces(&self, word_start: usize) -> Option<(usize, &[u32])> {
        let last_key = self.keys[..word_start]
            .iter()
            .rposition(|&key| key != KEY_SPACE as u32)?;
        let end = last_key + 1;
        if end == word_start || !is_letter(self.keys[last_key]) {
            return None;
        }
        let word = self.word_before(end)?;
        Some((end - word.len(), word))
    }
}
