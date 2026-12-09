//! Builds the command streams the replayer runs. The same name always gives the same stream.

use super::replay::hex;
use openkey_engine::convert_tool::ConvertOptions;
use openkey_engine::keys::*;
use openkey_engine::tables::character_to_key;
use std::fmt::Write;

/// xorshift64*: small, and the same on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

const OPTION_INPUT_TYPE: usize = 0;
const OPTION_CODE_TABLE: usize = 2;
const OPTION_CHECK_SPELLING: usize = 3;
const OPTION_MODERN_ORTHOGRAPHY: usize = 4;
const OPTION_USE_MACRO: usize = 7;
const OPTION_RESTORE_ENGLISH_WORD: usize = 14;
/// The options the other streams change. The automatic language switch has its own stream, so the
/// others also show that typing stays the same with it off.
const OPTION_COUNT: usize = 15;
const OPTION_AUTO_SWITCH_LANGUAGE: usize = 15;

const MACROS: [(&str, &str); 13] = [
    ("ko", "không"),
    ("btw", "by the way"),
    ("vn", "Việt Nam"),
    ("hn", "{date}"),
    ("cb", "xin chào {clipboard}"),
    ("dc", "được"),
    ("Dc", "Được chứ"),
    ("smile", "😀 ok"),
    ("đc", "địa chỉ"),
    ("a1", "số 1, Thứ 2"),
    ("ơi", "ƠI ời"),
    ("x", "ĐƯỜNG dài"),
    // Longer than two typing buffers, so the engine has to save it in pieces.
    (
        "dai",
        "Cộng hòa xã hội chủ nghĩa Việt Nam, độc lập, tự do, hạnh phúc, năm 2026.",
    ),
];

const MACRO_KEYS: [&str; 21] = [
    "ko", "Ko", "KO", "btw", "Btw", "BTW", "vn", "VN", "hn", "cb", "dc", "Dc", "DC", "smile", "ddc", "DDC", "a1", "[i",
    "x", "X", "dai",
];

struct Stream {
    text: String,
}

impl Stream {
    fn new() -> Self {
        let mut stream = Stream { text: String::new() };
        stream.line("L");
        stream
    }

    fn line(&mut self, command: &str) {
        self.text.push_str(command);
        self.text.push('\n');
    }

    fn key(&mut self, key: u16, caps: u8, other_control_key: bool) {
        writeln!(self.text, "K {key} {caps} {}", other_control_key as u8).unwrap();
    }

    /// Types characters of the US keyboard, with Shift where one needs it.
    fn type_text(&mut self, text: &str) {
        for character in text.chars() {
            if let Some(key) = character_to_key(character as u32) {
                self.key(key as u16, (key & CAPS_MASK != 0) as u8, false);
            }
        }
    }

    fn option(&mut self, option: usize, value: i32) {
        writeln!(self.text, "O {option} {value}").unwrap();
        if option == OPTION_CODE_TABLE {
            self.line("C");
        }
        if option == OPTION_CHECK_SPELLING {
            self.line("S");
        }
    }

    /// The settings the engine tests start from.
    fn default_options(&mut self) {
        for option in 0..OPTION_COUNT {
            self.option(option, (option == OPTION_CHECK_SPELLING) as i32);
        }
    }

    fn random_option(&mut self, rng: &mut Rng) {
        let option = rng.below(OPTION_COUNT);
        let value = match option {
            OPTION_INPUT_TYPE => rng.below(4),
            OPTION_CODE_TABLE => rng.below(5),
            _ => rng.below(2),
        };
        self.option(option, value as i32);
    }

    fn add_macros(&mut self) {
        for (text, content) in MACROS {
            writeln!(self.text, "A {} {}", hex(text.as_bytes()), hex(content.as_bytes())).unwrap();
        }
    }
}

