//! What the user sees for the keys they type.

mod support;

use openkey_engine::engine::{
    DO_NOTHING, Engine, INPUT_VNI, KEEP_LANGUAGE, KeyEvent, KeyEventState, RESTORE_AND_START_NEW_SESSION,
    SWITCH_TO_VIETNAMESE,
};
use openkey_engine::keys::{KEY_DELETE, KEY_RETURN, KEY_TAB};
use openkey_engine::tables::character_to_key;
use support::typing::{engine, expect, expect_escape, starting_options, type_keys, type_keys_in};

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

fn switching_engine() -> Engine {
    let mut engine = engine_with_word_lists();
    engine.options.restore_english_word = 1;
    engine.options.auto_switch_language = 1;
    engine
}

#[track_caller]
fn expect_from_english(engine: &mut Engine, keys: &str, wanted: &str, is_english: bool) {
    let typed = type_keys_in(engine, true, keys);
    assert_eq!(
        (typed.text.as_str(), typed.is_english),
        (wanted, is_english),
        "typing {keys:?} in English mode"
    );
}

#[track_caller]
fn expect_from_vietnamese(engine: &mut Engine, keys: &str, wanted: &str, is_english: bool) {
    let typed = type_keys_in(engine, false, keys);
    assert_eq!(
        (typed.text.as_str(), typed.is_english),
        (wanted, is_english),
        "typing {keys:?} in Vietnamese mode"
    );
}

#[test]
fn vietnamese_word_switches_from_english() {
    let engine = &mut switching_engine();
    expect_from_english(engine, "truowngf hocj ", "trường học ", false);
    expect_from_english(engine, "hello Khoong ", "hello Không ", false);
    for end in [",", ";", ":", "?", "!", "\"", ")"] {
        expect_from_english(engine, &format!("vaang{end}"), &format!("vâng{end}"), false);
    }
    expect_from_english(engine, "(vaang \"", "(vâng \"", false);
    expect_from_english(engine, "khoomg<<ng ", "không ", false);
    expect_from_english(engine, "cuar cura gif ", "của của gì ", false);

    // English, code, or no syllable
    expect_from_english(
        engine,
        "this is the sex data tar var tmux ",
        "this is the sex data tar var tmux ",
        true,
    );
    // two keys are more often a command or an abbreviation than a word
    expect_from_english(engine, "dd ur ar aj ", "dd ur ar aj ", true);
    expect_from_english(engine, "owr ", "ở ", false);
    // plain letters read the same in both languages
    expect_from_english(engine, "anh em ", "anh em ", true);
    // a capital inside the word
    expect_from_english(engine, "KHOONG khOong ", "KHOONG khOong ", true);
    // part of a name, a path or a code, or sent with the next key
    for keys in [
        "vaang.", "vaang\n", "vaang-", "vaang_", "vaang/", "/vaang ", "a.vaang ", "a-vaang ", "a_vaang ", "1vaang ",
        "'vaang ",
    ] {
        expect_from_english(engine, keys, keys, true);
    }
    // the rest of a word that was there before
    expect_from_english(engine, "<vaang vaang ", "vaang vâng ", false);
    // after a click the word is a new one
    expect_from_english(engine, "/|vaang ", "/vâng ", false);

    for (option, name) in [(0, "off"), (1, "VNI")] {
        let engine = &mut switching_engine();
        if option == 0 {
            engine.options.auto_switch_language = 0;
        } else {
            engine.options.input_type = INPUT_VNI;
        }
        let keys = if option == 0 { "vaang " } else { "va6ng " };
        assert_eq!(type_keys_in(engine, true, keys).text, keys, "{name}");
    }
    engine.options.restore_english_word = 0;
    expect_from_english(engine, "vaang ", "vaang ", true);
}

