//! What the user sees for the keys they type.

mod support;

use openkey_engine::engine::{DO_NOTHING, Engine, INPUT_VNI, KeyEvent, KeyEventState, RESTORE_AND_START_NEW_SESSION};
use openkey_engine::keys::{KEY_DELETE, KEY_RETURN, KEY_TAB};
use support::typing::{engine, expect, expect_escape, starting_options, type_keys};

fn engine_with_word_lists() -> Engine {
    let (english_words, syllables) = support::word_lists();
    let mut engine = engine();
    engine.words.load_english_words(english_words.as_bytes());
    engine.words.load_vietnamese_syllables(syllables.as_bytes());
    engine
}

#[test]
fn vietnamese() {
    let engine = &mut engine();
    expect(engine, "tieengs vieetj ", "tiếng việt ");
    expect(engine, "dduwowngf hoaf", "đường hòa");
    expect(engine, "xooong", "xoong");
    engine.options.input_type = INPUT_VNI;
    expect(engine, "d9uo7ng2 ", "đường ");
}

#[test]
fn every_key_types_a_character() {
    let engine = &mut engine();
    expect(engine, "were ", "uể ");
    expect(engine, "aasa", "áa");
    expect(engine, "[oo", "oo");
    engine.options.check_spelling = 0;
    expect(engine, "qunf", "qùn");
    expect(engine, "qunff", "qunf");
    engine.options.use_modern_orthography = 1;
    expect(engine, "logif", "logì");
}

#[test]
fn stretched_vowel_keeps_mark() {
    let engine = &mut engine();
    expect(engine, "ddufuu", "đùuu");
    expect(engine, "mayfy", "màyy");
    expect(engine, "gifii", "gìii");
    expect(engine, "huuwj", "hựu");
    expect(engine, "hujuw", "hựu");
    // Backspace moves the mark back
    expect(engine, "huwuij<", "hựu");
    expect(engine, "cuuar<", "củu");
    expect(engine, "ddufuu<", "đùu");
}

#[test]
fn vni_digit_after_consonant() {
    let engine = &mut engine();
    engine.options.input_type = INPUT_VNI;
    expect(engine, "d9ot87", "đot87");
}

#[test]
fn restore_wrong_spelling() {
    let engine = &mut engine();
    engine.options.restore_if_wrong_spelling = 1;
    expect(engine, "data ", "dât ");
    expect(engine, "windows ", "windows ");
    // keys of deleted characters stay deleted
    expect(engine, "chuws<ajk ", "chajk ");
    expect(engine, "dduwowcj<<k ", "dduwk ");
    // the keys of a word reached again through Backspace are unknown, so it is left alone
    expect(engine, "this a<<k ", "thík ");
    expect(engine, "this,<k ", "thík ");
    // after a click the old word is out of reach
    expect(engine, "thisk|moojt ", "thíkmột ");
    expect(
        engine,
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaas ",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaas ",
    );
}

#[test]
fn escape() {
    let engine = &mut engine();
    expect(engine, "this^", "thí");
    expect_escape(engine, "this^", true);

    engine.options.restore_on_esc = 1;
    expect(engine, "this^", "this");
    expect_escape(engine, "this^", false);
    expect_escape(engine, "this^^", true);
    expect(engine, "This^", "This");
    expect(engine, "did^", "did");
    expect(engine, "add^", "add");
    expect(engine, "pass^", "pass");
    expect(engine, "[^", "[");
    // the rest of the word stays as typed
    expect(engine, "too^ns ", "toons ");
    expect(engine, "too^ toos", "too tố");
    engine.options.quick_start_consonant = 1;
    engine.options.quick_end_consonant = 1;
    expect(engine, "too^k ", "took ");
    expect(engine, "foo^t ", "foot ");
    // the typed keys do not spell the word a quick consonant made
    expect(engine, "fair <<^", "phả");
    expect_escape(engine, "fair <<^", true);
    engine.options.quick_start_consonant = 0;
    engine.options.quick_end_consonant = 0;
    expect(engine, "chuws<ajk^", "chajk");
    expect(engine, "aaa<s^", "as");
    expect(engine, "aasa<^", "as");
    expect(engine, "passwi<ord^", "password");
    expect(engine, "mujaff<^", "mua");
    expect(engine, "were<^", "w");
    expect(engine, "were^", "were");
    expect(engine, "wwindowsn<^", "wwindows");
    expect(engine, "axss<^", "a");
    expect(engine, "toasn<<^", "tos");
    expect(engine, "basz<as^", "bas");
    // nothing to undo: dialogs and editors get their Escape
    expect_escape(engine, "^", true);
    expect_escape(engine, "toi^", true);
    expect_escape(engine, "this ^", true);
    expect_escape(engine, "this,^", true);
    expect_escape(engine, "this|^", true);

    engine.options.upper_case_first_char = 1;
    expect(engine, "a. this^", "a. This");

    engine.options = starting_options();
    engine.options.restore_on_esc = 1;
    engine.options.input_type = INPUT_VNI;
    expect(engine, "a1^", "a1");
}