/// The keys that type a syllable written as in VietnameseSyllables.txt. `trailing` types the
/// hats and horns after the letters instead of next to their letter.
fn syllable_keys(spelling: &str, vni: bool, trailing: bool) -> String {
    let mut letters = String::new();
    let mut modifiers = String::new();
    let mut mark = None;
    let mut previous = ' ';
    for character in spelling.chars() {
        let modifier = match character {
            '^' if !vni => previous,
            '^' => {
                if previous == 'd' {
                    '9'
                } else {
                    '6'
                }
            }
            '+' if !vni => 'w',
            '+' => {
                if previous == 'a' {
                    '8'
                } else {
                    '7'
                }
            }
            '1'..='5' => {
                mark = Some(if vni {
                    character
                } else {
                    ['s', 'f', 'r', 'x', 'j'][character as usize - '1' as usize]
                });
                continue;
            }
            _ => {
                previous = character;
                letters.push(character);
                continue;
            }
        };
        if trailing {
            modifiers.push(modifier)
        } else {
            letters.push(modifier)
        }
    }
    letters.push_str(&modifiers);
    letters.extend(mark);
    letters
}

/// The entries of a word list, without the "!" of an English word that wins over Vietnamese.
fn words(list: &str) -> Vec<&str> {
    list.lines()
        .map(|line| line.trim().trim_end_matches('!'))
        .filter(|word| !word.is_empty())
        .collect()
}

fn english(english_words: &str) -> String {
    let mut stream = Stream::new();
    stream.default_options();
    for restore in 0..2 {
        stream.option(OPTION_RESTORE_ENGLISH_WORD, restore);
        for word in words(english_words) {
            stream.type_text(word);
            stream.type_text(" ");
        }
    }
    stream.text
}

fn vietnamese(syllables: &str) -> String {
    let mut stream = Stream::new();
    stream.default_options();
    let syllables = words(syllables);
    for vni in [false, true] {
        stream.option(OPTION_INPUT_TYPE, vni as i32);
        for trailing in [false, true] {
            for modern in 0..2 {
                stream.option(OPTION_MODERN_ORTHOGRAPHY, modern);
                for syllable in &syllables {
                    stream.type_text(&syllable_keys(syllable, vni, trailing));
                    stream.type_text(" ");
                }
            }
        }
        // capital first letter, then Caps Lock
        for syllable in &syllables {
            let keys = syllable_keys(syllable, vni, false);
            let mut characters = keys.chars();
            if let Some(first) = characters.next() {
                stream.type_text(&first.to_uppercase().to_string());
                stream.type_text(characters.as_str());
            }
            stream.type_text(" ");
        }
        for syllable in &syllables {
            for character in syllable_keys(syllable, vni, false).chars() {
                let key = character_to_key(character as u32).unwrap();
                stream.key(key as u16, 2, false);
            }
            stream.type_text(" ");
        }
    }
    // every switch on its own, over a sample of the syllables
    for option in 0..OPTION_COUNT {
        if option == OPTION_INPUT_TYPE || option == OPTION_CODE_TABLE {
            continue;
        }
        stream.default_options();
        stream.option(option, 1);
        stream.line("M");
        for syllable in syllables.iter().step_by(7) {
            stream.type_text(&syllable_keys(syllable, false, false));
            stream.type_text(" ");
        }
    }
    for code_table in 1..5 {
        stream.default_options();
        stream.option(OPTION_CODE_TABLE, code_table);
        stream.line("M");
        for syllable in syllables.iter().step_by(5) {
            stream.type_text(&syllable_keys(syllable, false, false));
            stream.type_text(" ");
        }
    }
    stream.text
}

const SEPARATORS: [&str; 12] = [" ", " ", " ", " ", " ", " ", ", ", ". ", "\n", "; ", "? ", "-"];

