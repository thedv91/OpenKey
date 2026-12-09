//! Replays a stream of commands on the engine and hashes everything the app could observe after
//! each one. Two runs of the same stream that end with the same hash behaved the same at every
//! step.
//!
//! A stream is text, one command per line. Bytes are written in hex, "-" for none.
//!
//!   L                      forget the word and the history
//!   K key caps other       key down
//!   M                      mouse down
//!   E state key caps other key in English mode
//!   Q key caps other       key in English mode, for the automatic language switch
//!   J                      the user switched the language
//!   N                      start a new word
//!   S | T | F flag         spell checking setting changed | off for this word | engine off for this word
//!   O option value         change a setting, by its position in `set_option`
//!   C                      the code table changed
//!   A text content         add a macro
//!   D text | H text        delete a macro | ask whether it exists
//!   G | I data             read all macros and their saved data | load saved data
//!   P | R append file      export the macros | import a file
//!   Y flag                 fill in {date} and {clipboard} in macro content
//!   V from to caps noncaps first each removemark   settings of the convert tool
//!   X text                 convert text
//!   WI data | WG app current | WS app language | WD   per-app language: load, get, set, saved data
//!   B change               the app edits the answer: 0 no Backspace, 1 one more, 2 one fewer
//!   U                      the app drops the last character of the macro text
//!   Z                      forget everything typed, as after a fault

use openkey_engine::convert_tool::ConvertOptions;
use openkey_engine::engine::{Engine, KEEP_LANGUAGE, KeyEvent, KeyEventState, RESTORE_AND_START_NEW_SESSION};
use openkey_engine::smart_switch::SmartSwitch;
use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};

pub const CHECKPOINT_INTERVAL: usize = 1024;
const FAULT_MARKER: u32 = 0xFA17;
const HASH_START: u64 = 0xcbf29ce484222325;
const HASH_PRIME: u64 = 0x100000001b3;

pub struct Outcome {
    /// The hash after every `CHECKPOINT_INTERVAL` commands, and after the last one.
    pub checkpoints: Vec<u64>,
    /// The final hash of what the app can read through the C boundary: everything but the keys
    /// the engine compares with the macro shortcuts.
    pub app_view_hash: u64,
    /// The commands that made the engine fail.
    pub faults: Vec<usize>,
    /// One line per command of the range asked for.
    pub details: String,
}

impl Outcome {
    pub fn final_hash(&self) -> u64 {
        self.checkpoints.last().copied().unwrap_or(0)
    }
}

struct Replayer {
    engine: Engine,
    smart_switch: SmartSwitch,
    convert_options: ConvertOptions,
    hash: u64,
    app_view_hash: u64,
}

fn unhex(text: &str) -> Vec<u8> {
    if text == "-" {
        return Vec::new();
    }
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).unwrap())
        .collect()
}

pub fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The content of a macro as the test app fills it in.
pub fn expand_test_content(content: &[u8]) -> Vec<u8> {
    const CLIPBOARD: &[u8] = b"{clipboard}";
    if content == b"{date}" {
        return b"07/12".to_vec();
    }
    if let Some(start) = content.strip_suffix(CLIPBOARD) {
        // U+F8FE, the app's stand-in for the clipboard
        return [start, &[0xEF, 0xA3, 0xBE]].concat();
    }
    content.to_vec()
}

impl Replayer {
    fn mix(&mut self, value: u32) {
        self.mix_hidden_from_the_app(value);
        for byte in value.to_le_bytes() {
            self.app_view_hash = (self.app_view_hash ^ byte as u64).wrapping_mul(HASH_PRIME);
        }
    }

    fn mix_hidden_from_the_app(&mut self, value: u32) {
        for byte in value.to_le_bytes() {
            self.hash = (self.hash ^ byte as u64).wrapping_mul(HASH_PRIME);
        }
    }

    fn mix_bytes(&mut self, bytes: &[u8]) {
        self.mix(bytes.len() as u32);
        for &byte in bytes {
            self.mix(byte as u32);
        }
    }

