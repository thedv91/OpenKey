//! Virtual key codes of the macOS keyboard, and the flag bits the engine stores next to them.

pub const KEY_ESC: u16 = 53;
pub const KEY_DELETE: u16 = 51;
pub const KEY_TAB: u16 = 48;
pub const KEY_ENTER: u16 = 76;
pub const KEY_RETURN: u16 = 36;
pub const KEY_SPACE: u16 = 49;
pub const KEY_LEFT: u16 = 123;
pub const KEY_RIGHT: u16 = 124;
pub const KEY_DOWN: u16 = 125;
pub const KEY_UP: u16 = 126;
pub const KEY_EMPTY: u16 = 256;
pub const KEY_A: u16 = 0;
pub const KEY_B: u16 = 11;
pub const KEY_C: u16 = 8;
pub const KEY_D: u16 = 2;
pub const KEY_E: u16 = 14;
pub const KEY_F: u16 = 3;
pub const KEY_G: u16 = 5;
pub const KEY_H: u16 = 4;
pub const KEY_I: u16 = 34;
pub const KEY_J: u16 = 38;
pub const KEY_K: u16 = 40;
pub const KEY_L: u16 = 37;
pub const KEY_M: u16 = 46;
pub const KEY_N: u16 = 45;
pub const KEY_O: u16 = 31;
pub const KEY_P: u16 = 35;
pub const KEY_Q: u16 = 12;
pub const KEY_R: u16 = 15;
pub const KEY_S: u16 = 1;
pub const KEY_T: u16 = 17;
pub const KEY_U: u16 = 32;
pub const KEY_V: u16 = 9;
pub const KEY_W: u16 = 13;
pub const KEY_X: u16 = 7;
pub const KEY_Y: u16 = 16;
pub const KEY_Z: u16 = 6;
pub const KEY_1: u16 = 18;
pub const KEY_2: u16 = 19;
pub const KEY_3: u16 = 20;
pub const KEY_4: u16 = 21;
pub const KEY_5: u16 = 23;
pub const KEY_6: u16 = 22;
pub const KEY_7: u16 = 26;
pub const KEY_8: u16 = 28;
pub const KEY_9: u16 = 25;
pub const KEY_0: u16 = 29;
pub const KEY_LEFT_BRACKET: u16 = 33;
pub const KEY_RIGHT_BRACKET: u16 = 30;
pub const KEY_DOT: u16 = 47;
pub const KEY_BACKQUOTE: u16 = 50;
pub const KEY_MINUS: u16 = 27;
pub const KEY_EQUALS: u16 = 24;
pub const KEY_BACK_SLASH: u16 = 42;
pub const KEY_SEMICOLON: u16 = 41;
pub const KEY_QUOTE: u16 = 39;
pub const KEY_COMMA: u16 = 43;
pub const KEY_SLASH: u16 = 44;

pub const CAPS_MASK: u32 = 0x10000;
/// The letter has a hat (â, ê, ô) or is đ.
pub const TONE_MASK: u32 = 0x20000;
/// The letter has a horn or a breve (ư, ơ, ă).
pub const TONEW_MASK: u32 = 0x40000;

pub const MARK1_MASK: u32 = 0x80000; // sắc: á
pub const MARK2_MASK: u32 = 0x100000; // huyền: à
pub const MARK3_MASK: u32 = 0x200000; // hỏi: ả
pub const MARK4_MASK: u32 = 0x400000; // ngã: ã
pub const MARK5_MASK: u32 = 0x800000; // nặng: ạ
pub const MARK_MASK: u32 = 0xF80000;

pub const CHAR_MASK: u32 = 0xFFFF;

/// The character was typed by a single key: w for ư, [ for ơ, ] for ư.
pub const STANDALONE_MASK: u32 = 0x1000000;
/// The low 16 bits are a character of the current code table, not a key code.
pub const CHAR_CODE_MASK: u32 = 0x2000000;
/// The low 16 bits are a UTF-16 code unit to send as it is.
pub const PURE_CHARACTER_MASK: u32 = 0x80000000;

/// In a spelling table: this end consonant is a quick consonant (g for ng, h for nh, k for ch).
pub const END_CONSONANT_MASK: u16 = 0x4000;
/// In a spelling table: this consonant is only allowed with "allow Z, F, W, J".
pub const CONSONANT_ALLOW_MASK: u16 = 0x8000;

pub fn is_consonant(key: u16) -> bool {
    !matches!(key, KEY_A | KEY_E | KEY_U | KEY_Y | KEY_I | KEY_O)
}

pub fn is_number_key(key: u16) -> bool {
    matches!(
        key,
        KEY_1 | KEY_2 | KEY_3 | KEY_4 | KEY_5 | KEY_6 | KEY_7 | KEY_8 | KEY_9 | KEY_0
    )
}

/// A set of keys: one bit for each key code.
pub const fn key_set(keys: &[u16]) -> u128 {
    let mut set = 0;
    let mut position = 0;
    while position < keys.len() {
        assert!(keys[position] < 128);
        set |= 1 << keys[position];
        position += 1;
    }
    set
}

pub fn is_in_key_set(set: u128, key: u16) -> bool {
    key < 128 && set >> key & 1 != 0
}