/// Text as people type it: words of both languages, punctuation, corrections, macros, and
/// settings that change along the way.
fn sentences(english_words: &str, syllables: &str) -> String {
    let mut rng = Rng(0x5EED_0001);
    let mut stream = Stream::new();
    stream.default_options();
    stream.option(OPTION_USE_MACRO, 1);
    stream.add_macros();
    let english_words = words(english_words);
    let syllables = words(syllables);
    let mut vni = false;

    for token in 0..250_000 {
        if token % 40 == 39 {
            stream.random_option(&mut rng);
            if rng.chance(20) {
                vni = !vni;
                stream.option(OPTION_INPUT_TYPE, vni as i32);
            }
            if rng.chance(10) {
                stream.line(if rng.chance(50) { "Y 1" } else { "Y 0" });
            }
        }

        let word = match rng.below(100) {
            0..55 => syllable_keys(rng.pick(&syllables), vni, rng.chance(15)),
            55..85 => rng.pick(&english_words).to_string(),
            85..93 => rng.pick(&MACRO_KEYS).to_string(),
            _ => (0..1 + rng.below(9))
                .map(|_| *rng.pick(&['a', 'e', 'o', 'u', 'i', 'w', 'd', 's', 'f', 'n', 'g', 't', 'h', '[']))
                .collect(),
        };
        let word = match rng.below(20) {
            0 => word.to_uppercase(),
            1 | 2 => {
                let mut characters = word.chars();
                characters
                    .next()
                    .map(|first| first.to_uppercase().chain(characters).collect())
                    .unwrap_or_default()
            }
            _ => word,
        };

        if rng.chance(3) {
            // the same word in English mode, where only macros work
            for character in word.chars() {
                if let Some(key) = character_to_key(character as u32) {
                    writeln!(stream.text, "E 0 {} {} 0", key as u16, (key & CAPS_MASK != 0) as u8).unwrap();
                }
            }
            writeln!(stream.text, "E 0 {KEY_SPACE} 0 0").unwrap();
            continue;
        }

        stream.type_text(&word);
        if rng.chance(40) {
            // the app asks for one more Backspace when it works around autocomplete
            stream.line("B 1");
        }
        if rng.chance(6) {
            for _ in 0..1 + rng.below(4) {
                stream.key(KEY_DELETE, 0, false);
            }
            if rng.chance(60) {
                stream.type_text(rng.pick(&["a", "s", "n", "ng", "w", "oo", "e", "j"]));
            }
        }
        if rng.chance(3) {
            stream.key(KEY_ESC, 0, false);
        }
        if rng.chance(1) {
            stream.line("M");
        }
        if rng.chance(1) {
            stream.key(*rng.pick(&[KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN, KEY_TAB]), 0, false);
        }
        stream.type_text(rng.pick(&SEPARATORS));
        if rng.chance(4) {
            // back into the word just typed
            for _ in 0..1 + rng.below(3) {
                stream.key(KEY_DELETE, 0, false);
            }
        }
    }
    stream.text
}

const FUZZ_LETTERS: &[u8] = b"aaaeeeooouuuiiiywwddsfrxjzbcghklmnpqtv";
const FUZZ_SYMBOLS: &[u16] = &[
    KEY_LEFT_BRACKET,
    KEY_RIGHT_BRACKET,
    KEY_COMMA,
    KEY_DOT,
    KEY_SLASH,
    KEY_SEMICOLON,
    KEY_QUOTE,
    KEY_BACK_SLASH,
    KEY_MINUS,
    KEY_EQUALS,
    KEY_BACKQUOTE,
];
const FUZZ_BREAKS: &[u16] = &[KEY_ENTER, KEY_RETURN, KEY_TAB, KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN];
const FUZZ_DIGITS: &[u16] = &[KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9, KEY_0];

