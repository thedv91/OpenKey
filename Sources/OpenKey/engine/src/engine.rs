//! Turns the keys of a word into Vietnamese text.
//!
//! The engine never touches the screen. For every key it fills [`HookState`], which tells the app
//! how many characters to delete and which ones to type instead.

use crate::english_line::{EnglishLine, is_letter};
use crate::english_words::{WordLists, write_spelling};
use crate::keys::*;
use crate::macros::Macros;
use crate::tables::*;

/// Longest word the engine edits. Older characters of a longer word are kept aside.
pub const MAX_BUFF: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyEvent {
    Keyboard,
    Mouse,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyEventState {
    KeyDown,
    KeyUp,
    MouseDown,
    MouseUp,
}

/// What the app does with the key: values of [`HookState::code`].
pub const DO_NOTHING: u8 = 0;
pub const WILL_PROCESS: u8 = 1;
pub const RESTORE: u8 = 3;
pub const REPLACE_MACRO: u8 = 4;
/// Restore the keys of a misspelled word, then start a new word.
pub const RESTORE_AND_START_NEW_SESSION: u8 = 5;

/// Values of [`HookState::ext_code`].
pub const EXT_WORD_BREAK: u8 = 1;
pub const EXT_DELETE: u8 = 2;
pub const EXT_NORMAL_KEY: u8 = 3;
/// The app must not send its empty placeholder character before this replacement.
pub const EXT_NO_EMPTY_CHARACTER: u8 = 4;

pub const INPUT_TELEX: i32 = 0;
pub const INPUT_VNI: i32 = 1;
pub const INPUT_SIMPLE_TELEX_1: i32 = 2;
pub const INPUT_SIMPLE_TELEX_2: i32 = 3;

/// Values of [`HookState::language_switch`].
pub const KEEP_LANGUAGE: u8 = 0;
pub const SWITCH_TO_ENGLISH: u8 = 1;
pub const SWITCH_TO_VIETNAMESE: u8 = 2;

/// One or two English words in a Vietnamese sentence ("deploy lên server", "pull request này") are
/// not a change of language. A switch there costs the word that ends the message: English mode
/// leaves a word before "." or Return as it was typed.
const ENGLISH_WORDS_BEFORE_SWITCH: u8 = 3;

/// Two keys alone are more often a command or an abbreviation (dd, ur) than a Vietnamese word.
/// Before a longer Vietnamese word they come out as in Vietnamese mode.
const MIN_KEYS_TO_SWITCH: usize = 3;

/// The app deletes less than `MAX_BUFF` characters, and one of them can be the empty character it
/// types to close a browser suggestion.
const MAX_REPLACED_KEYS: usize = MAX_BUFF - 2;

/// The engine's answer to one key.
#[derive(Clone, Debug)]
pub struct HookState {
    pub code: u8,
    pub backspace_count: u8,
    pub new_char_count: u8,
    pub ext_code: u8,
    /// The characters to type, last one first.
    pub char_data: [u32; MAX_BUFF],
    /// The keys of the word being typed, compared with the macro shortcuts.
    pub macro_key: Vec<u32>,
    /// The text of the macro to type when `code` is [`REPLACE_MACRO`].
    pub macro_data: Vec<u32>,
    /// The language the app types in from the next key on.
    pub language_switch: u8,
}

/// The settings the engine reads. A value other than 0 turns a switch on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub input_type: i32,
    pub free_mark: i32,
    pub code_table: i32,
    pub check_spelling: i32,
    pub use_modern_orthography: i32,
    pub quick_telex: i32,
    pub restore_if_wrong_spelling: i32,
    pub use_macro: i32,
    pub auto_caps_macro: i32,
    pub upper_case_first_char: i32,
    pub allow_consonant_zfwj: i32,
    pub quick_start_consonant: i32,
    pub quick_end_consonant: i32,
    pub restore_on_esc: i32,
    pub restore_english_word: i32,
    /// Only works together with `restore_english_word`, and not with VNI, where "a1" can be a
    /// real name.
    pub auto_switch_language: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TypedKeyRole {
    AddsChar,
    /// Adds a tone or a mark: the second "a" of "aa", the "s" of "as".
    ModifiesChar,
    /// Takes a tone or a mark back and adds itself: the third "a" of "aaa".
    CancelsModifier,
}

/// A key typed for the current word. Each key remembers the character it belongs to, so deleting
/// a character also drops every key that built it (deleting "ứ" drops u, w and s).
#[derive(Clone, Copy, Debug)]
struct TypedKey {
    key: u32,
    /// Position in the word, or [`MARK_CHAR_INDEX`].
    char_index: u8,
    role: TypedKeyRole,
}

/// A mark can move to another vowel while the word grows, so mark keys have no fixed character.
const MARK_CHAR_INDEX: u8 = 0xFF;

/// Whether Backspace brings back the word that one of the other language replaced. The first
/// Backspace takes the space or punctuation that ended the word, the second one undoes. Any other
/// key, a click or a new session in between ends the chance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RestoreUndo {
    Unavailable,
    /// The app has yet to start the new session of [`RESTORE_AND_START_NEW_SESSION`], which must
    /// not end the chance.
    AwaitsNewSession,
    OnSecondBackspace,
    OnNextBackspace,
}

/// Whether the word being typed in English mode, or the next one, stays as it is typed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EnglishWordKept {
    No,
    /// The user switched to English just before it. A Vietnamese word after it shows that it was
    /// meant to be Vietnamese too.
    UntilVietnameseWord,
    /// The user took back the Vietnamese word, or turned the engine off for this one.
    Always,
}

/// A word and the keys that typed it. The typing history holds the word of the other language
/// that is on the screen, and no keys.
struct ReplacedWord {
    /// The keys were typed in English mode and can be several words: there are no `typed_keys`,
    /// and the mode comes back too.
    is_english: bool,
    /// The characters on the screen that took the place of English keys.
    vietnamese_length: u8,
    characters: [u32; MAX_BUFF],
    length: u8,
    typed_keys: Vec<TypedKey>,
}

#[rustfmt::skip]
const CHAR_KEY_CODE: u128 = key_set(&[
    KEY_BACKQUOTE, KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9, KEY_0, KEY_MINUS,
    KEY_EQUALS, KEY_LEFT_BRACKET, KEY_RIGHT_BRACKET, KEY_BACK_SLASH, KEY_SEMICOLON, KEY_QUOTE,
    KEY_COMMA, KEY_DOT, KEY_SLASH,
]);

#[rustfmt::skip]
const BREAK_CODE: u128 = key_set(&[
    KEY_ESC, KEY_TAB, KEY_ENTER, KEY_RETURN, KEY_LEFT, KEY_RIGHT, KEY_DOWN, KEY_UP, KEY_COMMA,
    KEY_DOT, KEY_SLASH, KEY_SEMICOLON, KEY_QUOTE, KEY_BACK_SLASH, KEY_MINUS, KEY_EQUALS,
    KEY_BACKQUOTE,
]);

#[rustfmt::skip]
const MACRO_BREAK_CODE: u128 = key_set(&[
    KEY_RETURN, KEY_COMMA, KEY_DOT, KEY_SLASH, KEY_SEMICOLON, KEY_QUOTE, KEY_BACK_SLASH,
    KEY_MINUS, KEY_EQUALS,
]);

/// The keys of each input type, in the order: sắc, huyền, hỏi, ngã, nặng, â, ô, ê, w, đ, remove mark.
const PROCESSING_CHAR: [[u16; 11]; 4] = [
    [
        KEY_S, KEY_F, KEY_R, KEY_X, KEY_J, KEY_A, KEY_O, KEY_E, KEY_W, KEY_D, KEY_Z,
    ],
    [
        KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_6, KEY_7, KEY_8, KEY_9, KEY_0,
    ],
    [
        KEY_S, KEY_F, KEY_R, KEY_X, KEY_J, KEY_A, KEY_O, KEY_E, KEY_W, KEY_D, KEY_Z,
    ],
    [
        KEY_S, KEY_F, KEY_R, KEY_X, KEY_J, KEY_A, KEY_O, KEY_E, KEY_W, KEY_D, KEY_Z,
    ],
];

fn is_char_key_code(key: u16) -> bool {
    is_in_key_set(CHAR_KEY_CODE, key)
}

fn is_macro_break_code(key: u16) -> bool {
    is_in_key_set(MACRO_BREAK_CODE, key)
}

fn is_bracket_key(key: u16) -> bool {
    key == KEY_LEFT_BRACKET || key == KEY_RIGHT_BRACKET
}

fn is_break_key(key: u16) -> bool {
    is_in_key_set(BREAK_CODE, key)
}

fn is_word_break(event: KeyEvent, key: u16) -> bool {
    event == KeyEvent::Mouse || is_break_key(key)
}

fn caps_bit(is_caps: bool) -> u32 {
    if is_caps { CAPS_MASK } else { 0 }
}

/// Replaces `letters` by the lowercase letters of the keys, as the English list has them.
fn write_letters(keys: impl Iterator<Item = u32>, letters: &mut Vec<u8>) {
    letters.clear();
    letters.extend(keys.map(|key| key_code_to_character(key & CHAR_MASK) as u8));
}

/// Caps Lock only changes letters, and Shift + Space is a space.
fn separator_key(data: u16, caps_status: u8) -> u32 {
    data as u32 | caps_bit(caps_status == 1 && data != KEY_SPACE)
}

/// The character of the code table for a word character, or the key itself when it has none.
pub fn character_code(code_table: i32, data: u32) -> u32 {
    let table = CODE_TABLE[code_table as usize];
    let plain = data & !STANDALONE_MASK;
    // only letters with a mark, a hat or a horn are in the table
    if data & (MARK_MASK | TONE_MASK | TONEW_MASK) == 0 {
        return plain;
    }

    let caps_elem = if data & CAPS_MASK != 0 { 0 } else { 1 };
    let mut key = data & CHAR_MASK;
    if data & MARK_MASK != 0 {
        let mut mark_elem: i32 = match data & MARK_MASK {
            MARK1_MASK => 0,
            MARK2_MASK => 2,
            MARK3_MASK => 4,
            MARK4_MASK => 6,
            MARK5_MASK => 8,
            _ => -2,
        };
        mark_elem += caps_elem;
        // a, o, u and e without a hat or a horn share one row with their hat and horn forms
        if matches!(key as u16, KEY_A | KEY_O | KEY_U | KEY_E) && data & (TONE_MASK | TONEW_MASK) == 0 {
            mark_elem += 4;
        }
        if data & TONE_MASK != 0 {
            key |= TONE_MASK;
        } else if data & TONEW_MASK != 0 {
            key |= TONEW_MASK;
        }
        match table.iter().find(|row| row.0 == key) {
            Some(row) => row.1[mark_elem as usize] as u32 | CHAR_CODE_MASK,
            None => plain,
        }
    } else {
        let Some(row) = table.iter().find(|row| row.0 == key) else {
            return plain;
        };
        let tone_elem = if data & TONE_MASK != 0 { 0 } else { 2 };
        row.1[caps_elem as usize + tone_elem] as u32 | CHAR_CODE_MASK
    }
}

/// What was typed before the current word, last thing last: words, runs of spaces and runs of
/// punctuation. They share one buffer, so remembering a word allocates nothing.
#[derive(Default)]
struct TypingHistory {
    data: Vec<u32>,
    /// Where each entry ends in `data`.
    ends: Vec<usize>,
}

