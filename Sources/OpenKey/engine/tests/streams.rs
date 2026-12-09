//! Pins the engine's answer to every command of the generated key streams: over five million
//! keys and calls, covering each input method, code table and switch. A hash that changes means
//! some key now types something else; `cargo run --release --example trace` prints the answers
//! command by command to find which.

mod support;

use support::replay::replay;
use support::streams::build;

/// `faults` is the number of commands that make the engine fail and start the word again.
#[track_caller]
fn expect_answers(name: &str, faults: usize, final_hash: u64) {
    let (english_words, syllables) = support::word_lists();
    let stream = build(name, &english_words, &syllables);
    let outcome = replay(&stream, &english_words, &syllables, 0..0);
    assert_eq!(
        (outcome.faults.len(), format!("{:016x}", outcome.final_hash())),
        (faults, format!("{final_hash:016x}")),
        "faults and final hash of the {name} stream"
    );
}

#[test]
fn english_words_stream() {
    expect_answers("english", 0, 0xa3f0aed381b35f60);
}

#[test]
fn vietnamese_syllables_stream() {
    expect_answers("vietnamese", 0, 0x093e91c3d16f3b3a);
}

#[test]
fn sentences_stream() {
    expect_answers("sentences", 0, 0x34375d637a3f0bca);
}

/// The faults are a quick end consonant typed as the 32nd character of a word.
#[test]
fn random_keys_stream() {
    expect_answers("fuzz", 6, 0xfe95a8dc29c95004);
}

#[test]
fn language_switch_stream() {
    expect_answers("switch", 0, 0x969e28fe54aa390e);
}

#[test]
fn macros_convert_tool_and_smart_switch_stream() {
    expect_answers("api", 0, 0x4ca4df5e955348b6);
}