#[test]
fn switch_to_vietnamese_takes_the_vietnamese_words_before() {
    let engine = &mut switching_engine();
    expect_from_vietnamese(engine, "~duwx lieeuj ", "dữ liệu ", false);
    expect_from_vietnamese(engine, "~Duwx  lieeuj,", "Dữ  liệu,", false);
    expect_from_english(engine, "ys kieens ", "ý kiến ", false);
    // past a word that reads the same in both languages
    expect_from_vietnamese(engine, "~hoom nay ddi ", "hôm nay đi ", false);
    expect_from_vietnamese(engine, "~nay lieeuj ", "nay liệu ", false);
    expect_from_vietnamese(engine, "~hoom server ddi ", "hoom server đi ", false);
    // as in Vietnamese mode: "car" gives "cả", but "is" stays English
    expect_from_english(engine, "car nhaf ", "cả nhà ", false);
    expect_from_english(engine, "ys is kieens ", "ys is kiến ", false);
    // not past punctuation, nor into a name
    for before in ["ys, ", "ys. ", "a.ys ", "YS ", "1ys "] {
        expect_from_english(engine, &format!("{before}kieens "), &format!("{before}kiến "), false);
    }
    // nor into text typed before the switch to English, or before the cursor moved
    expect_from_vietnamese(
        engine,
        "hello world server <ys kieens ",
        "hello world serverys kiến ",
        false,
    );
    expect_from_english(engine, "<ys kieens ", "ys kiến ", false);
    expect_from_english(engine, "ys |kieens ", "ys kiến ", false);

    // 30 keys fit, 31 do not
    expect_from_vietnamese(
        engine,
        "~cos nay nay nay nay nay lieeuj ",
        "có nay nay nay nay nay liệu ",
        false,
    );
    expect_from_vietnamese(
        engine,
        "~cos  nay nay nay nay nay lieeuj ",
        "cos  nay nay nay nay nay liệu ",
        false,
    );

    // Backspace takes back all of them, and they stay English after that
    expect_from_vietnamese(engine, "~duwx lieeuj <", "dữ liệu", false);
    expect_from_vietnamese(engine, "~duwx lieeuj <<", "duwx lieeuj", true);
    expect_from_vietnamese(engine, "~duwx lieeuj << nhes ", "duwx lieeuj nhé ", false);
    // a word the user goes back into
    expect_from_vietnamese(engine, "~hoaf lieeuj n<<<<<<<n ", "hoàn ", false);
}

/// The choice ends with the Vietnamese text typed after it.
#[test]
fn old_choice_of_language_keeps_no_english_word() {
    let engine = &mut switching_engine();
    type_keys_in(engine, true, "~vaang ");
    for character in *b"vaang " {
        engine.handle_english_key(character_to_key(character as u32).unwrap() as u16, 0, false);
    }
    assert_eq!(engine.hook.language_switch, SWITCH_TO_VIETNAMESE);
}

#[test]
fn word_after_switch_to_vietnamese_can_be_edited() {
    let engine = &mut switching_engine();
    expect_from_english(engine, "hoaf <n ", "hoàn ", false);
    expect_from_english(engine, "hoaf,<n ", "hoàn ", false);
    engine.options.use_macro = 1;
    engine.macros.add(b"ko", "không".as_bytes(), 0);
    expect_from_english(engine, "vaang ko ", "vâng không ", false);
    // a sentence that ended before the English text gives no capital to the words after it
    engine.options.upper_case_first_char = 1;
    expect_from_vietnamese(engine, "vaang. ~ok vaang em ", "vâng. ok vâng em ", false);
}

#[test]
fn two_backspaces_undo_the_switch_to_vietnamese() {
    let engine = &mut switching_engine();
    expect_from_english(engine, "gif <", "gì", false);
    expect_from_english(engine, "gif <<", "gif", true);
    expect_from_english(engine, "gif,<<", "gif", true);
    // the word stays English when it ends again, the next one is free
    expect_from_english(engine, "gif << ", "gif ", true);
    expect_from_english(engine, "gif << gif ", "gif gì ", false);
    expect_from_english(engine, "gif <<s,", "gifs,", true);
    // any key in between ends the chance
    expect_from_english(engine, "gif a<<<", "g", false);
    // a guess of the other kind is undone in its own way
    expect_from_english(engine, "gif is <<", "gì í", false);
}