impl TypingHistory {
    fn clear(&mut self) {
        self.data.clear();
        self.ends.clear();
    }

    fn push(&mut self, entry: &[u32]) {
        self.data.extend_from_slice(entry);
        self.ends.push(self.data.len());
    }

    fn push_repeated(&mut self, value: u32, count: usize) {
        self.data.resize(self.data.len() + count, value);
        self.ends.push(self.data.len());
    }

    fn last(&self) -> Option<&[u32]> {
        let end = *self.ends.last()?;
        let start = self.ends.len().checked_sub(2).map_or(0, |before| self.ends[before]);
        Some(&self.data[start..end])
    }

    fn pop(&mut self) {
        self.ends.pop();
        self.data.truncate(self.ends.last().copied().unwrap_or(0));
    }
}

pub struct Engine {
    pub options: Options,
    pub hook: HookState,
    pub macros: Macros,
    pub words: WordLists,

    /// The word being typed. Each element is a key code plus the flag bits of `keys`.
    /// Slots at and after `index` keep what an earlier word left there, and the mark rules read
    /// them, so the buffer is never cleared.
    typing_word: [u32; MAX_BUFF],
    index: u8,
    /// The start of a word longer than the buffer.
    long_word_helper: Vec<u32>,
    /// The words, spaces and punctuation typed before the current word, so Backspace can go back
    /// into them.
    typing_states: TypingHistory,

    typed_keys: Vec<TypedKey>,
    /// False when the word has characters whose keys are unknown: it came back from the typing
    /// history, or it is longer than the buffer. Restoring it would delete those characters.
    has_all_typed_keys: bool,
    /// Keep the rest of the word as typed.
    is_restored_by_esc: bool,
    /// The user took this word back from English: do not replace it again.
    is_kept_vietnamese: bool,
    restore_undo: RestoreUndo,
    /// The word `restore_undo` brings back.
    replaced_word: ReplacedWord,

    temp_disable_key: bool,
    is_correct: bool,
    is_changed: bool,
    vowel_count: u8,
    vowel_start_index: u8,
    vowel_end_index: u8,
    vowel_will_set_mark: u8,
    is_caps: bool,
    space_count: i32,
    has_handled_macro: bool,
    /// For "upper case the first letter": 2 means the next letter starts a sentence.
    upper_case_status: u8,
    special_char: Vec<u32>,
    /// The letters of a word while it is looked up in the word lists; kept to allocate once.
    word_letters: Vec<u8>,
    use_spell_checking_before: bool,
    has_handle_quick_consonant: bool,
    will_temp_off_engine: bool,