/// Keys nobody would type on purpose.
fn fuzz() -> String {
    let mut rng = Rng(0x5EED_0002);
    let mut stream = Stream::new();
    stream.default_options();
    stream.add_macros();
    let mut long_word_left = 0;

    for step in 0..2_000_000 {
        if step % 150 == 149 {
            stream.random_option(&mut rng);
        }
        if rng.below(2000) == 0 {
            long_word_left = 30 + rng.below(60);
        }
        let caps = match rng.below(20) {
            0 | 1 => 1,
            2 => 2,
            _ => 0,
        };
        if long_word_left > 0 {
            long_word_left -= 1;
            let letter = *rng.pick(FUZZ_LETTERS);
            stream.key(character_to_key(letter as u32).unwrap() as u16, caps, false);
            continue;
        }
        match rng.below(1000) {
            0..640 => {
                let letter = *rng.pick(FUZZ_LETTERS);
                stream.key(character_to_key(letter as u32).unwrap() as u16, caps, false);
            }
            640..690 => stream.line("B 1"),
            690..695 => stream.line("B 0"),
            695..698 => stream.line("B 2"),
            698..700 => stream.line("U"),
            700..780 => stream.key(KEY_SPACE, caps, false),
            780..840 => stream.key(KEY_DELETE, 0, false),
            840..890 => stream.key(*rng.pick(FUZZ_DIGITS), caps, false),
            890..940 => stream.key(*rng.pick(FUZZ_SYMBOLS), caps, false),
            940..960 => stream.key(KEY_ESC, 0, false),
            960..972 => stream.key(*rng.pick(FUZZ_BREAKS), 0, false),
            972..980 => stream.line("M"),
            980..988 => stream.key(rng.below(128) as u16, caps, false),
            988..993 => stream.key(rng.below(128) as u16, caps, true),
            993 => stream.line("T"),
            994 => stream.line(if rng.chance(50) { "F 1" } else { "F 0" }),
            995 => stream.line("N"),
            996 => stream.line("S"),
            997 => stream.line(if rng.chance(50) { "Y 1" } else { "Y 0" }),
            998 => writeln!(
                stream.text,
                "E {} {} {caps} {}",
                rng.below(2),
                rng.below(128),
                rng.below(2)
            )
            .unwrap(),
            _ => stream.line("L"),
        }
    }
    stream.text
}

/// Words of both languages typed in both modes with the automatic language switch on.
fn switch(english_words: &str, syllables: &str) -> String {
    let mut rng = Rng(0x5EED_0004);
    let mut stream = Stream::new();
    stream.default_options();
    stream.option(OPTION_RESTORE_ENGLISH_WORD, 1);
    stream.option(OPTION_AUTO_SWITCH_LANGUAGE, 1);
    stream.add_macros();
    let english_words = words(english_words);
    let syllables = words(syllables);
    let mut command = "K";

    for token in 0..100_000 {
        if token % 40 == 39 {
            stream.random_option(&mut rng);
            stream.option(OPTION_RESTORE_ENGLISH_WORD, 1);
        }
        if rng.chance(25) {
            command = if command == "K" { "Q" } else { "K" };
            if rng.chance(30) {
                stream.line("J");
                stream.line("N");
            }
        }
        let mut keys: Vec<(u16, u8)> = Vec::new();
        let mut add_text = |text: &str, caps_lock: bool| {
            for character in text.chars() {
                let key = character_to_key(character as u32).unwrap();
                let caps = if caps_lock { 2 } else { (key & CAPS_MASK != 0) as u8 };
                keys.push((key as u16, caps));
            }
        };
        match rng.below(100) {
            0..50 => add_text(
                &syllable_keys(rng.pick(&syllables), false, rng.chance(15)),
                rng.chance(4),
            ),
            50..96 => add_text(rng.pick(&english_words), rng.chance(4)),
            // longer than the typing buffer
            _ => add_text(&"as".repeat(10 + rng.below(40)), false),
        }
        add_text(
            rng.pick(&[" ", " ", " ", " ", " ", ", ", ". ", "? ", "!", "-", "/", "\"", " ("]),
            false,
        );
        if rng.chance(15) {
            keys.extend(vec![(KEY_DELETE, 0); 1 + rng.below(4)]);
        }
        if rng.chance(4) {
            keys.push((*rng.pick(FUZZ_BREAKS), 0));
        }
        for (key, caps) in keys {
            writeln!(stream.text, "{command} {key} {caps} {}", (rng.below(300) == 0) as u8).unwrap();
        }
        if rng.chance(2) {
            stream.line("M");
        }
    }
    stream.text
}