#[test]
fn english_words() {
    let engine = &mut engine_with_word_lists();
    expect(engine, "data ", "dât ");

    engine.options.restore_english_word = 1;
    expect(engine, "data ", "data ");
    expect(engine, "Data, DATA.", "Data, DATA.");
    expect(engine, "password different less ", "password different less ");
    expect(engine, "passwi<ord ", "password ");
    expect(engine, "ios ", "ios ");
    // a Vietnamese syllable wins
    expect(engine, "this too ", "thí tô ");
    expect(engine, "aas aa ddc ", "ấ â đc ");
    expect(engine, "hoaf hoafn ", "hòa hoàn ");
    // unless it is far rarer than the English word
    expect(engine, "of is was how test, TEST.", "of is was how test, TEST.");
    // the same syllable from keys that are not the marked word
    expect(engine, "list lits ", "list lít ");
    expect(engine, "these did been car there as rest ", "thế đi bên cả thể á rét ");
    // symbols on the number row end a word too
    expect(engine, "origin! (data) test@", "origin! (data) test@");
    // "of" typed as "off" on purpose
    expect(engine, "off ", "of ");
    expect(engine, "passs ", "pass ");

    engine.options.use_modern_orthography = 1;
    expect(engine, "hoaf ", "hoà ");

    type_keys(engine, "data");
    engine.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, KEY_TAB, 0, true);
    assert_eq!(engine.hook.code, DO_NOTHING, "Command + Tab reaches the app unchanged");
}

#[test]
fn backspace_undoes_a_guessed_english_word() {
    let engine = &mut engine_with_word_lists();
    engine.options.restore_english_word = 1;
    // the first Backspace takes the key that ended the word
    expect(engine, "is <", "is");
    expect(engine, "is <, ", "is, ");
    // the second one brings the Vietnamese word back, and it stays
    expect(engine, "is <<", "í");
    expect(engine, "a is << b ", "a í b ");
    expect(engine, "a is,<<, b ", "a í, b ");
    expect(engine, "a test!<<!", "a tét!");
    expect(engine, "List <<", "Lít");
    expect(engine, "see <<s ", "sế ");
    expect(engine, "is <<< b ", " b ");
    // only for that word
    expect(engine, "is << is ", "í is ");
    // any other key in between ends the chance
    expect(engine, "is  <<<", "i");
    expect(engine, "is <t<<", "i");
    expect(engine, "is |<<", "i");
    // "dât" is no word to go back to
    expect(engine, "data <<e ", "date ");

    // the app starts a new session when the language changes
    for keys in ["is ", "is,"] {
        type_keys(engine, keys);
        engine.start_new_session();
        for _ in 0..2 {
            engine.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, KEY_DELETE, 0, false);
            assert_eq!(
                engine.hook.code, DO_NOTHING,
                "Backspace after {keys:?} and a language change"
            );
        }
    }

    // after Return the cursor is on another line
    type_keys(engine, "is");
    engine.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, KEY_RETURN, 0, false);
    assert_eq!(engine.hook.code, RESTORE_AND_START_NEW_SESSION);
    engine.start_new_session();
    for _ in 0..2 {
        engine.handle_event(KeyEvent::Keyboard, KeyEventState::KeyDown, KEY_DELETE, 0, false);
        assert_eq!(engine.hook.code, DO_NOTHING, "Backspace after Return");
    }

    engine.options.restore_on_esc = 1;
    expect(engine, "is <<^", "is");
}

#[test]
fn horn_typed_after_a_mark_keeps_the_character_before_the_word() {
    let engine = &mut engine();
    expect(engine, "ab isw", "ab iứ");
}

#[test]
fn word_list_without_a_final_line_break() {
    let engine = &mut engine();
    engine.options.restore_english_word = 1;
    engine.words.load_english_words(b"data\r\nless");
    expect(engine, "data less ", "data less ");
}

#[test]
fn macros() {
    let engine = &mut engine_with_word_lists();
    engine.options.use_macro = 1;
    engine.macros.add(b"ko", "không".as_bytes(), 0);
    engine.macros.add(b"nay", b"{date}", 0);
    expect(engine, "ko ", "không ");
    expect(engine, "ko,", "không,");
    engine.macros.content_expander = Some(Box::new(|content| {
        if content == b"{date}" {
            b"07/12".to_vec()
        } else {
            content.to_vec()
        }
    }));
    expect(engine, "ko nay ", "không 07/12 ");
    engine.macros.content_expander = None;

    // a word given back by Escape is also the macro shortcut
    engine.options.restore_on_esc = 1;
    engine.macros.add(b"as", b"alias", 0);
    expect(engine, "as^ ", "alias ");
    // a word taken back from English is the shortcut again, not only the letters typed after it
    engine.options.restore_english_word = 1;
    engine.macros.add(b"t", b"tea", 0);
    engine.macros.add("ít".as_bytes(), b"few", 0);
    expect(engine, "is <<t ", "few ");
    expect(engine, "is,<<t ", "few ");
    // the keys of a shortcut are not the keys of the text that replaced it
    expect_escape(engine, "ko <^", true);
}