#[test]
fn three_english_words_switch_from_vietnamese() {
    let engine = &mut switching_engine();
    expect_from_vietnamese(engine, "hello world ", "hello world ", false);
    expect_from_vietnamese(engine, "hello world server ", "hello world server ", true);
    expect_from_vietnamese(
        engine,
        "hello, world! server, this ",
        "hello, world! server, this ",
        true,
    );
    expect_from_vietnamese(engine, "update  data  server ", "update  data  server ", true);
    expect_from_vietnamese(engine, "hello world server vaang ", "hello world server vâng ", false);
    expect_from_vietnamese(engine, "hello world server.vaang ", "hello world server.vaang ", true);
    // one or two English words are part of a Vietnamese sentence
    expect_from_vietnamese(engine, "deploy leen server nhes\n", "deploy lên server nhé\n", false);
    expect_from_vietnamese(engine, "update server roofi\n", "update server rồi\n", false);

    // "can" and "these" are Vietnamese too, so they end the run
    expect_from_vietnamese(engine, "hello world can server ", "hello world can server ", false);
    expect_from_vietnamese(engine, "hello world these server ", "hello world thế server ", false);
    // Backspace inside a word does not, and going back into a word does not count it twice
    expect_from_vietnamese(engine, "hello world sever<<<rver ", "hello world server ", true);
    expect_from_vietnamese(engine, "hello world < ", "hello world ", false);
    // a click may move the cursor to another sentence
    expect_from_vietnamese(engine, "hello world |server ", "hello world server ", false);
    // without the space the next word is the end of "server"
    expect_from_vietnamese(engine, "hello world server <vaang ", "hello world servervaang ", true);

    engine.options.use_macro = 1;
    engine.macros.add(b"help", b"SOS", 0);
    expect_from_vietnamese(engine, "hello world help ", "hello world SOS ", false);

    engine.options.auto_switch_language = 0;
    expect_from_vietnamese(engine, "hello world server ", "hello world server ", false);
}

#[test]
fn first_word_after_the_hot_key_stays_english() {
    let engine = &mut switching_engine();
    expect_from_vietnamese(engine, "~gif ", "gif ", true);
    expect_from_vietnamese(engine, "~ gif gif ", " gì gì ", false);
    expect_from_vietnamese(engine, "hello world ~~server ", "hello world server ", false);
    // a click does not end the choice
    expect_from_vietnamese(engine, "~|truowngf ", "truowngf ", true);

    // a word with the engine turned off stays, even before a Vietnamese one
    let engine = &mut switching_engine();
    type_keys_in(engine, true, "");
    engine.temp_off_engine(true);
    for character in *b"gif nhes " {
        assert_eq!(engine.hook.language_switch, KEEP_LANGUAGE);
        engine.handle_english_key(character_to_key(character as u32).unwrap() as u16, 0, false);
    }
    assert_eq!(engine.hook.language_switch, SWITCH_TO_VIETNAMESE);
    assert_eq!(engine.hook.backspace_count, 4);
}

#[test]
fn macro_in_english_mode_starts_a_new_word() {
    let engine = &mut switching_engine();
    engine.options.use_macro = 1;
    engine.macros.add(b"k", b"1", 0);
    type_keys_in(engine, true, "");
    for character in *b"k vaang " {
        let key = character_to_key(character as u32).unwrap() as u16;
        engine.english_mode(KeyEventState::KeyDown, key, false, false);
        if engine.hook.code == DO_NOTHING {
            engine.handle_english_key(key, 0, false);
        }
    }
    assert_eq!(engine.hook.language_switch, SWITCH_TO_VIETNAMESE);
}