    english_line: EnglishLine,
    english_word_kept: EnglishWordKept,
    /// Clearly English words typed one after the other in Vietnamese mode.
    english_word_run: u8,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            options: Options::default(),
            hook: HookState {
                code: DO_NOTHING,
                backspace_count: 0,
                new_char_count: 0,
                ext_code: 0,
                char_data: [0; MAX_BUFF],
                macro_key: Vec::new(),
                macro_data: Vec::new(),
                language_switch: KEEP_LANGUAGE,
            },
            macros: Macros::new(),
            words: WordLists::new(),
            typing_word: [0; MAX_BUFF],
            index: 0,
            long_word_helper: Vec::new(),
            typing_states: TypingHistory::default(),
            typed_keys: Vec::new(),
            has_all_typed_keys: true,
            is_restored_by_esc: false,
            is_kept_vietnamese: false,
            restore_undo: RestoreUndo::Unavailable,
            replaced_word: ReplacedWord {
                is_english: false,
                vietnamese_length: 0,
                characters: [0; MAX_BUFF],
                length: 0,
                typed_keys: Vec::new(),
            },
            temp_disable_key: false,
            is_correct: false,
            is_changed: false,
            vowel_count: 0,
            vowel_start_index: 0,
            vowel_end_index: 0,
            vowel_will_set_mark: 0,
            is_caps: false,
            space_count: 0,
            has_handled_macro: false,
            upper_case_status: 0,
            special_char: Vec::new(),
            word_letters: Vec::new(),
            use_spell_checking_before: false,
            has_handle_quick_consonant: false,
            will_temp_off_engine: false,
            english_line: EnglishLine::default(),
            english_word_kept: EnglishWordKept::No,
            english_word_run: 0,
        }
    }

    /// Forgets the word and the typing history. Call before the first key.
    pub fn init(&mut self) {
        self.index = 0;
        self.clear_typed_keys();
        self.restore_undo = RestoreUndo::Unavailable;
        self.use_spell_checking_before = self.options.check_spelling != 0;
        self.typing_states.clear();
        self.long_word_helper.clear();
        self.english_line.clear();
        self.english_word_kept = EnglishWordKept::No;
        self.english_word_run = 0;
    }

    /// Forgets everything typed, keeping the settings, the macros and the word lists.
    /// For use after a key made the engine fail: the state it left behind cannot be trusted.
    pub fn reset_after_fault(&mut self) {
        let mut fresh = Engine::new();
        fresh.options = self.options;
        fresh.options.check_spelling = self.use_spell_checking_before as i32;
        fresh.use_spell_checking_before = self.use_spell_checking_before;
        std::mem::swap(&mut fresh.macros, &mut self.macros);
        std::mem::swap(&mut fresh.words, &mut self.words);
        fresh.hook.ext_code = EXT_WORD_BREAK;
        *self = fresh;
    }

    // Word access. An index outside the buffer panics; the caller of the engine turns that into
    // `reset_after_fault`.

    fn tw(&self, index: i32) -> u32 {
        self.typing_word[index as usize]
    }

    fn tw_mut(&mut self, index: i32) -> &mut u32 {
        &mut self.typing_word[index as usize]
    }

    fn chr(&self, index: i32) -> u16 {
        self.tw(index) as u16
    }

    fn len(&self) -> i32 {
        self.index as i32
    }

    fn vsi(&self) -> i32 {
        self.vowel_start_index as i32
    }

    fn vei(&self) -> i32 {
        self.vowel_end_index as i32
    }

    fn vwsm(&self) -> i32 {
        self.vowel_will_set_mark as i32
    }

    fn set_hook_char(&mut self, index: i32, data: u32) {
        self.hook.char_data[index as usize] = data;
    }

    fn get(&self, data: u32) -> u32 {
        character_code(self.options.code_table, data)
    }

    // The keys of the current input type.

    fn processing_char(&self, role: usize) -> u16 {
        PROCESSING_CHAR[self.options.input_type as usize][role]
    }

    fn is_vni(&self) -> bool {
        self.options.input_type == INPUT_VNI
    }

    fn is_key_s(&self, key: u16) -> bool {
        self.processing_char(0) == key
    }

    fn is_key_f(&self, key: u16) -> bool {
        self.processing_char(1) == key
    }

    fn is_key_r(&self, key: u16) -> bool {
        self.processing_char(2) == key
    }

    fn is_key_x(&self, key: u16) -> bool {
        self.processing_char(3) == key
    }

    fn is_key_j(&self, key: u16) -> bool {
        self.processing_char(4) == key
    }

    fn is_key_double(&self, key: u16) -> bool {
        if self.is_vni() {
            self.processing_char(6) == key
        } else {
            self.processing_char(5) == key || self.processing_char(6) == key || self.processing_char(7) == key
        }
    }

    fn is_key_w(&self, key: u16) -> bool {
        if self.is_vni() {
            self.processing_char(8) == key || self.processing_char(7) == key
        } else {
            self.processing_char(8) == key
        }
    }

    fn is_key_d(&self, key: u16) -> bool {
        self.processing_char(9) == key
    }

    fn is_key_z(&self, key: u16) -> bool {
        self.processing_char(10) == key
    }

    fn is_mark_key(&self, key: u16) -> bool {
        if self.is_vni() {
            matches!(key, KEY_1 | KEY_2 | KEY_3 | KEY_5 | KEY_4)
        } else {
            matches!(key, KEY_S | KEY_F | KEY_R | KEY_J | KEY_X)
        }
    }

    /// A key that may change the word instead of adding a letter.
    fn is_special_key(&self, key: u16) -> bool {
        match self.options.input_type {
            INPUT_TELEX => matches!(
                key,
                KEY_W
                    | KEY_E
                    | KEY_R
                    | KEY_O
                    | KEY_LEFT_BRACKET
                    | KEY_RIGHT_BRACKET
                    | KEY_A
                    | KEY_S
                    | KEY_D
                    | KEY_F
                    | KEY_J
                    | KEY_Z
                    | KEY_X
            ),
            INPUT_VNI => is_number_key(key),
            INPUT_SIMPLE_TELEX_1 | INPUT_SIMPLE_TELEX_2 => matches!(
                key,
                KEY_W | KEY_E | KEY_R | KEY_O | KEY_A | KEY_S | KEY_D | KEY_F | KEY_J | KEY_Z | KEY_X
            ),
            _ => false,
        }
    }

    fn is_quick_telex_key(&self, key: u16) -> bool {
        self.index > 0
            && matches!(key, KEY_C | KEY_G | KEY_K | KEY_N | KEY_Q | KEY_P | KEY_T)
            && self.chr(self.len() - 1) == key
    }

    fn set_key_data(&mut self, index: u8, key_code: u16, is_caps: bool) {
        if index as usize >= MAX_BUFF {
            return;
        }
        self.typing_word[index as usize] = key_code as u32 | caps_bit(is_caps);
    }

    /// Sets `temp_disable_key` when the word cannot be Vietnamese.
    fn check_spelling(&mut self, force_check_vowel: bool) {
        let mut spelling_ok = false;
        let mut spelling_vowel_ok = true;
        let index = self.len();
        let mut end = index;
        if index > 0 && self.chr(index - 1) == KEY_RIGHT_BRACKET {
            end = index - 1;
        }

        if end > 0 {
            let quick_start_mask = if self.options.quick_start_consonant != 0 {
                END_CONSONANT_MASK
            } else {
                0
            };
            let allow_mask = if self.options.allow_consonant_zfwj != 0 {
                CONSONANT_ALLOW_MASK
            } else {
                0
            };
            let quick_end_mask = if self.options.quick_end_consonant != 0 {
                END_CONSONANT_MASK
            } else {
                0
            };

            // first consonant
            let mut j: i32 = 0;
            if is_consonant(self.chr(0)) {
                for row in CONSONANT_TABLE {
                    let mut is_wrong = (end as usize) < row.len();
                    j = 0;
                    while (j as usize) < row.len() {
                        let consonant = row[j as usize];
                        if end > j
                            && (consonant & !quick_start_mask) != self.chr(j)
                            && (consonant & !allow_mask) != self.chr(j)
                        {
                            is_wrong = true;
                            break;
                        }
                        j += 1;
                    }
                    if !is_wrong {
                        break;
                    }
                }
            }

            if j == end {
                // a word of consonants only, such as "d"
                spelling_ok = true;
            }

            // vowels
            let mut k = j;
            self.vowel_start_index = k as u8;
            if self.chr(self.vsi()) == KEY_U && k > 0 && k < end - 1 && self.chr(self.vsi() - 1) == KEY_Q {
                // the "u" of "qu" belongs to the consonant: "quét"
                k += 1;
                j = k;
                self.vowel_start_index = k as u8;
            } else if index >= 2 && self.chr(0) == KEY_G && self.chr(1) == KEY_I && is_consonant(self.chr(2)) {
                // the "i" of "gìn" is its vowel
                k = 1;
                j = 1;
                self.vowel_start_index = 1;
            }
            for _ in 0..3 {
                if k < end && !is_consonant(self.chr(k)) {
                    k += 1;
                    self.vowel_end_index = k as u8;
                }
            }
            if k > j {
                spelling_vowel_ok = false;
                if k - j > 1 && force_check_vowel {
                    for vowels in rows(VOWEL_COMBINE, self.chr(j)) {
                        let mut is_wrong = false;
                        let mut ii: i32 = 1;
                        while (ii as usize) < vowels.len() {
                            let at = j + ii - 1;
                            if at < end
                                && vowels[ii as usize]
                                    != (self.chr(at) as u32 | (self.tw(at) & (TONEW_MASK | TONE_MASK)))
                            {
                                is_wrong = true;
                                break;
                            }
                            ii += 1;
                        }
                        let after = j + ii - 1;
                        if is_wrong || (k < end && vowels[0] == 0) || (after < end && !is_consonant(self.chr(after))) {
                            continue;
                        }
                        spelling_vowel_ok = true;
                        break;
                    }
                } else if !is_consonant(self.chr(j)) {
                    spelling_vowel_ok = true;
                }

                // last consonant
                for row in END_CONSONANT_TABLE {
                    let mut is_wrong = false;
                    j = 0;
                    while (j as usize) < row.len() {
                        if end > k + j && (row[j as usize] & !quick_end_mask) != self.chr(k + j) {
                            is_wrong = true;
                            break;
                        }
                        j += 1;
                    }
                    if is_wrong {
                        continue;
                    }
                    if k + j >= end {
                        spelling_ok = true;
                        break;
                    }
                }

                // the end consonants "ch" and "t" only go with sắc, nặng or no mark
                if spelling_ok {
                    let allows_end_stop = |vowel: u32| vowel & (MARK1_MASK | MARK5_MASK) != 0 || vowel & MARK_MASK == 0;
                    if index >= 3
                        && self.chr(index - 1) == KEY_H
                        && self.chr(index - 2) == KEY_C
                        && !allows_end_stop(self.tw(index - 3))
                    {
                        spelling_ok = false;
                    } else if index >= 2 && self.chr(index - 1) == KEY_T && !allows_end_stop(self.tw(index - 2)) {
                        spelling_ok = false;
                    }
                }
            }
        } else {
            spelling_ok = true;
        }
        self.temp_disable_key = self.is_restored_by_esc || !(spelling_ok && spelling_vowel_ok);
    }

    /// Fixes the word after a key changed it: "ưo" before an end consonant becomes "ươ", and the
    /// mark moves to the vowel that carries it now.
    fn check_grammar(&mut self, delta_back_space: i32) {
        let index = self.len();
        if index <= 1 || index >= MAX_BUFF as i32 {
            return;
        }

        self.find_and_calculate_vowel(true);
        if self.vowel_count == 0 {
            return;
        }

        let mut is_checked_grammar = false;
        let start = self.vsi();

        // "thuơn", "ưoi", "ưom", "ưoc"
        if index >= 3 {
            let mut i = index - 1;
            while i >= 0 {
                if matches!(self.chr(i), KEY_N | KEY_C | KEY_I | KEY_M | KEY_P | KEY_T)
                    && i - 2 >= 0
                    && self.chr(i - 1) == KEY_O
                    && self.chr(i - 2) == KEY_U
                    && (self.tw(i - 1) & TONEW_MASK) ^ (self.tw(i - 2) & TONEW_MASK) != 0
                {
                    *self.tw_mut(i - 2) |= TONEW_MASK;
                    *self.tw_mut(i - 1) |= TONEW_MASK;
                    is_checked_grammar = true;
                    break;
                }
                i -= 1;
            }
        }

        // A vowel repeated to stretch the word ("đùuu", "màyy") leaves the mark where it is. When
        // the last vowel has the mark, Backspace took the vowel after it ("hưụi" to "hựu"), so
        // the mark moves back.
        if index >= 2
            && (self.chr(index - 1) != self.chr(index - 2)
                || is_consonant(self.chr(index - 1))
                || self.tw(index - 1) & MARK_MASK != 0)
        {
            let mut i = start;
            while i <= self.vei() {
                if self.tw(i) & MARK_MASK != 0 {
                    let mark = self.tw(i) & MARK_MASK;
                    *self.tw_mut(i) &= !MARK_MASK;
                    self.insert_mark(mark, false);
                    if i != self.vwsm() {
                        is_checked_grammar = true;
                    }
                    break;
                }
                i += 1;
            }
        }

        if is_checked_grammar {
            if self.hook.code == DO_NOTHING {
                self.hook.code = WILL_PROCESS;
            }
            self.send_word_from(start);
            self.hook.backspace_count = (self.hook.backspace_count as i32 + delta_back_space) as u8;
            self.hook.ext_code = EXT_NO_EMPTY_CHARACTER;
        }
    }

    fn insert_key(&mut self, key_code: u16, is_caps: bool, is_check_spelling: bool) {
        if self.index as usize >= MAX_BUFF {
            self.long_word_helper.push(self.typing_word[0]);
            self.typing_word.copy_within(1.., 0);
            self.set_key_data((self.len() - 1) as u8, key_code, is_caps);
        } else {
            let index = self.index;
            self.index += 1;
            self.set_key_data(index, key_code, is_caps);
        }

        if self.options.check_spelling != 0 && is_check_spelling {
            self.check_spelling(false);
        }

        // allow d after a consonant
        if key_code == KEY_D
            && !self.is_restored_by_esc
            && self.len() - 2 >= 0
            && is_consonant(self.chr(self.len() - 2))
        {
            self.temp_disable_key = false;
        }
    }

    fn clear_typed_keys(&mut self) {
        self.typed_keys.clear();
        self.has_all_typed_keys = true;
        self.is_restored_by_esc = false;
        self.is_kept_vietnamese = false;
    }

    fn has_mark(&self) -> bool {
        self.typing_word[..self.index as usize]
            .iter()
            .any(|data| data & MARK_MASK != 0)
    }

    /// Call after the engine handled the key. `previous_word` and `previous_index` are the word
    /// before it.
    fn save_typed_key(&mut self, key_code: u16, is_caps: bool, previous_word: &[u32; MAX_BUFF], previous_index: u8) {
        if !self.has_all_typed_keys {
            return;
        }
        if self.typed_keys.len() >= MAX_BUFF {
            self.typed_keys.clear();
            self.has_all_typed_keys = false;
            return;
        }

        let mut typed_key = TypedKey {
            key: key_code as u32 | caps_bit(is_caps),
            char_index: (self.len() - 1) as u8,
            role: TypedKeyRole::AddsChar,
        };
        if self.hook.code == RESTORE {
            typed_key.role = TypedKeyRole::CancelsModifier;
        } else if self.index == previous_index {
            typed_key.role = TypedKeyRole::ModifiesChar;
            typed_key.char_index = MARK_CHAR_INDEX;
            for i in 0..self.index as usize {
                let changed_tone = (self.typing_word[i] ^ previous_word[i]) & (TONE_MASK | TONEW_MASK);
                // a character that gains a tone comes first: the last "e" of "were" gives "ể"
                // its hat and takes the horn off the "ư" before it
                if self.typing_word[i] & changed_tone != 0 {
                    typed_key.char_index = i as u8;
                    break;
                }
                if changed_tone != 0 && typed_key.char_index == MARK_CHAR_INDEX {
                    typed_key.char_index = i as u8;
                }
            }
        }
        self.typed_keys.push(typed_key);
    }

    /// Call after the last character has left the word.
    fn remove_typed_keys_of_deleted_char(&mut self) {
        let mut is_mark_gone = !self.has_mark();
        let mut deleted_cancel_key = KEY_EMPTY as u32;
        let mut kept_cancel_key = KEY_EMPTY as u32;
        for i in (0..self.typed_keys.len()).rev() {
            let typed_key = self.typed_keys[i];
            let key = typed_key.key & CHAR_MASK;
            // a mark cancelled by a key that is still there belongs to the word: the first "s"
            // of "pass"
            if typed_key.char_index == MARK_CHAR_INDEX && key == kept_cancel_key {
                is_mark_gone = false;
            }

            if typed_key.char_index == self.index {
                if typed_key.role == TypedKeyRole::CancelsModifier {
                    deleted_cancel_key = key;
                }
                self.typed_keys.remove(i);
            } else if typed_key.role == TypedKeyRole::ModifiesChar && key == deleted_cancel_key {
                deleted_cancel_key = KEY_EMPTY as u32;
                self.typed_keys.remove(i);
            } else if is_mark_gone && typed_key.char_index == MARK_CHAR_INDEX {
                self.typed_keys.remove(i);
            } else if typed_key.role == TypedKeyRole::CancelsModifier {
                kept_cancel_key = key;
            }
        }
    }

    fn is_word_different_from_typed_keys(&self) -> bool {
        // keys typed while the engine is off are not recorded
        if !self.has_all_typed_keys || self.typed_keys.is_empty() || self.will_temp_off_engine {
            return false;
        }
        if self.typed_keys.len() != self.index as usize {
            return true;
        }
        (0..self.index as usize).any(|i| self.typing_word[i] & !STANDALONE_MASK != self.typed_keys[i].key)
    }

    /// Replaces the current word by its typed keys.
    fn restore_typed_keys(&mut self, handle_code: u8) {
        self.hook.code = handle_code;
        self.hook.backspace_count = self.index;
        self.hook.new_char_count = self.typed_keys.len() as u8;
        self.index = self.hook.new_char_count;
        for i in 0..self.index as usize {
            self.typing_word[i] = self.typed_keys[i].key;
            self.hook.char_data[self.index as usize - 1 - i] = self.typing_word[i];
            self.typed_keys[i].char_index = i as u8;
            self.typed_keys[i].role = TypedKeyRole::AddsChar;
        }
    }

    /// Adds the current word, or the macro text that replaced it, to the typing history.
    fn save_word(&mut self) {
        if self.hook.code != REPLACE_MACRO {
            if self.index > 0 {
                if !self.long_word_helper.is_empty() {
                    for chunk in self.long_word_helper.chunks(MAX_BUFF) {
                        self.typing_states.push(chunk);
                    }
                    self.long_word_helper.clear();
                }
                self.typing_states.push(&self.typing_word[..self.index as usize]);
            }
        } else {
            // the typed keys spell the shortcut, not the text that replaced it
            self.clear_typed_keys();
            if self.hook.macro_data.is_empty() {
                self.typing_states.push(&[]);
            }
            for chunk in self.hook.macro_data.chunks(MAX_BUFF) {
                self.typing_states.push(chunk);
            }
        }
    }

    fn save_special_char(&mut self) {
        self.typing_states.push(&self.special_char);
        self.special_char.clear();
    }

    /// Goes back into the last thing typed before the current word.
    fn restore_last_typing_state(&mut self) {
        let Some(state) = self.typing_states.last() else {
            return;
        };
        let mut is_punctuation = false;
        if state.is_empty() {
            // an empty macro text: nothing to go back into
        } else if state[0] == KEY_SPACE as u32 {
            self.space_count = state.len() as i32;
            self.index = 0;
        } else if is_char_key_code(state[0] as u16) {
            self.index = 0;
            self.special_char.clear();
            self.special_char.extend_from_slice(state);
            is_punctuation = true;
        } else {
            self.typing_word[..state.len()].copy_from_slice(state);
            self.index = state.len() as u8;
            if self.typed_keys.is_empty() {
                self.has_all_typed_keys = false;
            }
        }
        self.typing_states.pop();
        if is_punctuation {
            self.check_spelling(false);
        }
    }

    /// Starts a new word.
    pub fn start_new_session(&mut self) {
        self.index = 0;
        self.hook.backspace_count = 0;
        self.hook.new_char_count = 0;
        self.temp_disable_key = false;
        self.clear_typed_keys();
        self.has_handled_macro = false;
        self.has_handle_quick_consonant = false;
        self.long_word_helper.clear();
        self.restore_undo = match self.restore_undo {
            RestoreUndo::AwaitsNewSession => RestoreUndo::OnSecondBackspace,
            _ => RestoreUndo::Unavailable,
        };
    }

    /// Clears `is_correct` when the end of the word is not `pattern`.
    fn check_correct_vowel(&mut self, pattern: &[u16], mark_key: u16) {
        let index = self.len();
        // "qu" is a consonant
        if index >= 2 && self.chr(index - 1) == KEY_U && self.chr(index - 2) == KEY_Q {
            self.is_correct = false;
            return;
        }
        let quick_end_mask = if self.options.quick_end_consonant != 0 {
            END_CONSONANT_MASK
        } else {
            0
        };
        let mut k = index - 1;
        for &key in pattern.iter().rev() {
            if (key & !quick_end_mask) != self.chr(k) {
                self.is_correct = false;
                return;
            }
            k -= 1;
            if k < 0 {
                break;
            }
        }

        // the end consonants "c" and "t" do not take huyền, hỏi or ngã
        if self.is_correct
            && pattern.len() > 1
            && (self.is_key_f(mark_key) || self.is_key_x(mark_key) || self.is_key_r(mark_key))
            && (pattern[1] == KEY_C || pattern[1] == KEY_T || (pattern.len() > 2 && pattern[2] == KEY_T))
        {
            self.is_correct = false;
        }

        if self.is_correct && k >= 0 && self.chr(k) == self.chr(k + 1) {
            self.is_correct = false;
        }
    }

    /// Finds the vowels at the end of the word: `vowel_count` of them, from `vowel_start_index`
    /// to `vowel_end_index`.
    fn find_and_calculate_vowel(&mut self, for_grammar: bool) {
        self.vowel_count = 0;
        self.vowel_start_index = 0;
        self.vowel_end_index = 0;
        let mut i = self.len() - 1;
        while i >= 0 {
            if is_consonant(self.chr(i)) {
                if self.vowel_count > 0 {
                    break;
                }
            } else {
                if self.vowel_count == 0 {
                    self.vowel_end_index = i as u8;
                }
                if !for_grammar
                    && i > 0
                    && ((self.chr(i) == KEY_I && self.chr(i - 1) == KEY_G)
                        || (self.chr(i) == KEY_U && self.chr(i - 1) == KEY_Q))
                {
                    break;
                }
                self.vowel_start_index = i as u8;
                self.vowel_count += 1;
            }
            i -= 1;
        }
        // the "u" of "qu" is not a vowel
        if self.vsi() > 0 && self.chr(self.vsi()) == KEY_U && self.chr(self.vsi() - 1) == KEY_Q {
            self.vowel_start_index += 1;
            self.vowel_count = self.vowel_count.wrapping_sub(1);
        }
    }

    /// Answers with the characters from `from` to the end of the word.
    fn send_word_from(&mut self, from: i32) {
        let index = self.len();
        self.hook.backspace_count = 0;
        let mut i = index - 1;
        while i >= from {
            self.hook.backspace_count = self.hook.backspace_count.wrapping_add(1);
            self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
            i -= 1;
        }
        self.hook.new_char_count = self.hook.backspace_count;
    }

    fn remove_mark(&mut self) {
        self.find_and_calculate_vowel(true);
        self.is_changed = false;
        if self.index > 0 {
            for i in self.vsi()..=self.vei() {
                if self.tw(i) & MARK_MASK != 0 {
                    *self.tw_mut(i) &= !MARK_MASK;
                    self.is_changed = true;
                }
            }
        }
        if self.is_changed {
            self.hook.code = WILL_PROCESS;
            self.send_word_from(self.vsi());
        } else {
            self.hook.code = DO_NOTHING;
        }
    }

    /// True when the vowels of the word may be followed by an end consonant.
    fn can_have_end_consonant(&self) -> bool {
        for vowels in rows(VOWEL_COMBINE, self.chr(self.vsi())) {
            let mut at = self.vsi();
            let mut matched = 1;
            while matched < vowels.len() {
                if at > self.vei()
                    || (self.chr(at) as u32 | (self.tw(at) & (TONE_MASK | TONEW_MASK))) != vowels[matched]
                {
                    break;
                }
                at += 1;
                matched += 1;
            }
            if matched >= vowels.len() {
                return vowels[0] == 1;
            }
        }
        false
    }

    fn set_mark_position(&mut self, position: i32) {
        self.vowel_will_set_mark = position as u8;
        self.hook.backspace_count = (self.len() - self.vwsm()) as u8;
    }

    /// Picks the vowel that takes the mark, new style: "hoà", "thuý".
    fn handle_modern_mark(&mut self) {
        let index = self.len();
        let vsi = self.vsi();
        let vei = self.vei();

        self.vowel_will_set_mark = vei as u8;
        self.hook.backspace_count = (index - vei) as u8;

        if self.vowel_count == 3
            && ((self.chr(vsi) == KEY_O && self.chr(vsi + 1) == KEY_A && self.chr(vsi + 2) == KEY_I)
                || (self.chr(vsi) == KEY_U && self.chr(vsi + 1) == KEY_Y && self.chr(vsi + 2) == KEY_U)
                || (self.chr(vsi) == KEY_O && self.chr(vsi + 1) == KEY_E && self.chr(vsi + 2) == KEY_O)
                || (self.chr(vsi) == KEY_U && self.chr(vsi + 1) == KEY_Y && self.chr(vsi + 2) == KEY_A))
        {
            self.set_mark_position(vsi + 1);
        } else if (self.chr(vsi) == KEY_O && self.chr(vsi + 1) == KEY_I)
            || (self.chr(vsi) == KEY_A && self.chr(vsi + 1) == KEY_I)
            || (self.chr(vsi) == KEY_U && self.chr(vsi + 1) == KEY_I)
        {
            self.set_mark_position(vsi);
        } else if self.chr(vei - 1) == KEY_A && self.chr(vei) == KEY_Y {
            self.vowel_will_set_mark = (vei - 1) as u8;
            self.hook.backspace_count = (index - vei + 1) as u8;
        } else if self.chr(vsi) == KEY_U && self.chr(vsi + 1) == KEY_O {
            self.set_mark_position(vsi + 1);
        } else if self.chr(vsi + 1) == KEY_O || self.chr(vsi + 1) == KEY_U {
            self.vowel_will_set_mark = (vei - 1) as u8;
            self.hook.backspace_count = (index - vei + 1) as u8;
        } else if self.chr(vsi) == KEY_O || self.chr(vsi) == KEY_U {
            self.vowel_will_set_mark = vei as u8;
            self.hook.backspace_count = (index - vei) as u8;
        }

        // "iê", "yê", "uô" and "ươ" take the mark on the second vowel when a letter follows.
        // The first two tests look at single bits of the second vowel, so they also hold for
        // vowels that share a bit with "ê".
        if (self.chr(vsi) == KEY_I && self.tw(vsi + 1) & (KEY_E as u32 | TONE_MASK) != 0)
            || (self.chr(vsi) == KEY_Y && self.tw(vsi + 1) & (KEY_E as u32 | TONE_MASK) != 0)
            || (self.chr(vsi) == KEY_U && self.tw(vsi + 1) == (KEY_O as u32 | TONE_MASK))
            || (self.tw(vsi) == (KEY_U as u32 | TONEW_MASK) && self.tw(vsi + 1) == (KEY_O as u32 | TONEW_MASK))
        {
            if vsi + 2 < index
                && matches!(
                    self.chr(vsi + 2),
                    KEY_P | KEY_T | KEY_M | KEY_N | KEY_O | KEY_U | KEY_I | KEY_C
                )
            {
                self.set_mark_position(vsi + 1);
            } else {
                self.set_mark_position(vsi);
            }
        } else if self.chr(vsi) == KEY_U && self.tw(vsi + 1) == (KEY_U as u32 | TONEW_MASK) {
            self.set_mark_position(vsi);
        }

        if self.vowel_count == 2 {
            if self.chr(vsi) == KEY_I && matches!(self.chr(vsi + 1), KEY_A | KEY_U | KEY_O) {
                // "gia", "giu", "gio": the "i" belongs to the consonant
                if vsi == 0 || self.chr(vsi - 1) != KEY_G {
                    self.set_mark_position(vsi);
                } else {
                    self.set_mark_position(vsi + 1);
                }
            } else if self.chr(vsi) == KEY_U && self.chr(vsi + 1) == KEY_A {
                if vsi == 0 || self.chr(vsi - 1) != KEY_Q {
                    if vei + 1 >= index || !self.can_have_end_consonant() {
                        self.set_mark_position(vsi);
                    }
                } else {
                    self.set_mark_position(vsi + 1);
                }
            } else if self.chr(vsi) == KEY_O && self.chr(vsi + 1) == KEY_O {
                // "thoòng"
                self.set_mark_position(vei);
            }
        }
    }

    /// Picks the vowel that takes the mark, old style: "hòa", "thúy".
    fn handle_old_mark(&mut self) {
        let index = self.len();
        if self.vowel_count == 0 && self.chr(self.vei()) == KEY_I {
            self.set_mark_position(self.vei());
        } else {
            self.set_mark_position(self.vsi());
        }

        if self.vowel_count == 3
            || (self.vei() + 1 < index && is_consonant(self.chr(self.vei() + 1)) && self.can_have_end_consonant())
        {
            self.set_mark_position(self.vsi() + 1);
        }

        // "ê" and "ơ" always take the mark
        for i in self.vsi()..=self.vei() {
            if (self.chr(i) == KEY_E && self.tw(i) & TONE_MASK != 0)
                || (self.chr(i) == KEY_O && self.tw(i) & TONEW_MASK != 0)
            {
                self.set_mark_position(i);
                break;
            }
        }

        self.hook.new_char_count = self.hook.backspace_count;
    }

    /// Puts a mark on the word, or takes it off when the word already has that mark.
    fn insert_mark(&mut self, mark_mask: u32, can_modify_flag: bool) {
        let index = self.len();
        self.vowel_count = 0;

        if can_modify_flag {
            self.hook.code = WILL_PROCESS;
        }
        self.hook.backspace_count = 0;
        self.hook.new_char_count = 0;

        self.find_and_calculate_vowel(false);
        self.vowel_will_set_mark = 0;

        if self.vowel_count == 1 {
            self.vowel_will_set_mark = self.vowel_end_index;
            self.hook.backspace_count = (index - self.vei()) as u8;
        } else {
            if self.options.use_modern_orthography == 0 {
                self.handle_old_mark();
            } else {
                self.handle_modern_mark();
            }
            if self.tw(self.vei()) & (TONE_MASK | TONEW_MASK) != 0 {
                self.vowel_will_set_mark = self.vowel_end_index;
            }
        }
        // the "i" of "gi" and the "u" of "qu" are not counted as vowels, but without another one
        // they take the mark
        if is_consonant(self.chr(self.vwsm())) {
            self.vowel_will_set_mark = self.vowel_end_index;
        }

        let vwsm = self.vwsm();
        let mut out = index - 1 - self.vsi();
        if self.tw(vwsm) & mark_mask != 0 {
            // the same mark twice: take it off and type the key
            *self.tw_mut(vwsm) &= !MARK_MASK;
            if can_modify_flag {
                self.hook.code = RESTORE;
            }
            for i in self.vsi()..index {
                *self.tw_mut(i) &= !MARK_MASK;
                self.set_hook_char(out, self.get(self.tw(i)));
                out -= 1;
            }
            self.temp_disable_key = true;
        } else {
            *self.tw_mut(vwsm) &= !MARK_MASK;
            *self.tw_mut(vwsm) |= mark_mask;
            for i in self.vsi()..index {
                if i != vwsm {
                    *self.tw_mut(i) &= !MARK_MASK;
                }
                self.set_hook_char(out, self.get(self.tw(i)));
                out -= 1;
            }
            self.hook.backspace_count = (index - self.vsi()) as u8;
        }
        self.hook.new_char_count = self.hook.backspace_count;
    }

    fn insert_d(&mut self) {
        let index = self.len();
        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = 0;
        let mut i = index - 1;
        while i >= 0 {
            self.hook.backspace_count = self.hook.backspace_count.wrapping_add(1);
            if self.chr(i) == KEY_D {
                if self.tw(i) & TONE_MASK != 0 {
                    // "đ" then "d": back to "d" and type the key
                    self.hook.code = RESTORE;
                    *self.tw_mut(i) &= !TONE_MASK;
                    self.set_hook_char(index - 1 - i, self.tw(i));
                    self.temp_disable_key = true;
                } else {
                    *self.tw_mut(i) |= TONE_MASK;
                    self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                }
                break;
            }
            self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
            i -= 1;
        }
        self.hook.new_char_count = self.hook.backspace_count;
    }

    /// Gives the last `data` of the word its hat (â, ê, ô), or takes it off.
    fn insert_aoe(&mut self, data: u16) {
        let index = self.len();
        self.find_and_calculate_vowel(false);

        for i in self.vsi()..=self.vei() {
            *self.tw_mut(i) &= !TONEW_MASK;
        }

        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = 0;

        let mut i = index - 1;
        while i >= 0 {
            self.hook.backspace_count = self.hook.backspace_count.wrapping_add(1);
            if self.chr(i) == data {
                if self.tw(i) & TONE_MASK != 0 {
                    self.hook.code = RESTORE;
                    *self.tw_mut(i) &= !TONE_MASK;
                    self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                    // "thoòng" goes on as a Vietnamese word
                    if data != KEY_O {
                        self.temp_disable_key = true;
                    }
                } else {
                    *self.tw_mut(i) |= TONE_MASK;
                    if !self.is_key_d(data) {
                        *self.tw_mut(i) &= !TONEW_MASK;
                    }
                    self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                }
                break;
            }
            self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
            i -= 1;
        }
        self.hook.new_char_count = self.hook.backspace_count;
    }

    /// Gives the vowels their horn or breve (ư, ơ, ă), or takes it off.
    fn insert_w(&mut self) {
        let index = self.len();
        self.find_and_calculate_vowel(false);

        for i in self.vsi()..=self.vei() {
            *self.tw_mut(i) &= !TONE_MASK;
        }
        let vsi = self.vsi();

        if self.vowel_count > 1 {
            self.hook.backspace_count = (index - vsi) as u8;
            self.hook.new_char_count = self.hook.backspace_count;

            if self.tw(vsi) & TONEW_MASK != 0
                && (self.tw(vsi + 1) & TONEW_MASK != 0 || self.chr(vsi + 1) == KEY_I || self.chr(vsi + 1) == KEY_A)
            {
                self.hook.code = RESTORE;
                for i in vsi..index {
                    *self.tw_mut(i) &= !TONEW_MASK;
                    self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                }
                self.temp_disable_key = true;
            } else {
                self.hook.code = WILL_PROCESS;

                if self.chr(vsi) == KEY_U && self.chr(vsi + 1) == KEY_O {
                    // lower case "th" only: "thuơ", and "thương" with an "n" after it
                    if vsi - 2 >= 0 && self.tw(vsi - 2) == KEY_T as u32 && self.tw(vsi - 1) == KEY_H as u32 {
                        *self.tw_mut(vsi + 1) |= TONEW_MASK;
                        if vsi + 2 < index && self.chr(vsi + 2) == KEY_N {
                            *self.tw_mut(vsi) |= TONEW_MASK;
                        }
                    } else if vsi > 0 && self.tw(vsi - 1) == KEY_Q as u32 {
                        *self.tw_mut(vsi + 1) |= TONEW_MASK;
                    } else {
                        *self.tw_mut(vsi) |= TONEW_MASK;
                        *self.tw_mut(vsi + 1) |= TONEW_MASK;
                    }
                } else if (self.chr(vsi) == KEY_U && matches!(self.chr(vsi + 1), KEY_A | KEY_I | KEY_U))
                    || (self.chr(vsi) == KEY_O && self.chr(vsi + 1) == KEY_I)
                {
                    *self.tw_mut(vsi) |= TONEW_MASK;
                } else if (self.chr(vsi) == KEY_I && self.chr(vsi + 1) == KEY_O)
                    || (self.chr(vsi) == KEY_O && self.chr(vsi + 1) == KEY_A)
                {
                    *self.tw_mut(vsi + 1) |= TONEW_MASK;
                } else {
                    // no vowel here takes a horn: the key is a letter
                    self.temp_disable_key = true;
                    self.is_changed = false;
                    self.hook.code = DO_NOTHING;
                }

                for i in vsi..index {
                    self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                }
            }
            return;
        }

        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = 0;

        let mut i = index - 1;
        while i >= 0 && i >= vsi {
            self.hook.backspace_count = self.hook.backspace_count.wrapping_add(1);
            if matches!(self.chr(i), KEY_A | KEY_U | KEY_O) {
                if self.tw(i) & TONEW_MASK != 0 {
                    if self.tw(i) & STANDALONE_MASK != 0 {
                        // the character came from a single key: give that key back
                        self.hook.code = WILL_PROCESS;
                        if self.chr(i) == KEY_U {
                            *self.tw_mut(i) = KEY_W as u32 | (self.tw(i) & CAPS_MASK);
                        } else if self.chr(i) == KEY_O {
                            self.hook.code = RESTORE;
                            *self.tw_mut(i) = KEY_O as u32 | (self.tw(i) & CAPS_MASK);
                        }
                        self.set_hook_char(index - 1 - i, self.tw(i));
                    } else {
                        self.hook.code = RESTORE;
                        *self.tw_mut(i) &= !TONEW_MASK;
                        self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                    }
                    self.temp_disable_key = true;
                } else {
                    *self.tw_mut(i) |= TONEW_MASK;
                    *self.tw_mut(i) &= !TONE_MASK;
                    self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
                }
            } else {
                self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
            }
            i -= 1;
        }
        self.hook.new_char_count = self.hook.backspace_count;
    }

    /// Turns the last key into the character it types alone: ư for w and ], ơ for [.
    fn reverse_last_standalone_char(&mut self, key_code: u16, is_caps: bool) {
        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = 0;
        self.hook.new_char_count = 1;
        self.hook.ext_code = EXT_NO_EMPTY_CHARACTER;
        let last = self.len() - 1;
        *self.tw_mut(last) = key_code as u32 | TONEW_MASK | STANDALONE_MASK | caps_bit(is_caps);
        self.hook.char_data[0] = self.get(self.tw(last));
    }

    fn check_for_standalone_char(&mut self, data: u16, is_caps: bool, key_will_reverse: u16) {
        let index = self.len();
        // the same key again gives the key back
        if index > 0 && self.chr(index - 1) == key_will_reverse && self.tw(index - 1) & TONEW_MASK != 0 {
            self.hook.code = WILL_PROCESS;
            self.hook.backspace_count = 1;
            self.hook.new_char_count = 1;
            *self.tw_mut(index - 1) = data as u32 | caps_bit(is_caps);
            self.hook.char_data[0] = self.get(self.tw(index - 1));
            return;
        }

        if index > 0 && self.chr(index - 1) == KEY_U && key_will_reverse == KEY_O {
            self.insert_key(key_will_reverse, is_caps, true);
            self.reverse_last_standalone_char(key_will_reverse, is_caps);
            return;
        }

        let takes_standalone = match index {
            0 => true,
            1 => !STANDALONE_W_BAD.contains(&self.chr(0)),
            2 => DOUBLE_W_ALLOWED
                .iter()
                .any(|pair| self.chr(0) == pair[0] && self.chr(1) == pair[1]),
            _ => false,
        };
        if takes_standalone {
            self.insert_key(data, is_caps, false);
            self.reverse_last_standalone_char(key_will_reverse, is_caps);
        } else {
            self.insert_key(data, is_caps, true);
        }
    }

    fn upper_case_first_character(&mut self) {
        if self.typing_word[0] & CAPS_MASK == 0 {
            self.hook.code = WILL_PROCESS;
            self.hook.backspace_count = 0;
            self.hook.new_char_count = 1;
            self.typing_word[0] |= CAPS_MASK;
            self.hook.char_data[0] = self.get(self.typing_word[0]);
            if let Some(first) = self.typed_keys.first_mut() {
                first.key |= CAPS_MASK;
            }
            self.upper_case_status = 0;
            if self.options.use_macro != 0 {
                self.hook.macro_key[0] |= CAPS_MASK;
            }
        }
    }

    /// Handles a key that may change the word.
    fn handle_main_key(&mut self, data: u16, is_caps: bool) {
        if self.is_key_z(data) {
            self.remove_mark();
            if !self.is_changed {
                self.insert_key(data, is_caps, true);
            }
            return;
        }

        if data == KEY_LEFT_BRACKET {
            self.check_for_standalone_char(data, is_caps, KEY_O);
            return;
        }

        if data == KEY_RIGHT_BRACKET {
            self.check_for_standalone_char(data, is_caps, KEY_U);
            return;
        }

        if self.is_key_d(data) {
            self.is_correct = false;
            self.is_changed = false;
            for pattern in CONSONANT_D {
                if (self.index as usize) < pattern.len() {
                    continue;
                }
                self.is_correct = true;
                self.check_correct_vowel(pattern, data);

                // allow d after a consonant
                if !self.is_correct
                    && self.len() - 2 >= 0
                    && self.chr(self.len() - 1) == KEY_D
                    && is_consonant(self.chr(self.len() - 2))
                {
                    self.is_correct = true;
                }
                if self.is_correct {
                    self.is_changed = true;
                    self.insert_d();
                    break;
                }
            }

            if !self.is_changed {
                self.insert_key(data, is_caps, true);
            }
            return;
        }

        if self.is_mark_key(data) {
            'vowels: for (_, patterns) in VOWEL_FOR_MARK {
                self.is_correct = false;
                self.is_changed = false;
                for pattern in *patterns {
                    if (self.index as usize) < pattern.len() {
                        continue;
                    }
                    self.is_correct = true;
                    self.check_correct_vowel(pattern, data);

                    if self.is_correct {
                        self.is_changed = true;
                        if self.is_key_s(data) {
                            self.insert_mark(MARK1_MASK, true);
                        } else if self.is_key_f(data) {
                            self.insert_mark(MARK2_MASK, true);
                        } else if self.is_key_r(data) {
                            self.insert_mark(MARK3_MASK, true);
                        } else if self.is_key_x(data) {
                            self.insert_mark(MARK4_MASK, true);
                        } else if self.is_key_j(data) {
                            self.insert_mark(MARK5_MASK, true);
                        }
                        break 'vowels;
                    }
                }
            }

            if !self.is_changed {
                self.insert_key(data, is_caps, true);
            }
            return;
        }

        // a key that changes a vowel
        if self.is_vni() {
            let mut i = self.len() - 1;
            while i >= 0 {
                if matches!(self.chr(i), KEY_O | KEY_A | KEY_E) {
                    self.vowel_end_index = i as u8;
                    break;
                }
                i -= 1;
            }
        }

        let key_for_aeo: u16 = if !self.is_vni() {
            data
        } else if data == KEY_7 || data == KEY_8 {
            KEY_W
        } else if data == KEY_6 {
            self.tw(self.vei()) as u16
        } else {
            data
        };
        self.is_correct = false;
        self.is_changed = false;
        for pattern in rows(VOWEL, key_for_aeo) {
            if (self.index as usize) < pattern.len() {
                continue;
            }
            self.is_correct = true;
            self.check_correct_vowel(pattern, data);

            if self.is_correct {
                self.is_changed = true;
                if self.is_key_double(data) {
                    self.insert_aoe(key_for_aeo);
                } else if self.is_key_w(data) {
                    if self.is_vni() {
                        let mut j = self.len() - 1;
                        while j >= 0 {
                            if matches!(self.chr(j), KEY_O | KEY_U | KEY_A | KEY_E) {
                                self.vowel_end_index = j as u8;
                                break;
                            }
                            j -= 1;
                        }
                        let vei = self.vei();
                        if (data == KEY_7 && self.chr(vei) == KEY_A && (vei - 1 < 0 || self.chr(vei - 1) != KEY_U))
                            || (data == KEY_8 && (self.chr(vei) == KEY_O || self.chr(vei) == KEY_U))
                        {
                            // 7 is the horn and 8 the breve: on the other vowel the digit is typed
                            self.is_changed = false;
                            break;
                        }
                    }
                    self.insert_w();
                }
                break;
            }
        }

        if !self.is_changed {
            if data == KEY_W && self.options.input_type != INPUT_SIMPLE_TELEX_1 {
                self.check_for_standalone_char(data, is_caps, KEY_U);
            } else {
                self.insert_key(data, is_caps, true);
            }
        }
    }

    fn handle_quick_telex(&mut self, data: u16, is_caps: bool) {
        let pair = rows(QUICK_TELEX, data as u32);
        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = 1;
        self.hook.new_char_count = 2;
        self.hook.char_data[1] = pair[0] as u32 | caps_bit(is_caps);
        self.hook.char_data[0] = pair[1] as u32 | caps_bit(is_caps);
        self.insert_key(pair[1], is_caps, false);
    }

    fn check_restore_if_wrong_spelling(&mut self, handle_code: u8) -> bool {
        if !self.has_all_typed_keys {
            return false;
        }
        let has_changed_vowel = self.typing_word[..self.index as usize]
            .iter()
            .any(|&data| !is_consonant(data as u16) && data & (MARK_MASK | TONE_MASK | TONEW_MASK) != 0);
        if !has_changed_vowel {
            return false;
        }
        // a doubled key typed to cancel a tone or a mark is not part of the word
        self.typed_keys
            .retain(|typed_key| typed_key.role != TypedKeyRole::CancelsModifier);
        self.restore_typed_keys(handle_code);
        true
    }

    /// Restores when the typed keys spell an English word, and the word they turned into is
    /// neither a Vietnamese syllable ("thí" from "this") nor an English word the user got by
    /// doubling a key on purpose ("of" from "off"). An English word far more common than the
    /// syllable is restored too ("is", not "í"), and Backspace can undo that guess.
    fn check_restore_english_word(&mut self, handle_code: u8) -> bool {
        if self.is_kept_vietnamese || !self.is_word_different_from_typed_keys() {
            return false;
        }

        self.spell_typed_keys();
        if !self.words.is_english_word(&self.word_letters) {
            return false;
        }
        let wins_over_vietnamese = self.words.is_english_over_vietnamese(&self.word_letters);

        self.spell_current_word();
        if self.words.is_english_word(&self.word_letters) {
            return false;
        }
        if self.words.is_vietnamese_syllable(&self.word_letters) {
            if !wins_over_vietnamese {
                return false;
            }
            self.allow_restore_undo(handle_code);
        }

        self.restore_typed_keys(handle_code);
        true
    }

    /// Writes the letters of the typed keys to `word_letters`, as the English list has them.
    fn spell_typed_keys(&mut self) {
        write_letters(
            self.typed_keys.iter().map(|typed_key| typed_key.key),
            &mut self.word_letters,
        );
    }

    /// Writes the current word to `word_letters`, as the list of syllables has it.
    fn spell_current_word(&mut self) {
        self.word_letters.clear();
        write_spelling(&self.typing_word[..self.index as usize], &mut self.word_letters);
    }

    /// Call before the English word replaces the current one.
    fn allow_restore_undo(&mut self, handle_code: u8) {
        self.replaced_word.is_english = false;
        self.replaced_word.characters = self.typing_word;
        self.replaced_word.length = self.index;
        self.replaced_word.typed_keys.clone_from(&self.typed_keys);
        self.restore_undo = if handle_code == RESTORE_AND_START_NEW_SESSION {
            RestoreUndo::AwaitsNewSession
        } else {
            RestoreUndo::OnSecondBackspace
        };
    }

    /// Replaces the English word before the cursor by the Vietnamese word it came from.
    fn undo_restore(&mut self) {
        let english_length = self.index;
        self.clear_typed_keys();
        self.typing_word = self.replaced_word.characters;
        self.index = self.replaced_word.length;
        self.typed_keys.clone_from(&self.replaced_word.typed_keys);
        self.is_kept_vietnamese = true;
        // it was a valid syllable, so it takes marks again
        self.temp_disable_key = false;
        if self.options.use_macro != 0 {
            self.hook.macro_key.clear();
            self.hook
                .macro_key
                .extend_from_slice(&self.typing_word[..self.index as usize]);
        }

        self.send_word_from(0);
        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = english_length;
        self.hook.ext_code = EXT_NORMAL_KEY;
    }

    fn check_restore_on_esc(&mut self) -> bool {
        if self.space_count > 0 || !self.special_char.is_empty() || !self.is_word_different_from_typed_keys() {
            return false;
        }

        if self.options.use_macro != 0 {
            let kept = self.hook.macro_key.len().saturating_sub(self.index as usize);
            self.hook.macro_key.truncate(kept);
            self.hook
                .macro_key
                .extend(self.typed_keys.iter().map(|typed_key| typed_key.key));
        }
        self.restore_typed_keys(WILL_PROCESS);
        self.hook.ext_code = EXT_NORMAL_KEY;
        self.is_restored_by_esc = true;
        self.temp_disable_key = true;
        true
    }

    /// Turns spell checking off until the word ends, if the setting has it on.
    pub fn temp_off_spell_checking(&mut self) {
        if self.use_spell_checking_before {
            self.options.check_spelling = if self.options.check_spelling != 0 { 0 } else { 1 };
        }
    }

    /// Call after the spell checking setting changed.
    pub fn set_check_spelling(&mut self) {
        self.use_spell_checking_before = self.options.check_spelling != 0;
    }

    /// Lets the keys through unchanged until the word ends.
    pub fn temp_off_engine(&mut self, off: bool) {
        self.will_temp_off_engine = off;
        self.english_word_kept = if off {
            EnglishWordKept::Always
        } else {
            EnglishWordKept::No
        };
        self.restore_undo = RestoreUndo::Unavailable;
    }

    /// Expands a quick consonant at the start (f to ph) and at the end (g to ng) of the word.
    fn check_quick_consonant(&mut self) -> bool {
        if self.index <= 1 {
            return false;
        }
        let mut is_expanded = false;
        if self.options.quick_start_consonant != 0 && has_key(QUICK_START_CONSONANT, self.chr(0)) {
            self.hook.code = RESTORE;
            self.hook.backspace_count = self.index;
            self.hook.new_char_count = (self.len() + 1) as u8;
            if (self.index as usize) < MAX_BUFF - 1 {
                self.index += 1;
            }
            let mut i = self.len() - 1;
            while i >= 2 {
                *self.tw_mut(i) = self.tw(i - 1);
                i -= 1;
            }
            let pair = rows(QUICK_START_CONSONANT, self.chr(0));
            let first_caps = self.tw(0) & CAPS_MASK;
            self.typing_word[1] = pair[1] as u32
                | if first_caps != 0 && self.tw(2) & CAPS_MASK != 0 {
                    CAPS_MASK
                } else {
                    0
                };
            self.typing_word[0] = pair[0] as u32 | first_caps;
            is_expanded = true;
        }
        if self.options.quick_end_consonant != 0
            && self.len() - 2 >= 0
            && !is_consonant(self.chr(self.len() - 2))
            && has_key(QUICK_END_CONSONANT, self.chr(self.len() - 1))
        {
            self.hook.code = RESTORE;
            if is_expanded {
                self.hook.new_char_count = self.hook.new_char_count.wrapping_add(1);
            } else {
                self.hook.backspace_count = 1;
                self.hook.new_char_count = 2;
            }
            if (self.index as usize) < MAX_BUFF - 1 {
                self.index += 1;
            }
            let last = self.len() - 1;
            let pair = rows(QUICK_END_CONSONANT, self.chr(last - 1));
            let caps = self.tw(last - 1) & CAPS_MASK;
            *self.tw_mut(last) = pair[1] as u32 | caps;
            *self.tw_mut(last - 1) = pair[0] as u32 | caps;
            is_expanded = true;
        }
        if is_expanded {
            self.has_handle_quick_consonant = true;
            // the typed keys spell "fair", not the "phải" that replaced it
            self.clear_typed_keys();
            let index = self.len();
            for i in (0..index).rev() {
                self.set_hook_char(index - 1 - i, self.get(self.tw(i)));
            }
        }
        is_expanded
    }

    fn find_macro(&mut self) -> bool {
        self.macros
            .find(&mut self.hook.macro_key, &mut self.hook.macro_data, &self.options)
    }

    /// Answers that the app deletes the shortcut and types the macro text.
    fn replace_with_macro(&mut self) {
        self.hook.code = REPLACE_MACRO;
        self.hook.backspace_count = self.hook.macro_key.len() as u8;
    }

    /// Handles a key while the app types English: only the macros work.
    pub fn english_mode(&mut self, state: KeyEventState, data: u16, is_caps: bool, other_control_key: bool) {
        self.hook.code = DO_NOTHING;
        self.restore_undo = RestoreUndo::Unavailable;
        if state == KeyEventState::MouseDown || (other_control_key && !is_caps) {
            self.hook.macro_key.clear();
            self.will_temp_off_engine = false;
        } else if data == KEY_SPACE {
            if !self.has_handled_macro && self.find_macro() {
                self.replace_with_macro();
                self.english_line.clear();
            }
            self.hook.macro_key.clear();
            self.will_temp_off_engine = false;
        } else if data == KEY_DELETE {
            if self.hook.macro_key.pop().is_none() {
                self.will_temp_off_engine = false;
            }
        } else if is_break_key(data) && !is_char_key_code(data) {
            self.hook.macro_key.clear();
            self.will_temp_off_engine = false;
        } else if !self.will_temp_off_engine {
            self.hook.macro_key.push(data as u32 | caps_bit(is_caps));
        }
    }

    fn can_switch_language(&self) -> bool {
        self.options.auto_switch_language != 0
            && self.options.restore_english_word != 0
            && self.options.input_type != INPUT_VNI
    }

    /// Call after the user changed the language: the next English word stays as it is typed, unless
    /// a Vietnamese one follows.
    pub fn language_chosen_by_user(&mut self) {
        self.english_line.clear();
        self.english_word_kept = EnglishWordKept::UntilVietnameseWord;
        self.english_word_run = 0;
    }

    /// Handles a key while the app types English, after [`Engine::english_mode`]. A Vietnamese
    /// word that ends with this key is written in Vietnamese and switches the language.
    pub fn handle_english_key(&mut self, data: u16, caps_status: u8, other_control_key: bool) {
        self.hook.code = DO_NOTHING;
        self.hook.language_switch = KEEP_LANGUAGE;
        if !self.can_switch_language() {
            self.english_line.clear();
            return;
        }
        self.forget_vietnamese_text();

        if data == KEY_DELETE && !other_control_key {
            self.english_line.pop();
            return;
        }
        let key = data as u32;
        if is_letter(key) && !other_control_key {
            self.english_line.push(key | caps_bit(caps_status != 0));
            return;
        }

        let key = separator_key(data, caps_status);
        let character = key_code_to_character(key);
        let is_character = character != 0 && !other_control_key;
        // Not at ".", "-", "_" or "/", which join the parts of a name or a path. Nor at Return,
        // which may run a command or send a message before the user sees the new word.
        let can_end_vietnamese_word = is_character
            && matches!(
                char::from_u32(character as u32),
                Some(' ' | ',' | ';' | ':' | '?' | '!' | '"' | ')')
            );
        let mut word_kept = EnglishWordKept::No;
        if self.english_line.ends_with_letter() {
            word_kept = std::mem::replace(&mut self.english_word_kept, EnglishWordKept::No);
        }
        if can_end_vietnamese_word && word_kept == EnglishWordKept::No {
            let line = std::mem::take(&mut self.english_line);
            if self.switch_to_vietnamese(&line, data, caps_status) {
                return;
            }
            self.english_line = line;
        }
        if !is_character {
            self.english_line.clear();
        } else if word_kept == EnglishWordKept::Always {
            self.english_line.start_after_older_text(key);
        } else {
            self.english_line.push(key);
        }
    }

    /// The text before the cursor is no longer what the Vietnamese mode left there.
    fn forget_vietnamese_text(&mut self) {
        self.start_new_session();
        self.typing_states.clear();
        self.special_char.clear();
        self.space_count = 0;
        self.upper_case_status = 0;
        self.english_word_run = 0;
    }

    /// Types the last English word again in Vietnamese. When the result is a Vietnamese syllable and
    /// the keys are no English word, replaces it and the Vietnamese words right before it.
    fn switch_to_vietnamese(&mut self, line: &EnglishLine, end_key: u16, caps_status: u8) -> bool {
        let Some(last_word) = line.word_before(line.keys().len()) else {
            return false;
        };
        if last_word.len() < MIN_KEYS_TO_SWITCH {
            return false;
        }
        write_letters(last_word.iter().copied(), &mut self.word_letters);
        if self.words.is_english_word(&self.word_letters) {
            return false;
        }

        // the user typed these keys already: no macro, nothing to restore
        let options = self.options;
        let macro_key = std::mem::take(&mut self.hook.macro_key);
        self.options.use_macro = 0;
        self.options.quick_start_consonant = 0;
        self.options.quick_end_consonant = 0;
        self.options.restore_english_word = 0;
        self.options.restore_if_wrong_spelling = 0;
        self.will_temp_off_engine = false;
        if !self.gives_vietnamese_syllable(last_word) {
            self.options = options;
            self.hook.macro_key = macro_key;
            self.hook.code = DO_NOTHING;
            return false;
        }
        let typed_keys = self.vietnamese_words_at_end(line, last_word.len());

        // the separators put the words in the typing history, so Backspace can go back into them
        self.forget_vietnamese_text();
        let mut vietnamese_text = [0; MAX_BUFF];
        let mut vietnamese_length = 0;
        for &key in typed_keys {
            if is_letter(key) {
                self.retype_letter(key);
                continue;
            }
            // the word stays the current one until the next letter
            if self.space_count == 0 {
                vietnamese_length += self.copy_current_word(&mut vietnamese_text[vietnamese_length..]);
            }
            vietnamese_text[vietnamese_length] = key;
            vietnamese_length += 1;
            self.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, key as u16, 0, false);
        }
        vietnamese_length += self.copy_current_word(&mut vietnamese_text[vietnamese_length..]);
        self.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, end_key, caps_status, false);
        self.options = options;
        // "spell checking off for this word" ends with the word
        self.options.check_spelling = self.use_spell_checking_before as i32;

        for (i, &data) in vietnamese_text[..vietnamese_length].iter().rev().enumerate() {
            self.set_hook_char(i as i32, data);
        }
        self.hook.code = RESTORE;
        self.hook.backspace_count = typed_keys.len() as u8;
        self.hook.new_char_count = vietnamese_length as u8;
        self.hook.ext_code = EXT_NORMAL_KEY;
        self.hook.language_switch = SWITCH_TO_VIETNAMESE;
        self.replaced_word.is_english = true;
        self.replaced_word.vietnamese_length = vietnamese_length as u8;
        self.replaced_word.characters[..typed_keys.len()].copy_from_slice(typed_keys);
        self.replaced_word.length = typed_keys.len() as u8;
        self.restore_undo = RestoreUndo::OnSecondBackspace;
        true
    }

    /// The end of the line, from the first of the Vietnamese words that end with the last one. They
    /// come out as in Vietnamese mode: "car nhaf" gives "cả nhà", though "car" is English too. Words
    /// without marks ("hoom nay ddi") read the same in both languages, so the search goes on past
    /// them. It stops at an English word and at anything but spaces between two words.
    ///
    /// Types words again, so call it with macros and the restoring of words off.
    fn vietnamese_words_at_end<'a>(&mut self, line: &'a EnglishLine, last_word_length: usize) -> &'a [u32] {
        let keys = line.keys();
        let mut start = keys.len() - last_word_length;
        let mut searched = start;
        while let Some((word_start, word)) = line.word_before_spaces(searched) {
            if keys.len() - word_start > MAX_REPLACED_KEYS {
                break;
            }
            searched = word_start;
            write_letters(word.iter().copied(), &mut self.word_letters);
            let is_english = self.words.is_english_over_vietnamese(&self.word_letters);
            let reads_the_same = self.words.is_syllable_without_mark(&mut self.word_letters);
            if !is_english && self.gives_vietnamese_syllable(word) {
                start = word_start;
            } else if !reads_the_same {
                break;
            }
        }
        &keys[start..]
    }

    /// Types the word again in a new session. Whether that gives a Vietnamese syllable with marks.
    fn gives_vietnamese_syllable(&mut self, word: &[u32]) -> bool {
        // a capital inside the word makes it an acronym or a name: NAS, macOS
        let has_inner_capital = word.iter().skip(1).any(|key| key & CAPS_MASK != 0);
        if word.len() > MAX_REPLACED_KEYS || has_inner_capital {
            return false;
        }
        self.start_new_session();
        for &key in word {
            self.retype_letter(key);
        }
        self.spell_current_word();
        self.words.is_vietnamese_syllable(&self.word_letters)
    }

    fn retype_letter(&mut self, key: u32) {
        self.is_caps = key & CAPS_MASK != 0;
        self.handle_letter(key as u16);
    }

    /// Copies the characters the current word has on the screen, and returns their number.
    fn copy_current_word(&self, text: &mut [u32]) -> usize {
        let length = self.len() as usize;
        for (i, data) in text[..length].iter_mut().enumerate() {
            *data = self.get(self.typing_word[i]);
        }
        length
    }

    /// Replaces the Vietnamese words before the cursor by the keys typed in English mode.
    fn undo_switch_to_vietnamese(&mut self) {
        let typed_length = self.replaced_word.length as usize;
        self.hook.code = WILL_PROCESS;
        self.hook.backspace_count = self.replaced_word.vietnamese_length;
        self.hook.new_char_count = typed_length as u8;
        self.hook.ext_code = EXT_NORMAL_KEY;
        self.hook.language_switch = SWITCH_TO_ENGLISH;
        self.hook.macro_key.clear();
        for i in 0..typed_length {
            let key = self.replaced_word.characters[i];
            self.hook.char_data[typed_length - 1 - i] = key;
            self.english_line.push(key);
            if is_letter(key) {
                self.hook.macro_key.push(key);
            } else {
                self.hook.macro_key.clear();
            }
        }
        self.english_word_kept = EnglishWordKept::Always;
    }

    /// Whether the current word can only be English: its keys spell an English word, and no
    /// Vietnamese one, with or without marks.
    fn is_clearly_english_word(&mut self) -> bool {
        if !self.has_all_typed_keys || self.is_kept_vietnamese || self.will_temp_off_engine {
            return false;
        }
        self.spell_current_word();
        if self.words.is_vietnamese_syllable(&self.word_letters) {
            return false;
        }
        self.spell_typed_keys();
        self.words.is_english_word(&self.word_letters) && !self.words.is_syllable_without_mark(&mut self.word_letters)
    }

    /// Call after a key that is not part of a word. `is_after_word` and `types_separator` say
    /// whether the key came right after a word, and whether it typed a space or punctuation.
    fn count_english_words(&mut self, ends_english_word: bool, is_after_word: bool, types_separator: bool) {
        if ends_english_word && self.hook.code != REPLACE_MACRO {
            self.english_word_run += 1;
        } else if is_after_word || !types_separator {
            self.english_word_run = 0;
        }
    }

    /// `separator` is the key that ended the last word.
    fn switch_to_english(&mut self, separator: u32) {
        self.english_word_run = 0;
        self.hook.language_switch = SWITCH_TO_ENGLISH;
        self.english_line.start_after_older_text(separator);
    }

    /// Handles one key or mouse click. `caps_status` is 1 with Shift and 2 with Caps Lock.
    pub fn handle_event(
        &mut self,
        event: KeyEvent,
        state: KeyEventState,
        data: u16,
        caps_status: u8,
        other_control_key: bool,
    ) {
        self.is_caps = caps_status == 1 || caps_status == 2;
        self.hook.language_switch = KEEP_LANGUAGE;
        self.english_line.clear();
        // typing in Vietnamese ends the choice; a click in English mode comes here too, and does not
        if event == KeyEvent::Keyboard {
            self.english_word_kept = EnglishWordKept::No;
        }

        let is_backspace = event == KeyEvent::Keyboard && data == KEY_DELETE && !other_control_key;
        let restore_undo = std::mem::replace(&mut self.restore_undo, RestoreUndo::Unavailable);
        if is_backspace && restore_undo == RestoreUndo::OnNextBackspace {
            if self.replaced_word.is_english {
                self.undo_switch_to_vietnamese();
            } else {
                self.undo_restore();
            }
            return;
        }

        // this Esc only undoes the word, the app never sees it
        if self.options.restore_on_esc != 0
            && event == KeyEvent::Keyboard
            && data == KEY_ESC
            && !other_control_key
            && self.check_restore_on_esc()
        {
            return;
        }

        let is_break = (is_number_key(data) && caps_status == 1)
            || other_control_key
            || is_word_break(event, data)
            || (self.index == 0 && is_number_key(data));
        let types_separator = if is_break {
            event == KeyEvent::Keyboard && is_char_key_code(data) && !other_control_key
        } else {
            data == KEY_SPACE
        };
        let is_after_word = self.index > 0 && self.space_count == 0 && self.special_char.is_empty();
        let ends_english_word =
            self.can_switch_language() && types_separator && is_after_word && self.is_clearly_english_word();

        if is_break {
            self.handle_word_break(event, state, data, other_control_key);
        } else if data == KEY_SPACE {
            self.handle_space();
        } else if data == KEY_DELETE {
            self.handle_delete();
            if restore_undo == RestoreUndo::OnSecondBackspace {
                self.restore_undo = RestoreUndo::OnNextBackspace;
            }
            // back into a word that was counted already; it counts again when it ends
            if !is_after_word {
                self.english_word_run = 0;
            }
        } else {
            self.handle_letter(data);
        }

        if is_break || data == KEY_SPACE {
            self.count_english_words(ends_english_word, is_after_word, types_separator);
            if self.english_word_run == ENGLISH_WORDS_BEFORE_SWITCH {
                self.switch_to_english(separator_key(data, caps_status));
            }
        }
    }

    fn handle_word_break(&mut self, event: KeyEvent, state: KeyEventState, data: u16, other_control_key: bool) {
        self.hook.code = DO_NOTHING;
        self.hook.backspace_count = 0;
        self.hook.new_char_count = 0;
        self.hook.ext_code = EXT_WORD_BREAK;

        // "!" or ")" ends a word like a comma does, but Command + 1 is a shortcut
        let is_number_row_symbol = is_number_key(data) && self.is_caps && !other_control_key;
        let is_keyboard_break = event == KeyEvent::Keyboard && (is_break_key(data) || is_number_row_symbol);
        if self.options.use_macro != 0 && is_macro_break_code(data) && !self.has_handled_macro && self.find_macro() {
            self.replace_with_macro();
            self.has_handled_macro = true;
        } else if (self.options.quick_start_consonant != 0 || self.options.quick_end_consonant != 0)
            && !self.temp_disable_key
            && is_macro_break_code(data)
        {
            self.check_quick_consonant();
        } else if is_keyboard_break
            && self.options.restore_english_word != 0
            && !other_control_key
            && self.check_restore_english_word(RESTORE_AND_START_NEW_SESSION)
        {
            // Not for a mouse click: the cursor has already left the word. Nor for a shortcut
            // such as Command + Tab, which may move the focus away before the word is corrected.
        } else if is_keyboard_break && self.options.restore_if_wrong_spelling != 0 {
            if !self.temp_disable_key && self.options.check_spelling != 0 {
                self.check_spelling(true);
            }
            if self.temp_disable_key && !self.check_restore_if_wrong_spelling(RESTORE_AND_START_NEW_SESSION) {
                self.hook.code = DO_NOTHING;
            }
        }

        let is_char_key = state == KeyEventState::KeyDown && is_char_key_code(data);
        if !is_char_key {
            // the cursor may be anywhere now: forget the line
            self.special_char.clear();
            self.typing_states.clear();
            self.restore_undo = RestoreUndo::Unavailable;
        } else {
            if self.space_count > 0 {
                self.typing_states
                    .push_repeated(KEY_SPACE as u32, self.space_count as usize);
                self.space_count = 0;
            } else {
                self.save_word();
            }
            self.special_char.push(data as u32 | caps_bit(self.is_caps));
            self.hook.ext_code = EXT_NORMAL_KEY;
        }

        if self.hook.code == DO_NOTHING {
            self.start_new_session();
            self.options.check_spelling = self.use_spell_checking_before as i32;
            self.will_temp_off_engine = false;
        } else if self.hook.code == REPLACE_MACRO || self.has_handle_quick_consonant {
            self.index = 0;
            self.clear_typed_keys();
        }

        if self.options.use_macro != 0 {
            if is_char_key {
                self.hook.macro_key.push(data as u32 | caps_bit(self.is_caps));
            } else {
                self.hook.macro_key.clear();
            }
        }

        if self.options.upper_case_first_char != 0 {
            self.upper_case_status = match data {
                KEY_DOT => 1,
                KEY_ENTER | KEY_RETURN => 2,
                _ => 0,
            };
        }
    }

    fn handle_space(&mut self) {
        if !self.temp_disable_key && self.options.check_spelling != 0 {
            self.check_spelling(true);
        }
        if self.options.use_macro != 0 && !self.has_handled_macro && self.find_macro() {
            self.replace_with_macro();
            self.space_count += 1;
            self.has_handled_macro = true;
        } else if (self.options.quick_start_consonant != 0 || self.options.quick_end_consonant != 0)
            && !self.temp_disable_key
            && self.check_quick_consonant()
        {
            self.space_count += 1;
        } else if self.options.restore_english_word != 0
            && self.space_count == 0
            && !self.has_handled_macro
            && self.check_restore_english_word(RESTORE)
        {
            self.space_count += 1;
        } else if self.options.restore_if_wrong_spelling != 0 && self.temp_disable_key && !self.has_handled_macro {
            if !self.check_restore_if_wrong_spelling(RESTORE) {
                self.hook.code = DO_NOTHING;
            }
            self.space_count += 1;
        } else {
            self.hook.code = DO_NOTHING;
            self.space_count += 1;
        }
        if self.options.use_macro != 0 {
            self.hook.macro_key.clear();
        }
        if self.options.upper_case_first_char != 0 && self.upper_case_status == 1 {
            self.upper_case_status = 2;
        }
        if self.space_count == 1 {
            if !self.special_char.is_empty() {
                self.save_special_char();
            } else {
                self.save_word();
            }
        }
        self.options.check_spelling = self.use_spell_checking_before as i32;
        self.will_temp_off_engine = false;
    }

    fn handle_delete(&mut self) {
        self.hook.code = DO_NOTHING;
        self.hook.ext_code = EXT_DELETE;
        if !self.special_char.is_empty() {
            self.special_char.pop();
            if self.special_char.is_empty() {
                self.restore_last_typing_state();
            }
        } else if self.space_count > 0 {
            self.space_count -= 1;
            if self.space_count == 0 {
                self.restore_last_typing_state();
            }
        } else {
            if self.index > 0 {
                self.index -= 1;
                if let Some(first) = self.long_word_helper.pop() {
                    self.typing_word.copy_within(..MAX_BUFF - 1, 1);
                    self.typing_word[0] = first;
                    self.index += 1;
                }
                self.remove_typed_keys_of_deleted_char();
                if self.options.check_spelling != 0 {
                    self.check_spelling(false);
                }
            }
            if self.options.use_macro != 0 {
                self.hook.macro_key.pop();
            }

            self.hook.backspace_count = 0;
            self.hook.new_char_count = 0;
            self.hook.ext_code = EXT_DELETE;
            if self.index == 0 {
                self.start_new_session();
                self.special_char.clear();
                self.restore_last_typing_state();
            } else {
                self.check_grammar(1);
            }
        }
    }

    fn handle_letter(&mut self, data: u16) {
        if self.will_temp_off_engine {
            self.hook.code = DO_NOTHING;
            self.hook.ext_code = EXT_NORMAL_KEY;
            return;
        }
        if self.space_count > 0 {
            self.hook.backspace_count = 0;
            self.hook.new_char_count = 0;
            self.hook.ext_code = 0;
            self.start_new_session();
            self.typing_states
                .push_repeated(KEY_SPACE as u32, self.space_count as usize);
            self.space_count = 0;
        } else if !self.special_char.is_empty() {
            self.save_special_char();
        }

        let previous_word = self.typing_word;
        let previous_index = self.index;
        let is_caps = self.is_caps;

        if !self.is_special_key(data) || self.temp_disable_key {
            if self.options.quick_telex != 0 && !self.is_restored_by_esc && self.is_quick_telex_key(data) {
                self.handle_quick_telex(data, is_caps);
                self.save_typed_key(data, is_caps, &previous_word, previous_index);
                return;
            }
            self.hook.code = DO_NOTHING;
            self.hook.backspace_count = 0;
            self.hook.new_char_count = 0;
            self.hook.ext_code = EXT_NORMAL_KEY;
            self.insert_key(data, is_caps, true);
        } else {
            self.hook.code = DO_NOTHING;
            self.hook.ext_code = EXT_NORMAL_KEY;
            self.handle_main_key(data, is_caps);
        }

        if self.options.free_mark == 0 && !self.is_key_d(data) {
            // a character this key added is not on the screen yet: deleting it too would take the
            // character before the word
            if self.hook.code == DO_NOTHING || self.index > previous_index {
                self.check_grammar(-1);
            } else {
                self.check_grammar(0);
            }
        }

        if self.hook.code == RESTORE {
            self.insert_key(data, is_caps, true);
        }
        self.save_typed_key(data, is_caps, &previous_word, previous_index);

        // keep the macro shortcut in step with the word
        if self.options.use_macro != 0 {
            if self.hook.code == DO_NOTHING {
                self.hook.macro_key.push(data as u32 | caps_bit(is_caps));
            } else if self.hook.code == WILL_PROCESS || self.hook.code == RESTORE {
                let backspace_count = self.hook.backspace_count as i32;
                for _ in 0..backspace_count {
                    self.hook.macro_key.pop();
                }
                let from = self.len() - backspace_count;
                for i in from..from + self.hook.new_char_count as i32 {
                    self.hook.macro_key.push(self.tw(i));
                }
            }
        }

        if self.options.upper_case_first_char != 0 {
            if self.index == 1 && self.upper_case_status == 2 {
                self.upper_case_first_character();
            }
            self.upper_case_status = 0;
        }

        // a bracket typed as itself ends the word
        if is_bracket_key(data)
            && (is_bracket_key(self.hook.char_data[0] as u16)
                || self.options.input_type == INPUT_SIMPLE_TELEX_1
                || self.options.input_type == INPUT_SIMPLE_TELEX_2)
        {
            let sent_back = if self.hook.code == WILL_PROCESS {
                self.hook.backspace_count as i32
            } else {
                0
            };
            if self.len() - sent_back > 0 {
                self.index -= 1;
                self.save_word();
            }
            self.index = 0;
            self.temp_disable_key = false;
            self.clear_typed_keys();
            self.hook.ext_code = EXT_NORMAL_KEY;
            self.special_char.push(data as u32 | caps_bit(is_caps));
        }
    }
}