const SAMPLE_TEXTS: [&str; 9] = [
    "Tiếng Việt có dấu: ắ ằ ẳ ẵ ặ, ấ ầ ẩ ẫ ậ, đường về nhà. Ưu điểm? KHÔNG! được rồi\nxuống dòng mới",
    "CHỮ HOA TOÀN BỘ: ĐẶNG THỊ ỦY, NGUYỄN QUỐC HƯƠNG, ỨNG DỤNG, ƯỚC LƯỢNG",
    "hello world. this is english! mixed với tiếng việt? yes",
    "à á ả ã ạ ă â è é ẻ ẽ ẹ ê ì í ỉ ĩ ị ò ó ỏ õ ọ ô ơ ù ú ủ ũ ụ ư ỳ ý ỷ ỹ ỵ đ",
    "À Á Ả Ã Ạ Ă Â È É Ẻ Ẽ Ẹ Ê Ì Í Ỉ Ĩ Ị Ò Ó Ỏ Õ Ọ Ô Ơ Ù Ú Ủ Ũ Ụ Ư Ỳ Ý Ỷ Ỹ Ỵ Đ",
    "ềnh ễnh ểnh ệnh ống ồng ổng ỗng ộng ớt ờt ởt ỡt ợt ứt ừt ửt ữt ựt",
    "số 123, ký tự khác: ñ ö ß д 中 😀 €. Tab\there",
    "a",
    "",
];

fn saved_macros(macros: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut data = (macros.len() as u16).to_le_bytes().to_vec();
    for (text, content) in macros {
        data.push(text.len() as u8);
        data.extend_from_slice(text);
        data.extend_from_slice(&(content.len() as u16).to_le_bytes());
        data.extend_from_slice(content);
    }
    data
}

