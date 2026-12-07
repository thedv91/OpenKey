// Each test binary uses a part of this.
#![allow(dead_code)]

pub mod replay;
pub mod streams;
pub mod typing;

/// The word lists the app ships: English words, then Vietnamese syllables.
pub fn word_lists() -> (String, String) {
    word_lists_in(&format!("{}/../macOS/ModernKey/WordLists", env!("CARGO_MANIFEST_DIR")))
}

pub fn word_lists_in(folder: &str) -> (String, String) {
    let read = |name: &str| std::fs::read_to_string(format!("{folder}/{name}")).unwrap();
    (read("EnglishWords.txt"), read("VietnameseSyllables.txt"))
}