    fn mix_state(&mut self) {
        let hook = self.engine.hook.clone();
        self.mix(hook.code as u32);
        self.mix(hook.backspace_count as u32);
        self.mix(hook.new_char_count as u32);
        self.mix(hook.ext_code as u32);
        for data in hook.char_data {
            self.mix(data);
        }
        self.mix_hidden_from_the_app(hook.macro_key.len() as u32);
        for data in hook.macro_key {
            self.mix_hidden_from_the_app(data);
        }
        self.mix(hook.macro_data.len() as u32);
        for data in hook.macro_data {
            self.mix(data);
        }
        self.mix(self.engine.options.check_spelling as u32);
        if hook.language_switch != KEEP_LANGUAGE {
            self.mix(hook.language_switch as u32);
        }
    }

    fn set_option(&mut self, option: usize, value: i32) {
        let options = &mut self.engine.options;
        let slot = match option {
            0 => &mut options.input_type,
            1 => &mut options.free_mark,
            2 => &mut options.code_table,
            3 => &mut options.check_spelling,
            4 => &mut options.use_modern_orthography,
            5 => &mut options.quick_telex,
            6 => &mut options.restore_if_wrong_spelling,
            7 => &mut options.use_macro,
            8 => &mut options.auto_caps_macro,
            9 => &mut options.upper_case_first_char,
            10 => &mut options.allow_consonant_zfwj,
            11 => &mut options.quick_start_consonant,
            12 => &mut options.quick_end_consonant,
            13 => &mut options.restore_on_esc,
            14 => &mut options.restore_english_word,
            15 => &mut options.auto_switch_language,
            _ => panic!("unknown option {option}"),
        };
        *slot = value;
    }

    fn execute(&mut self, tokens: &[&str]) {
        let number = |position: usize| tokens[position].parse::<i32>().unwrap();
        let flag = |position: usize| tokens[position] != "0";
        let bytes = |position: usize| unhex(tokens[position]);
        let code_table = self.engine.options.code_table;
        match tokens[0] {
            "L" => self.engine.init(),
            "K" => {
                self.engine.handle_event(
                    KeyEvent::Keyboard,
                    KeyEventState::KeyDown,
                    number(1) as u16,
                    number(2) as u8,
                    flag(3),
                );
                self.mix_state();
                // as the app does once it has typed the restored keys
                if self.engine.hook.code == RESTORE_AND_START_NEW_SESSION {
                    self.engine.start_new_session();
                }
            }
            "M" => self
                .engine
                .handle_event(KeyEvent::Mouse, KeyEventState::MouseDown, 0, 0, false),
            "E" => {
                let state = if number(1) == 0 {
                    KeyEventState::KeyDown
                } else {
                    KeyEventState::MouseDown
                };
                self.engine.english_mode(state, number(2) as u16, flag(3), flag(4));
            }
            "Q" => self
                .engine
                .handle_english_key(number(1) as u16, number(2) as u8, flag(3)),
            "J" => self.engine.language_chosen_by_user(),
            "N" => self.engine.start_new_session(),
            "S" => self.engine.set_check_spelling(),
            "T" => self.engine.temp_off_spell_checking(),
            "F" => self.engine.temp_off_engine(flag(1)),
            "O" => self.set_option(number(1) as usize, number(2)),
            "C" => self.engine.macros.on_table_code_change(code_table),
            "A" => self.engine.macros.add(&bytes(1), &bytes(2), code_table),
            "D" => {
                let removed = self.engine.macros.remove(&bytes(1), code_table);
                self.mix(removed as u32);
            }
            "H" => {
                let exists = self.engine.macros.contains(&bytes(1), code_table);
                self.mix(exists as u32);
            }
            "G" => {
                let data = self.engine.macros.save_data();
                self.mix_bytes(&data);
                let all: Vec<(Vec<u8>, Vec<u8>)> = self
                    .engine
                    .macros
                    .all()
                    .map(|(text, content)| (text.to_vec(), content.to_vec()))
                    .collect();
                for (text, content) in all {
                    self.mix_bytes(&text);
                    self.mix_bytes(&content);
                }
            }
            "I" => self.engine.macros.load(&bytes(1), code_table),
            "P" => {
                let file = self.engine.macros.export();
                self.mix_bytes(&file);
            }
            "R" => self.engine.macros.import(&bytes(2), flag(1), code_table),
            "Y" => {
                self.engine.macros.content_expander = if flag(1) {
                    Some(Box::new(expand_test_content))
                } else {
                    None
                };
            }
            "V" => {
                self.convert_options = ConvertOptions {
                    from_code: number(1) as u8,
                    to_code: number(2) as u8,
                    to_all_caps: flag(3),
                    to_all_non_caps: flag(4),
                    to_caps_first_letter: flag(5),
                    to_caps_each_word: flag(6),
                    remove_mark: flag(7),
                };
            }
            "X" => {
                let converted = self.convert_options.convert(&bytes(1));
                self.mix_bytes(&converted);
            }
            "WI" => self.smart_switch.load(&bytes(1)),
            "WG" => {
                let status = self.smart_switch.app_input_method_status(&bytes(1), number(2));
                self.mix(status as u32);
            }
            "WS" => self.smart_switch.set_app_input_method_status(&bytes(1), number(2)),
            "WD" => {
                let data = self.smart_switch.save_data();
                self.mix_bytes(&data);
            }
            "B" => {
                let count = &mut self.engine.hook.backspace_count;
                *count = match number(1) {
                    0 => 0,
                    1 => count.wrapping_add(1),
                    _ => count.wrapping_sub(1),
                };
            }
            "U" => {
                self.engine.hook.macro_data.pop();
            }
            "Z" => self.engine.reset_after_fault(),
            other => panic!("unknown command {other}"),
        }
    }