/// Everything the app calls outside the typing path.
fn api() -> String {
    let mut rng = Rng(0x5EED_0003);
    let mut stream = Stream::new();
    stream.default_options();

    // convert tool: from Unicode to every table and back, in every case mode
    for text in SAMPLE_TEXTS {
        for to_code in 0..5u8 {
            for flags in 0..32 {
                let flag = |bit: usize| (flags >> bit) & 1;
                writeln!(
                    stream.text,
                    "V 0 {to_code} {} {} {} {} {}",
                    flag(0),
                    flag(1),
                    flag(2),
                    flag(3),
                    flag(4)
                )
                .unwrap();
                writeln!(stream.text, "X {}", hex(text.as_bytes())).unwrap();
            }
            let in_table = ConvertOptions {
                from_code: 0,
                to_code,
                ..Default::default()
            }
            .convert(text.as_bytes());
            for back_to in 0..5u8 {
                for flags in [0, 1, 2, 4, 8, 16] {
                    let flag = |bit: usize| (flags >> bit) & 1;
                    writeln!(
                        stream.text,
                        "V {to_code} {back_to} {} {} {} {} {}",
                        flag(0),
                        flag(1),
                        flag(2),
                        flag(3),
                        flag(4)
                    )
                    .unwrap();
                    writeln!(stream.text, "X {}", hex(&in_table)).unwrap();
                }
            }
        }
    }

    // macros in every code table
    for code_table in 0..5 {
        stream.option(OPTION_CODE_TABLE, code_table);
        stream.add_macros();
        stream.line("G");
        stream.line("P");
        for (text, _) in MACROS {
            writeln!(stream.text, "H {}", hex(text.as_bytes())).unwrap();
        }
        writeln!(stream.text, "H {}", hex(b"missing")).unwrap();
        writeln!(stream.text, "A {} {}", hex(b"ko"), hex("khong co dau".as_bytes())).unwrap();
        writeln!(stream.text, "D {}", hex(b"btw")).unwrap();
        writeln!(stream.text, "D {}", hex(b"btw")).unwrap();
        stream.line("G");

        let saved = saved_macros(&[
            (b"ko", "không".as_bytes()),
            (b"ko", "trùng tên".as_bytes()),
            ("đc".as_bytes(), "địa chỉ".as_bytes()),
            (b"", b"empty shortcut"),
            (b"long", "nội dung dài ".repeat(40).as_bytes()),
        ]);
        writeln!(stream.text, "I {}", hex(&saved)).unwrap();
        stream.line("G");
        writeln!(stream.text, "I {}", hex(&[])).unwrap();
        stream.line("G");
        writeln!(stream.text, "I {}", hex(&[0])).unwrap();
        stream.line("G");

        let file = ";header\nko:không\n:):mặt cười\nbtw:by the way: really\r\nko:bị bỏ qua\nno colon here\n:\n:chỉ có nội dung\nlast:không có xuống dòng";
        for append in [1, 0] {
            writeln!(stream.text, "R {append} {}", hex(file.as_bytes())).unwrap();
            stream.line("G");
            stream.line("P");
        }
        writeln!(stream.text, "R 1 {}", hex(b"")).unwrap();
        writeln!(stream.text, "R 0 {}", hex(b";only a header\n")).unwrap();
        stream.line("G");

        // macros used while typing, with and without auto caps
        stream.add_macros();
        stream.option(OPTION_USE_MACRO, 1);
        for auto_caps in 0..2 {
            stream.option(8, auto_caps);
            for expander in ["Y 0", "Y 1"] {
                stream.line(expander);
                for keys in MACRO_KEYS {
                    for separator in [" ", ", ", ".", "\n"] {
                        stream.type_text(keys);
                        stream.type_text(separator);
                        // the app takes the clipboard mark off the end of the text
                        stream.line("U");
                    }
                }
            }
        }
        stream.line("M");
    }

    // per-app language
    let apps: Vec<String> = (0..40).map(|app| format!("com.example.app{}", app % 25)).collect();
    stream.line("WD");
    for _ in 0..400 {
        let app = hex(rng.pick(&apps).as_bytes());
        match rng.below(10) {
            0..6 => writeln!(stream.text, "WG {app} {}", rng.below(10)).unwrap(),
            6..9 => writeln!(stream.text, "WS {app} {}", rng.below(10)).unwrap(),
            _ => stream.line("WD"),
        }
    }
    writeln!(stream.text, "WG - 1").unwrap();
    stream.line("WD");
    let saved_apps = [&[2u8, 0][..], &[3], b"abc", &[1], &[1], b"z", &[0xFF]].concat();
    writeln!(stream.text, "WI {}", hex(&saved_apps)).unwrap();
    writeln!(stream.text, "WG {} 5", hex(b"abc")).unwrap();
    writeln!(stream.text, "WG {} 5", hex(b"z")).unwrap();
    writeln!(stream.text, "WG {} 5", hex(b"new")).unwrap();
    stream.line("WD");
    writeln!(stream.text, "WI {}", hex(&[])).unwrap();
    stream.line("WD");

    // bytes that are not UTF-8, as a file saved in another encoding has them
    stream.option(OPTION_CODE_TABLE, 0);
    let not_utf8: [&[u8]; 4] = [b"caf\xE9", b"\xFFko", b"vi\xE1\xBB", b"\xC0\x80"];
    for bytes in not_utf8 {
        for (text, content) in [(bytes, &b"content"[..]), (b"name", bytes)] {
            writeln!(stream.text, "I {}", hex(&[])).unwrap();
            writeln!(stream.text, "A {} {}", hex(text), hex(content)).unwrap();
            stream.line("G");
            writeln!(stream.text, "I {}", hex(&saved_macros(&[(text, content)]))).unwrap();
            stream.line("G");
            let file = [b";header\n", text, b":", content, b"\nok:fine\n"].concat();
            writeln!(stream.text, "R 0 {}", hex(&file)).unwrap();
            stream.line("G");
        }
        writeln!(stream.text, "I {}", hex(&[])).unwrap();
        stream.line("V 0 0 0 0 0 0 0");
        writeln!(stream.text, "X {}", hex(bytes)).unwrap();
        stream.line("V 1 0 1 0 0 0 0");
        writeln!(stream.text, "X {}", hex(bytes)).unwrap();
    }
    stream.text
}

/// `english_words` and `syllables` are the app's two word lists.
pub fn build(name: &str, english_words: &str, syllables: &str) -> String {
    match name {
        "english" => english(english_words),
        "vietnamese" => vietnamese(syllables),
        "sentences" => sentences(english_words, syllables),
        "fuzz" => fuzz(),
        "switch" => switch(english_words, syllables),
        "api" => api(),
        _ => panic!("unknown stream {name}"),
    }
}
