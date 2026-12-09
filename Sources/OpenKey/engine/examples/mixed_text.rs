//! Measures how much of a text comes out right when it is typed in Telex without ever pressing the
//! switch key. One message per line, sent with Return; a word with a Vietnamese letter counts as
//! Vietnamese.
//!
//!   mixed_text WORD_LIST_FOLDER TEXT
//!
//! Prints the share of wrong words with the automatic language switch off and on, and the mistakes
//! made most often.

#[path = "../tests/support/mod.rs"]
mod support;

use std::collections::HashMap;
use std::fs;
use support::typing::{engine, type_keys, type_keys_in};

/// Each letter with its marks, in the order of the Telex keys: none, s, f, r, x, j.
const VOWELS: [(&str, &str); 12] = [
    ("a", "aáàảãạ"),
    ("aw", "ăắằẳẵặ"),
    ("aa", "âấầẩẫậ"),
    ("e", "eéèẻẽẹ"),
    ("ee", "êếềểễệ"),
    ("i", "iíìỉĩị"),
    ("o", "oóòỏõọ"),
    ("oo", "ôốồổỗộ"),
    ("ow", "ơớờởỡợ"),
    ("u", "uúùủũụ"),
    ("uw", "ưứừửữự"),
    ("y", "yýỳỷỹỵ"),
];

/// The keys of a Vietnamese word, with the mark typed last. `None` when a letter has no key.
fn telex_keys(word: &str) -> Option<String> {
    let mut keys = String::new();
    let mut mark = None;
    for letter in word.chars() {
        let lowercase = letter.to_lowercase().next()?;
        let mut letter_keys = lowercase.to_string();
        if lowercase == 'đ' {
            letter_keys = "dd".into();
        }
        for (vowel_keys, marked) in VOWELS {
            if let Some(position) = marked.chars().position(|vowel| vowel == lowercase) {
                letter_keys = vowel_keys.into();
                mark = mark.or("sfrxj".chars().nth(position.wrapping_sub(1)));
            }
        }
        if letter.is_uppercase() {
            letter_keys[..1].make_ascii_uppercase();
        }
        keys.push_str(&letter_keys);
    }
    keys.extend(mark);
    keys.is_ascii().then_some(keys)
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let (english_words, syllables) = support::word_lists_in(&arguments[1]);
    let text = fs::read_to_string(&arguments[2]).unwrap();

    for auto_switch in 0..2 {
        let mut plain = engine();
        let mut engine = engine();
        engine.words.load_english_words(english_words.as_bytes());
        engine.words.load_vietnamese_syllables(syllables.as_bytes());
        engine.options.restore_english_word = 1;
        engine.options.auto_switch_language = auto_switch;

        let mut is_english = false;
        let mut word_count = 0;
        let mut mistakes: HashMap<String, usize> = HashMap::new();
        for line in text.lines() {
            let mut keys = String::new();
            let mut wanted = String::new();
            for part in line.split_inclusive(|character: char| !character.is_alphabetic()) {
                let word = part.trim_end_matches(|character: char| !character.is_alphabetic());
                let separator = &part[word.len()..];
                // characters the test keyboard uses for something else, or has no key for
                let separator = if separator.is_empty() || (separator.is_ascii() && !"<^|~".contains(separator)) {
                    separator
                } else {
                    " "
                };
                word_count += !word.is_empty() as usize;
                if word.is_ascii() {
                    keys += word;
                    wanted += word;
                } else if let Some(word_keys) = telex_keys(word) {
                    // as the engine writes it: "hòa" and "hoà" are both right
                    wanted += type_keys(&mut plain, &word_keys).text.as_str();
                    keys += &word_keys;
                }
                keys += separator;
                wanted += separator;
            }
            let typed = type_keys_in(&mut engine, is_english, &(keys + "\n"));
            is_english = typed.is_english;
            for (typed, wanted) in typed.text.split_whitespace().zip(wanted.split_whitespace()) {
                if typed != wanted {
                    *mistakes.entry(format!("{wanted}>{typed}")).or_default() += 1;
                }
            }
        }

        let wrong: usize = mistakes.values().sum();
        let share = 100.0 * wrong as f64 / word_count as f64;
        println!("automatic switch {auto_switch}: {wrong} of {word_count} words wrong ({share:.2}%)");
        let mut mistakes: Vec<_> = mistakes.into_iter().collect();
        mistakes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (mistake, count) in mistakes.iter().take(20) {
            println!("  {count} {mistake}");
        }
    }
}