    fn describe(&self) -> String {
        let hook = &self.engine.hook;
        let list = |data: &[u32]| {
            data.iter()
                .map(|value| format!("{value:x}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            "{} {} {} {} | {} | mk {} | md {} | cs {} | {:016x}",
            hook.code,
            hook.backspace_count,
            hook.new_char_count,
            hook.ext_code,
            list(&hook.char_data),
            list(&hook.macro_key),
            list(&hook.macro_data),
            self.engine.options.check_spelling,
            self.hash
        )
    }
}

/// Runs `stream`. A command that makes the engine fail is listed in the faults and the engine
/// is reset, as the app's boundary does. `details` are the commands to describe one by one.
pub fn replay(stream: &str, english_words: &str, syllables: &str, details: std::ops::Range<usize>) -> Outcome {
    let mut engine = Engine::new();
    engine.words.load_english_words(english_words.as_bytes());
    engine.words.load_vietnamese_syllables(syllables.as_bytes());
    let mut replayer = Replayer {
        engine,
        smart_switch: SmartSwitch::new(),
        convert_options: ConvertOptions::default(),
        hash: HASH_START,
        app_view_hash: HASH_START,
    };
    let mut outcome = Outcome {
        checkpoints: Vec::new(),
        app_view_hash: 0,
        faults: Vec::new(),
        details: String::new(),
    };
    let mut count = 0;
    for (index, line) in stream.lines().enumerate() {
        let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
        if catch_unwind(AssertUnwindSafe(|| replayer.execute(&tokens))).is_err() {
            outcome.faults.push(index);
            replayer.engine.reset_after_fault();
            replayer.mix(FAULT_MARKER);
        }
        replayer.mix_state();
        if details.contains(&index) {
            writeln!(outcome.details, "{index}: {line} => {}", replayer.describe()).unwrap();
        }
        count = index + 1;
        if count % CHECKPOINT_INTERVAL == 0 {
            outcome.checkpoints.push(replayer.hash);
        }
    }
    if count % CHECKPOINT_INTERVAL != 0 || count == 0 {
        outcome.checkpoints.push(replayer.hash);
    }
    outcome.app_view_hash = replayer.app_view_hash;
    outcome
}
