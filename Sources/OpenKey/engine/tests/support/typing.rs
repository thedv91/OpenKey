//! Types keys into the engine and applies its answers to a text buffer, the way the app does.

use openkey_engine::engine::{
    DO_NOTHING, Engine, INPUT_TELEX, KeyEvent, KeyEventState, Options, REPLACE_MACRO, RESTORE,
    RESTORE_AND_START_NEW_SESSION, SWITCH_TO_ENGLISH, SWITCH_TO_VIETNAMESE,
};
use openkey_engine::keys::{
    CAPS_MASK, CHAR_CODE_MASK, CHAR_MASK, KEY_DELETE, KEY_ESC, KEY_RETURN, PURE_CHARACTER_MASK,
};
use openkey_engine::tables::{character_to_key, key_code_to_character};

pub struct Typed {
    /// What the user sees.
    pub text: String,
    /// The last Escape was passed on to the focused app.
    pub escape_reached_app: bool,
    /// The language after the last key.
    pub is_english: bool,
}

/// The options the tests start from: Telex, Unicode, spell checking on, every other switch off.
pub fn starting_options() -> Options {
    Options {
        input_type: INPUT_TELEX,
        check_spelling: 1,
        ..Options::default()
    }
}

pub fn engine() -> Engine {
    let mut engine = Engine::new();
    engine.options = starting_options();
    engine
}

fn click(engine: &mut Engine) {
    engine.handle_event(KeyEvent::Mouse, KeyEventState::MouseDown, 0, 0, false);
}

fn append(text: &mut Vec<u16>, data: u32) {
    if data & (CHAR_CODE_MASK | PURE_CHARACTER_MASK) != 0 {
        text.push(data as u16);
        return;
    }
    // A key code with no character reaches the focused app as NUL; show it instead of hiding it.
    let character = key_code_to_character(data);
    text.push(if character != 0 { character } else { '␀' as u16 });
}

/// `keys`: letters, digits and punctuation as typed on a US keyboard (capitals use Shift).
/// `<` is Backspace, `^` is Escape, `|` is a mouse click, `~` is the hot key that switches the
/// language, and a line break is Return.
pub fn type_keys(engine: &mut Engine, keys: &str) -> Typed {
    type_keys_in(engine, false, keys)
}

/// Starts in English or Vietnamese mode, and follows the switches the engine asks for.
pub fn type_keys_in(engine: &mut Engine, mut is_english: bool, keys: &str) -> Typed {
    engine.init();
    engine.set_check_spelling();
    // Two clicks: a word left over from the previous call may answer the first one with a restore.
    click(engine);
    engine.start_new_session();
    click(engine);

    let mut text: Vec<u16> = Vec::new();
    let mut escape_reached_app = false;
    for character in keys.bytes() {
        if character == b'|' {
            click(engine);
            continue;
        }

        if character == b'~' {
            is_english = !is_english;
            engine.language_chosen_by_user();
            engine.start_new_session();
            continue;
        }

        let is_backspace = character == b'<';
        let is_escape = character == b'^';
        let key = if is_backspace {
            KEY_DELETE as u32
        } else if is_escape {
            KEY_ESC as u32
        } else if character == b'\n' {
            KEY_RETURN as u32
        } else {
            character_to_key(character as u32).unwrap()
        };
        let caps_status = if key & CAPS_MASK != 0 { 1 } else { 0 };
        let key = (key & CHAR_MASK) as u16;
        if is_english {
            engine.handle_english_key(key, caps_status, false);
        } else {
            engine.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, key, caps_status, false);
        }
        match engine.hook.language_switch {
            SWITCH_TO_ENGLISH => is_english = true,
            SWITCH_TO_VIETNAMESE => is_english = false,
            _ => {}
        }

        let hook = &engine.hook;
        let is_passed_on = matches!(hook.code, DO_NOTHING | RESTORE | RESTORE_AND_START_NEW_SESSION);
        if is_escape {
            escape_reached_app = is_passed_on;
        }

        if hook.code != DO_NOTHING {
            for _ in 0..hook.backspace_count {
                text.pop();
            }
            if hook.code == REPLACE_MACRO {
                for &data in &hook.macro_data {
                    append(&mut text, data);
                }
                text.push(character as u16);
            } else {
                for &data in hook.char_data[..hook.new_char_count as usize].iter().rev() {
                    append(&mut text, data);
                }
            }
        }
        if is_passed_on && is_backspace {
            text.pop();
        } else if is_passed_on && !is_escape {
            text.push(character as u16);
        }
        if hook.code == RESTORE_AND_START_NEW_SESSION {
            engine.start_new_session();
        }
    }
    Typed {
        text: String::from_utf16_lossy(&text),
        escape_reached_app,
        is_english,
    }
}

#[track_caller]
pub fn expect(engine: &mut Engine, keys: &str, wanted: &str) {
    assert_eq!(type_keys(engine, keys).text, wanted, "typing {keys:?}");
}

#[track_caller]
pub fn expect_escape(engine: &mut Engine, keys: &str, reaches_app: bool) {
    assert_eq!(
        type_keys(engine, keys).escape_reached_app,
        reaches_app,
        "Escape reaching the app after {keys:?}"
    );
}
