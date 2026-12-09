//! Writes the command streams of the tests and replays them, to compare two builds of the engine
//! or the engine with the C interface around it.
//!
//!   trace gen NAME WORD_LIST_FOLDER STREAM
//!   trace run WORD_LIST_FOLDER STREAM OUTPUT [FROM TO]
//!
//! NAME is english, vietnamese, sentences, fuzz, switch or api. `run` writes OUTPUT.checkpoints (a hash
//! every 1024 commands, to find where two builds part), OUTPUT.faults and
//! OUTPUT.app-view (the hash tests/c/replay.c must end with), and prints one line for every
//! command from FROM up to TO. With TRACE_PANICS set it prints why a command failed.

#[path = "../tests/support/mod.rs"]
mod support;

use std::fs;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    match arguments.get(1).map(String::as_str) {
        Some("gen") => {
            let (english_words, syllables) = support::word_lists_in(&arguments[3]);
            fs::write(
                &arguments[4],
                support::streams::build(&arguments[2], &english_words, &syllables),
            )
            .unwrap();
        }
        Some("run") => {
            let (english_words, syllables) = support::word_lists_in(&arguments[2]);
            let stream = fs::read_to_string(&arguments[3]).unwrap();
            let details = match (arguments.get(5), arguments.get(6)) {
                (Some(from), Some(to)) => from.parse().unwrap()..to.parse().unwrap(),
                _ => 0..0,
            };
            std::panic::set_hook(Box::new(|panic| {
                if std::env::var_os("TRACE_PANICS").is_some() {
                    eprintln!("{panic}");
                }
            }));
            let outcome = support::replay::replay(&stream, &english_words, &syllables, details);
            let lines = |values: Vec<String>| values.join("\n") + "\n";
            fs::write(
                format!("{}.checkpoints", arguments[4]),
                lines(outcome.checkpoints.iter().map(|hash| format!("{hash:016x}")).collect()),
            )
            .unwrap();
            fs::write(
                format!("{}.faults", arguments[4]),
                lines(outcome.faults.iter().map(usize::to_string).collect()),
            )
            .unwrap();
            fs::write(
                format!("{}.app-view", arguments[4]),
                format!("{:016x}\n", outcome.app_view_hash),
            )
            .unwrap();
            print!("{}", outcome.details);
            eprintln!(
                "{} checkpoints, {} faults, final hash {:016x}",
                outcome.checkpoints.len(),
                outcome.faults.len(),
                outcome.final_hash()
            );
        }
        _ => eprintln!(
            "usage: trace gen NAME WORD_LIST_FOLDER STREAM | trace run WORD_LIST_FOLDER STREAM OUTPUT [FROM TO]"
        ),
    }
}
