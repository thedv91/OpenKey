//! The data the engine consults: which letters may follow which, and how a key with a tone
//! or a mark is written in each code table.
//!
//! Entries of a keyed table are sorted by key, and the engine depends on that order
//! where it scans a whole table: the first match wins.

use crate::keys::*;

pub static VOWEL: &[(u16, &[&[u16]])] = &[
    (
        KEY_A,
        &[
            &[KEY_A, KEY_N, KEY_G],
            &[KEY_A, KEY_G | END_CONSONANT_MASK],
            &[KEY_A, KEY_N],
            &[KEY_A, KEY_M],
            &[KEY_A, KEY_U],
            &[KEY_A, KEY_Y],
            &[KEY_A, KEY_T],
            &[KEY_A, KEY_P],
            &[KEY_A],
            &[KEY_A, KEY_C],
        ],
    ),
    (
        KEY_W,
        &[
            &[KEY_O, KEY_N],
            &[KEY_U, KEY_O, KEY_N, KEY_G],
            &[KEY_U, KEY_O, KEY_G | END_CONSONANT_MASK],
            &[KEY_U, KEY_O, KEY_N],
            &[KEY_U, KEY_O, KEY_I],
            &[KEY_U, KEY_O, KEY_C],
            &[KEY_O, KEY_I],
            &[KEY_O, KEY_P],
            &[KEY_O, KEY_M],
            &[KEY_O, KEY_A],
            &[KEY_O, KEY_T],
            &[KEY_U, KEY_N, KEY_G],
            &[KEY_U, KEY_G | END_CONSONANT_MASK],
            &[KEY_A, KEY_N, KEY_G],
            &[KEY_A, KEY_G | END_CONSONANT_MASK],
            &[KEY_U, KEY_N],
            &[KEY_U, KEY_M],
            &[KEY_U, KEY_C],
            &[KEY_U, KEY_A],
            &[KEY_U, KEY_I],
            &[KEY_U, KEY_T],
            &[KEY_U],
            &[KEY_A, KEY_P],
            &[KEY_A, KEY_T],
            &[KEY_A, KEY_M],
            &[KEY_A, KEY_N],
            &[KEY_A],
            &[KEY_A, KEY_C],
            &[KEY_A, KEY_C, KEY_H],
            &[KEY_A, KEY_K | END_CONSONANT_MASK],
            &[KEY_O],
            &[KEY_U, KEY_U],
        ],
    ),
    (
        KEY_E,
        &[
            &[KEY_E, KEY_N, KEY_H],
            &[KEY_E, KEY_H | END_CONSONANT_MASK],
            &[KEY_E, KEY_N, KEY_G],
            &[KEY_E, KEY_G | END_CONSONANT_MASK],
            &[KEY_E, KEY_C, KEY_H],
            &[KEY_E, KEY_K | END_CONSONANT_MASK],
            &[KEY_E, KEY_C],
            &[KEY_E, KEY_T],
            &[KEY_E, KEY_Y],
            &[KEY_E, KEY_U],
            &[KEY_E, KEY_P],
            &[KEY_E, KEY_C],
            &[KEY_E, KEY_N],
            &[KEY_E, KEY_M],
            &[KEY_E],
        ],
    ),
    (
        KEY_O,
        &[
            &[KEY_O, KEY_N, KEY_G],
            &[KEY_O, KEY_G | END_CONSONANT_MASK],
            &[KEY_O, KEY_N],
            &[KEY_O, KEY_M],
            &[KEY_O, KEY_I],
            &[KEY_O, KEY_C],
            &[KEY_O, KEY_T],
            &[KEY_O, KEY_P],
            &[KEY_O],
        ],
    ),
];

/// Vowel groups. The first element says whether an end consonant may follow (1) or not (0).
pub static VOWEL_COMBINE: &[(u16, &[&[u32]])] = &[
    (
        KEY_A,
        &[
            &[0, KEY_A as u32, KEY_I as u32],
            &[0, KEY_A as u32, KEY_O as u32],
            &[0, KEY_A as u32, KEY_U as u32],
            &[0, KEY_A as u32 | TONE_MASK, KEY_U as u32],
            &[0, KEY_A as u32, KEY_Y as u32],
            &[0, KEY_A as u32 | TONE_MASK, KEY_Y as u32],
        ],
    ),
    (
        KEY_E,
        &[
            &[0, KEY_E as u32, KEY_O as u32],
            &[0, KEY_E as u32 | TONE_MASK, KEY_U as u32],
        ],
    ),
    (
        KEY_Y,
        &[
            &[0, KEY_Y as u32, KEY_E as u32 | TONE_MASK, KEY_U as u32],
            &[1, KEY_Y as u32, KEY_E as u32 | TONE_MASK],
        ],
    ),
    (
        KEY_O,
        &[
            &[0, KEY_O as u32, KEY_A as u32, KEY_I as u32],
            &[0, KEY_O as u32, KEY_A as u32, KEY_O as u32],
            &[0, KEY_O as u32, KEY_A as u32, KEY_Y as u32],
            &[0, KEY_O as u32, KEY_E as u32, KEY_O as u32],
            &[1, KEY_O as u32, KEY_A as u32],
            &[1, KEY_O as u32, KEY_A as u32 | TONEW_MASK],
            &[1, KEY_O as u32, KEY_E as u32],
            &[0, KEY_O as u32, KEY_I as u32],
            &[0, KEY_O as u32 | TONE_MASK, KEY_I as u32],
            &[0, KEY_O as u32 | TONEW_MASK, KEY_I as u32],
            &[1, KEY_O as u32, KEY_O as u32],
            &[1, KEY_O as u32 | TONE_MASK, KEY_O as u32 | TONE_MASK],
        ],
    ),
    (
        KEY_U,
        &[
            &[0, KEY_U as u32, KEY_Y as u32, KEY_U as u32],
            &[1, KEY_U as u32, KEY_Y as u32, KEY_E as u32 | TONE_MASK],
            &[0, KEY_U as u32, KEY_Y as u32, KEY_A as u32],
            &[0, KEY_U as u32 | TONEW_MASK, KEY_O as u32 | TONEW_MASK, KEY_U as u32],
            &[0, KEY_U as u32 | TONEW_MASK, KEY_O as u32 | TONEW_MASK, KEY_I as u32],
            &[0, KEY_U as u32, KEY_O as u32 | TONE_MASK, KEY_I as u32],
            &[0, KEY_U as u32, KEY_A as u32 | TONE_MASK, KEY_Y as u32],
            &[1, KEY_U as u32, KEY_A as u32, KEY_O as u32],
            &[1, KEY_U as u32, KEY_A as u32],
            &[1, KEY_U as u32, KEY_A as u32 | TONEW_MASK],
            &[1, KEY_U as u32, KEY_A as u32 | TONE_MASK],
            &[0, KEY_U as u32 | TONEW_MASK, KEY_A as u32],
            &[1, KEY_U as u32, KEY_E as u32 | TONE_MASK],
            &[0, KEY_U as u32, KEY_I as u32],
            &[0, KEY_U as u32 | TONEW_MASK, KEY_I as u32],
            &[1, KEY_U as u32, KEY_O as u32],
            &[1, KEY_U as u32, KEY_O as u32 | TONE_MASK],
            &[0, KEY_U as u32, KEY_O as u32 | TONEW_MASK],
            &[1, KEY_U as u32 | TONEW_MASK, KEY_O as u32 | TONEW_MASK],
            &[0, KEY_U as u32 | TONEW_MASK, KEY_U as u32],
            &[1, KEY_U as u32, KEY_Y as u32],
        ],
    ),
    (
        KEY_I,
        &[
            &[1, KEY_I as u32, KEY_E as u32 | TONE_MASK, KEY_U as u32],
            &[0, KEY_I as u32, KEY_A as u32],
            &[1, KEY_I as u32, KEY_E as u32 | TONE_MASK],
            &[0, KEY_I as u32, KEY_U as u32],
        ],
    ),
];

pub static CONSONANT_D: &[&[u16]] = &[
    &[KEY_D, KEY_E, KEY_N, KEY_H],
    &[KEY_D, KEY_E, KEY_H | END_CONSONANT_MASK],
    &[KEY_D, KEY_E, KEY_N, KEY_G],
    &[KEY_D, KEY_E, KEY_G | END_CONSONANT_MASK],
    &[KEY_D, KEY_E, KEY_C, KEY_H],
    &[KEY_D, KEY_E, KEY_K | END_CONSONANT_MASK],
    &[KEY_D, KEY_E, KEY_N],
    &[KEY_D, KEY_E, KEY_C],
    &[KEY_D, KEY_E, KEY_M],
    &[KEY_D, KEY_E],
    &[KEY_D, KEY_E, KEY_T],
    &[KEY_D, KEY_E, KEY_U],
    &[KEY_D, KEY_E, KEY_O],
    &[KEY_D, KEY_E, KEY_P],
    &[KEY_D, KEY_U, KEY_N, KEY_G],
    &[KEY_D, KEY_U, KEY_G | END_CONSONANT_MASK],
    &[KEY_D, KEY_U, KEY_N],
    &[KEY_D, KEY_U, KEY_M],
    &[KEY_D, KEY_U, KEY_C],
    &[KEY_D, KEY_U, KEY_O],
    &[KEY_D, KEY_U, KEY_A],
    &[KEY_D, KEY_U, KEY_O, KEY_I],
    &[KEY_D, KEY_U, KEY_O, KEY_C],
    &[KEY_D, KEY_U, KEY_O, KEY_N],
    &[KEY_D, KEY_U, KEY_O, KEY_N, KEY_G],
    &[KEY_D, KEY_U, KEY_O, KEY_G | END_CONSONANT_MASK],
    &[KEY_D, KEY_U],
    &[KEY_D, KEY_U, KEY_P],
    &[KEY_D, KEY_U, KEY_T],
    &[KEY_D, KEY_U, KEY_I],
    &[KEY_D, KEY_I, KEY_C, KEY_H],
    &[KEY_D, KEY_I, KEY_K | END_CONSONANT_MASK],
    &[KEY_D, KEY_I, KEY_C],
    &[KEY_D, KEY_I, KEY_N, KEY_H],
    &[KEY_D, KEY_I, KEY_H | END_CONSONANT_MASK],
    &[KEY_D, KEY_I, KEY_N],
    &[KEY_D, KEY_I],
    &[KEY_D, KEY_I, KEY_A],
    &[KEY_D, KEY_I, KEY_E],
    &[KEY_D, KEY_I, KEY_E, KEY_C],
    &[KEY_D, KEY_I, KEY_E, KEY_U],
    &[KEY_D, KEY_I, KEY_E, KEY_N],
    &[KEY_D, KEY_I, KEY_E, KEY_M],
    &[KEY_D, KEY_I, KEY_E, KEY_P],
    &[KEY_D, KEY_I, KEY_T],
    &[KEY_D, KEY_O],
    &[KEY_D, KEY_O, KEY_A],
    &[KEY_D, KEY_O, KEY_A, KEY_N],
    &[KEY_D, KEY_O, KEY_A, KEY_N, KEY_G],
    &[KEY_D, KEY_O, KEY_A, KEY_G | END_CONSONANT_MASK],
    &[KEY_D, KEY_O, KEY_A, KEY_N, KEY_H],
    &[KEY_D, KEY_O, KEY_A, KEY_H | END_CONSONANT_MASK],
    &[KEY_D, KEY_O, KEY_A, KEY_M],
    &[KEY_D, KEY_O, KEY_E],
    &[KEY_D, KEY_O, KEY_I],
    &[KEY_D, KEY_O, KEY_P],
    &[KEY_D, KEY_O, KEY_C],
    &[KEY_D, KEY_O, KEY_N],
    &[KEY_D, KEY_O, KEY_N, KEY_G],
    &[KEY_D, KEY_O, KEY_G | END_CONSONANT_MASK],
    &[KEY_D, KEY_O, KEY_M],
    &[KEY_D, KEY_O, KEY_T],
    &[KEY_D, KEY_A],
    &[KEY_D, KEY_A, KEY_T],
    &[KEY_D, KEY_A, KEY_Y],
    &[KEY_D, KEY_A, KEY_U],
    &[KEY_D, KEY_A, KEY_I],
    &[KEY_D, KEY_A, KEY_O],
    &[KEY_D, KEY_A, KEY_P],
    &[KEY_D, KEY_A, KEY_C],
    &[KEY_D, KEY_A, KEY_C, KEY_H],
    &[KEY_D, KEY_A, KEY_K | END_CONSONANT_MASK],
    &[KEY_D, KEY_A, KEY_N],
    &[KEY_D, KEY_A, KEY_N, KEY_H],
    &[KEY_D, KEY_A, KEY_H | END_CONSONANT_MASK],
    &[KEY_D, KEY_A, KEY_N, KEY_G],
    &[KEY_D, KEY_A, KEY_G | END_CONSONANT_MASK],
    &[KEY_D, KEY_A, KEY_M],
    &[KEY_D],
];

pub static VOWEL_FOR_MARK: &[(u16, &[&[u16]])] = &[
    (
        KEY_A,
        &[
            &[KEY_A, KEY_N, KEY_G],
            &[KEY_A, KEY_G | END_CONSONANT_MASK],
            &[KEY_A, KEY_N],
            &[KEY_A, KEY_N, KEY_H],
            &[KEY_A, KEY_H | END_CONSONANT_MASK],
            &[KEY_A, KEY_M],
            &[KEY_A, KEY_U],
            &[KEY_A, KEY_Y],
            &[KEY_A, KEY_T],
            &[KEY_A, KEY_P],
            &[KEY_A],
            &[KEY_A, KEY_C],
            &[KEY_A, KEY_I],
            &[KEY_A, KEY_O],
            &[KEY_A, KEY_C, KEY_H],
            &[KEY_A, KEY_K | END_CONSONANT_MASK],
        ],
    ),
    (
        KEY_E,
        &[
            &[KEY_E, KEY_N, KEY_H],
            &[KEY_E, KEY_H | END_CONSONANT_MASK],
            &[KEY_E, KEY_N, KEY_G],
            &[KEY_E, KEY_G | END_CONSONANT_MASK],
            &[KEY_E, KEY_C, KEY_H],
            &[KEY_E, KEY_K | END_CONSONANT_MASK],
            &[KEY_E, KEY_C],
            &[KEY_E, KEY_T],
            &[KEY_E, KEY_Y],
            &[KEY_E, KEY_U],
            &[KEY_E, KEY_P],
            &[KEY_E, KEY_C],
            &[KEY_E, KEY_N],
            &[KEY_E, KEY_M],
            &[KEY_E],
        ],
    ),
    (KEY_Y, &[&[KEY_Y]]),
    (
        KEY_O,
        &[
            &[KEY_O, KEY_O, KEY_N, KEY_G],
            &[KEY_O, KEY_O, KEY_G | END_CONSONANT_MASK],
            &[KEY_O, KEY_N, KEY_G],
            &[KEY_O, KEY_G | END_CONSONANT_MASK],
            &[KEY_O, KEY_O, KEY_N],
            &[KEY_O, KEY_O, KEY_C],
            &[KEY_O, KEY_O],
            &[KEY_O, KEY_N],
            &[KEY_O, KEY_M],
            &[KEY_O, KEY_I],
            &[KEY_O, KEY_C],
            &[KEY_O, KEY_T],
            &[KEY_O, KEY_P],
            &[KEY_O],
        ],
    ),
    (
        KEY_U,
        &[
            &[KEY_U, KEY_N, KEY_G],
            &[KEY_U, KEY_G | END_CONSONANT_MASK],
            &[KEY_U, KEY_I],
            &[KEY_U, KEY_O],
            &[KEY_U, KEY_Y],
            &[KEY_U, KEY_Y, KEY_N],
            &[KEY_U, KEY_Y, KEY_T],
            &[KEY_U, KEY_Y, KEY_P],
            &[KEY_U, KEY_Y, KEY_C, KEY_H],
            &[KEY_U, KEY_Y, KEY_K | END_CONSONANT_MASK],
            &[KEY_U, KEY_Y, KEY_N, KEY_H],
            &[KEY_U, KEY_Y, KEY_H | END_CONSONANT_MASK],
            &[KEY_U, KEY_T],
            &[KEY_U, KEY_U],
            &[KEY_U, KEY_A],
            &[KEY_U, KEY_I],
            &[KEY_U, KEY_C],
            &[KEY_U, KEY_N],
            &[KEY_U, KEY_M],
            &[KEY_U, KEY_P],
            &[KEY_U],
        ],
    ),
    (
        KEY_I,
        &[
            &[KEY_I, KEY_N, KEY_H],
            &[KEY_I, KEY_H | END_CONSONANT_MASK],
            &[KEY_I, KEY_C, KEY_H],
            &[KEY_I, KEY_K | END_CONSONANT_MASK],
            &[KEY_I, KEY_N],
            &[KEY_I, KEY_T],
            &[KEY_I, KEY_U],
            &[KEY_I, KEY_U, KEY_P],
            &[KEY_I, KEY_N],
            &[KEY_I, KEY_M],
            &[KEY_I, KEY_P],
            &[KEY_I, KEY_A],
            &[KEY_I, KEY_C],
            &[KEY_I],
        ],
    ),
];

pub static CONSONANT_TABLE: &[&[u16]] = &[
    &[KEY_N, KEY_G, KEY_H],
    &[KEY_P, KEY_H],
    &[KEY_T, KEY_H],
    &[KEY_T, KEY_R],
    &[KEY_G, KEY_I],
    &[KEY_C, KEY_H],
    &[KEY_N, KEY_H],
    &[KEY_N, KEY_G],
    &[KEY_K, KEY_H],
    &[KEY_G, KEY_H],
    &[KEY_G],
    &[KEY_C],
    &[KEY_Q],
    &[KEY_K],
    &[KEY_T],
    &[KEY_R],
    &[KEY_H],
    &[KEY_B],
    &[KEY_M],
    &[KEY_V],
    &[KEY_N],
    &[KEY_L],
    &[KEY_X],
    &[KEY_P],
    &[KEY_S],
    &[KEY_D],
    &[KEY_F | CONSONANT_ALLOW_MASK],
    &[KEY_W | CONSONANT_ALLOW_MASK],
    &[KEY_Z | CONSONANT_ALLOW_MASK],
    &[KEY_J | CONSONANT_ALLOW_MASK],
    &[KEY_F | END_CONSONANT_MASK],
    &[KEY_W | END_CONSONANT_MASK],
    &[KEY_J | END_CONSONANT_MASK],
];

pub static END_CONSONANT_TABLE: &[&[u16]] = &[
    &[KEY_T],
    &[KEY_P],
    &[KEY_C],
    &[KEY_N],
    &[KEY_M],
    &[KEY_G | END_CONSONANT_MASK],
    &[KEY_K | END_CONSONANT_MASK],
    &[KEY_H | END_CONSONANT_MASK],
    &[KEY_C, KEY_H],
    &[KEY_N, KEY_H],
    &[KEY_N, KEY_G],
];

pub static STANDALONE_W_BAD: &[u16] = &[KEY_W, KEY_E, KEY_Y, KEY_F, KEY_J, KEY_K, KEY_Z];

pub static DOUBLE_W_ALLOWED: &[&[u16]] = &[
    &[KEY_T, KEY_R],
    &[KEY_T, KEY_H],
    &[KEY_C, KEY_H],
    &[KEY_N, KEY_H],
    &[KEY_N, KEY_G],
    &[KEY_K, KEY_H],
    &[KEY_G, KEY_I],
    &[KEY_P, KEY_H],
    &[KEY_G, KEY_H],
];

pub static QUICK_START_CONSONANT: &[(u16, &[u16])] = &[
    (KEY_F, &[KEY_P, KEY_H]),
    (KEY_W, &[KEY_Q, KEY_U]),
    (KEY_J, &[KEY_G, KEY_I]),
];

pub static QUICK_END_CONSONANT: &[(u16, &[u16])] = &[
    (KEY_H, &[KEY_N, KEY_H]),
    (KEY_G, &[KEY_N, KEY_G]),
    (KEY_K, &[KEY_C, KEY_H]),
];

/// One table per code table, in the order of the `vCodeTable` setting.
/// Each key lists its characters as capital then small, for every tone and mark.
#[rustfmt::skip]
pub static CODE_TABLE: [&[(u32, &[u16])]; 5] = [
    // Unicode
    &[
        (KEY_A as u32, &[0x00C2, 0x00E2, 0x0102, 0x0103, 0x00C1, 0x00E1, 0x00C0, 0x00E0, 0x1EA2, 0x1EA3, 0x00C3, 0x00E3, 0x1EA0, 0x1EA1]),
        (KEY_D as u32, &[0x0110, 0x0111]),
        (KEY_E as u32, &[0x00CA, 0x00EA, 0x0000, 0x0000, 0x00C9, 0x00E9, 0x00C8, 0x00E8, 0x1EBA, 0x1EBB, 0x1EBC, 0x1EBD, 0x1EB8, 0x1EB9]),
        (KEY_Y as u32, &[0x00DD, 0x00FD, 0x1EF2, 0x1EF3, 0x1EF6, 0x1EF7, 0x1EF8, 0x1EF9, 0x1EF4, 0x1EF5]),
        (KEY_O as u32, &[0x00D4, 0x00F4, 0x01A0, 0x01A1, 0x00D3, 0x00F3, 0x00D2, 0x00F2, 0x1ECE, 0x1ECF, 0x00D5, 0x00F5, 0x1ECC, 0x1ECD]),
        (KEY_U as u32, &[0x0000, 0x0000, 0x01AF, 0x01B0, 0x00DA, 0x00FA, 0x00D9, 0x00F9, 0x1EE6, 0x1EE7, 0x0168, 0x0169, 0x1EE4, 0x1EE5]),
        (KEY_I as u32, &[0x00CD, 0x00ED, 0x00CC, 0x00EC, 0x1EC8, 0x1EC9, 0x0128, 0x0129, 0x1ECA, 0x1ECB]),
        (KEY_A as u32 | TONE_MASK, &[0x1EA4, 0x1EA5, 0x1EA6, 0x1EA7, 0x1EA8, 0x1EA9, 0x1EAA, 0x1EAB, 0x1EAC, 0x1EAD]),
        (KEY_E as u32 | TONE_MASK, &[0x1EBE, 0x1EBF, 0x1EC0, 0x1EC1, 0x1EC2, 0x1EC3, 0x1EC4, 0x1EC5, 0x1EC6, 0x1EC7]),
        (KEY_O as u32 | TONE_MASK, &[0x1ED0, 0x1ED1, 0x1ED2, 0x1ED3, 0x1ED4, 0x1ED5, 0x1ED6, 0x1ED7, 0x1ED8, 0x1ED9]),
        (KEY_A as u32 | TONEW_MASK, &[0x1EAE, 0x1EAF, 0x1EB0, 0x1EB1, 0x1EB2, 0x1EB3, 0x1EB4, 0x1EB5, 0x1EB6, 0x1EB7]),
        (KEY_O as u32 | TONEW_MASK, &[0x1EDA, 0x1EDB, 0x1EDC, 0x1EDD, 0x1EDE, 0x1EDF, 0x1EE0, 0x1EE1, 0x1EE2, 0x1EE3]),
        (KEY_U as u32 | TONEW_MASK, &[0x1EE8, 0x1EE9, 0x1EEA, 0x1EEB, 0x1EEC, 0x1EED, 0x1EEE, 0x1EEF, 0x1EF0, 0x1EF1]),
    ],
    // TCVN3 (ABC)
    &[
        (KEY_A as u32, &[0x00A2, 0x00A9, 0x00A1, 0x00A8, 0x00B8, 0x00B8, 0x00B5, 0x00B5, 0x00B6, 0x00B6, 0x00B7, 0x00B7, 0x00B9, 0x00B9]),
        (KEY_D as u32, &[0x00A7, 0x00AE]),
        (KEY_E as u32, &[0x00A3, 0x00AA, 0x0000, 0x0000, 0x00D0, 0x00D0, 0x00CC, 0x00CC, 0x00CE, 0x00CE, 0x00CF, 0x00CF, 0x00D1, 0x00D1]),
        (KEY_Y as u32, &[0x00FD, 0x00FD, 0x00FA, 0x00FA, 0x00FB, 0x00FB, 0x00FC, 0x00FC, 0x00FE, 0x00FE]),
        (KEY_O as u32, &[0x00A4, 0x00AB, 0x00A5, 0x00AC, 0x00E3, 0x00E3, 0x00DF, 0x00DF, 0x00E1, 0x00E1, 0x00E2, 0x00E2, 0x00E4, 0x00E4]),
        (KEY_U as u32, &[0x0000, 0x0000, 0x00A6, 0x00AD, 0x00F3, 0x00F3, 0x00EF, 0x00EF, 0x00F1, 0x00F1, 0x00F2, 0x00F2, 0x00F4, 0x00F4]),
        (KEY_I as u32, &[0x00DD, 0x00DD, 0x00D7, 0x00D7, 0x00D8, 0x00D8, 0x00DC, 0x00DC, 0x00DE, 0x00DE]),
        (KEY_A as u32 | TONE_MASK, &[0x00CA, 0x00CA, 0x00C7, 0x00C7, 0x00C8, 0x00C8, 0x00C9, 0x00C9, 0x00CB, 0x00CB]),
        (KEY_E as u32 | TONE_MASK, &[0x00D5, 0x00D5, 0x00D2, 0x00D2, 0x00D3, 0x00D3, 0x00D4, 0x00D4, 0x00D6, 0x00D6]),
        (KEY_O as u32 | TONE_MASK, &[0x00E8, 0x00E8, 0x00E5, 0x00E5, 0x00E6, 0x00E6, 0x00E7, 0x00E7, 0x00E9, 0x00E9]),
        (KEY_A as u32 | TONEW_MASK, &[0x00BE, 0x00BE, 0x00BB, 0x00BB, 0x00BC, 0x00BC, 0x00BD, 0x00BD, 0x00C6, 0x00C6]),
        (KEY_O as u32 | TONEW_MASK, &[0x00ED, 0x00ED, 0x00EA, 0x00EA, 0x00EB, 0x00EB, 0x00EC, 0x00EC, 0x00EE, 0x00EE]),
        (KEY_U as u32 | TONEW_MASK, &[0x00F8, 0x00F8, 0x00F5, 0x00F5, 0x00F6, 0x00F6, 0x00F7, 0x00F7, 0x00F9, 0x00F9]),
    ],
    // VNI Windows
    &[
        (KEY_A as u32, &[0xC241, 0xE261, 0xCA41, 0xEA61, 0xD941, 0xF961, 0xD841, 0xF861, 0xDB41, 0xFB61, 0xD541, 0xF561, 0xCF41, 0xEF61]),
        (KEY_D as u32, &[0x00D1, 0x00F1]),
        (KEY_E as u32, &[0xC245, 0xE265, 0x0000, 0x0000, 0xD945, 0xF965, 0xD845, 0xF865, 0xDB45, 0xFB65, 0xD545, 0xF565, 0xCF45, 0xEF65]),
        (KEY_Y as u32, &[0xD959, 0xF979, 0xD859, 0xF879, 0xDB59, 0xFB79, 0xD559, 0xF579, 0x00CE, 0x00EE]),
        (KEY_O as u32, &[0xC24F, 0xE26F, 0x00D4, 0x00F4, 0xD94F, 0xF96F, 0xD84F, 0xF86F, 0xDB4F, 0xFB6F, 0xD54F, 0xF56F, 0xCF4F, 0xEF6F]),
        (KEY_U as u32, &[0x0000, 0x0000, 0x00D6, 0x00F6, 0xD955, 0xF975, 0xD855, 0xF875, 0xDB55, 0xFB75, 0xD555, 0xF575, 0xCF55, 0xEF75]),
        (KEY_I as u32, &[0x00CD, 0x00ED, 0x00CC, 0x00EC, 0x00C6, 0x00E6, 0x00D3, 0x00F3, 0x00D2, 0x00F2]),
        (KEY_A as u32 | TONE_MASK, &[0xC141, 0xE161, 0xC041, 0xE061, 0xC541, 0xE561, 0xC341, 0xE361, 0xC441, 0xE461]),
        (KEY_E as u32 | TONE_MASK, &[0xC145, 0xE165, 0xC045, 0xE065, 0xC545, 0xE565, 0xC345, 0xE365, 0xC445, 0xE465]),
        (KEY_O as u32 | TONE_MASK, &[0xC14F, 0xE16F, 0xC04F, 0xE06F, 0xC54F, 0xE56F, 0xC34F, 0xE36F, 0xC44F, 0xE46F]),
        (KEY_A as u32 | TONEW_MASK, &[0xC941, 0xE961, 0xC841, 0xE861, 0xDA41, 0xFA61, 0xDC41, 0xFC61, 0xCB41, 0xEB61]),
        (KEY_O as u32 | TONEW_MASK, &[0xD9D4, 0xF9F4, 0xD8D4, 0xF8F4, 0xDBD4, 0xFBF4, 0xD5D4, 0xF5F4, 0xCFD4, 0xEFF4]),
        (KEY_U as u32 | TONEW_MASK, &[0xD9D6, 0xF9F6, 0xD8D6, 0xF8F6, 0xDBD6, 0xFBF6, 0xD5D6, 0xF5F6, 0xCFD6, 0xEFF6]),
    ],
    // Unicode compound
    &[
        (KEY_A as u32, &[0x00C2, 0x00E2, 0x0102, 0x0103, 0x2041, 0x2061, 0x4041, 0x4061, 0x6041, 0x6061, 0x8041, 0x8061, 0xA041, 0xA061]),
        (KEY_D as u32, &[0x0110, 0x0111]),
        (KEY_E as u32, &[0x00CA, 0x00EA, 0x0000, 0x0000, 0x2045, 0x2065, 0x4045, 0x4065, 0x6045, 0x6065, 0x8045, 0x8065, 0xA045, 0xA065]),
        (KEY_Y as u32, &[0x2059, 0x2079, 0x4059, 0x4079, 0x6059, 0x6079, 0x8059, 0x8079, 0xA059, 0xA079]),
        (KEY_O as u32, &[0x00D4, 0x00F4, 0x01A0, 0x01A1, 0x204F, 0x206F, 0x404F, 0x406F, 0x604F, 0x606F, 0x804F, 0x806F, 0xA04F, 0xA06F]),
        (KEY_U as u32, &[0x0000, 0x0000, 0x01AF, 0x01B0, 0x2055, 0x2075, 0x4055, 0x4075, 0x6055, 0x6075, 0x8055, 0x8075, 0xA055, 0xA075]),
        (KEY_I as u32, &[0x2049, 0x2069, 0x4049, 0x4069, 0x6049, 0x6069, 0x8049, 0x8069, 0xA049, 0xA069]),
        (KEY_A as u32 | TONE_MASK, &[0x20C2, 0x20E2, 0x40C2, 0x40E2, 0x60C2, 0x60E2, 0x80C2, 0x80E2, 0xA0C2, 0xA0E2]),
        (KEY_E as u32 | TONE_MASK, &[0x20CA, 0x20EA, 0x40CA, 0x40EA, 0x60CA, 0x60EA, 0x80CA, 0x80EA, 0xA0CA, 0xA0EA]),
        (KEY_O as u32 | TONE_MASK, &[0x20D4, 0x20F4, 0x40D4, 0x40F4, 0x60D4, 0x60F4, 0x80D4, 0x80F4, 0xA0D4, 0xA0F4]),
        (KEY_A as u32 | TONEW_MASK, &[0x2102, 0x2103, 0x4102, 0x4103, 0x6102, 0x6103, 0x8102, 0x8103, 0xA102, 0xA103]),
        (KEY_O as u32 | TONEW_MASK, &[0x21A0, 0x21A1, 0x41A0, 0x41A1, 0x61A0, 0x61A1, 0x81A0, 0x81A1, 0xA1A0, 0xA1A1]),
        (KEY_U as u32 | TONEW_MASK, &[0x21AF, 0x21B0, 0x41AF, 0x41B0, 0x61AF, 0x61B0, 0x81AF, 0x81B0, 0xA1AF, 0xA1B0]),
    ],
    // Vietnamese locale CP 1258
    &[
        (KEY_A as u32, &[0x00C2, 0x00E2, 0x00C3, 0x00E3, 0xEC41, 0xEC61, 0xCC41, 0xCC61, 0xD241, 0xD261, 0xDE41, 0xDE61, 0xF241, 0xF261]),
        (KEY_D as u32, &[0x00D0, 0x00F0]),
        (KEY_E as u32, &[0x00CA, 0x00EA, 0x0000, 0x0000, 0xEC45, 0xEC65, 0xCC45, 0xCC65, 0xD245, 0xD265, 0xDE45, 0xDE65, 0xF245, 0xF265]),
        (KEY_Y as u32, &[0xEC59, 0xEC79, 0xCC59, 0xCC79, 0xD259, 0xD279, 0xDE59, 0xDE79, 0xF259, 0xF279]),
        (KEY_O as u32, &[0x00D4, 0x00F4, 0x00D5, 0x00F5, 0xEC4F, 0xEC6F, 0xCC4F, 0xCC6F, 0xD24F, 0xD26F, 0xDE4F, 0xDE6F, 0xF24F, 0xF26F]),
        (KEY_U as u32, &[0x0000, 0x0000, 0x00DD, 0x00FD, 0xEC55, 0xEC75, 0xCC55, 0xCC75, 0xD255, 0xD275, 0xDE55, 0xDE75, 0xF255, 0xF275]),
        (KEY_I as u32, &[0xEC49, 0xEC69, 0xCC49, 0xCC69, 0xD249, 0xD269, 0xDE49, 0xDE69, 0xF249, 0xF269]),
        (KEY_A as u32 | TONE_MASK, &[0xECC2, 0xECE2, 0xCCC2, 0xCCE2, 0xD2C2, 0xD2E2, 0xDEC2, 0xDEE2, 0xF2C2, 0xF2E2]),
        (KEY_E as u32 | TONE_MASK, &[0xECCA, 0xECEA, 0xCCCA, 0xCCEA, 0xD2CA, 0xD2EA, 0xDECA, 0xDEEA, 0xF2CA, 0xF2EA]),
        (KEY_O as u32 | TONE_MASK, &[0xECD4, 0xECF4, 0xCCD4, 0xCCF4, 0xD2D4, 0xD2F4, 0xDED4, 0xDEF4, 0xF2D4, 0xF2F4]),
        (KEY_A as u32 | TONEW_MASK, &[0xECC3, 0xECE3, 0xCCC3, 0xCCE3, 0xD2C3, 0xD2E3, 0xDEC3, 0xDEE3, 0xF2C3, 0xF2E3]),
        (KEY_O as u32 | TONEW_MASK, &[0xECD5, 0xECF5, 0xCCD5, 0xCCF5, 0xD2D5, 0xD2F5, 0xDED5, 0xDEF5, 0xF2D5, 0xF2F5]),
        (KEY_U as u32 | TONEW_MASK, &[0xECDD, 0xECFD, 0xCCDD, 0xCCFD, 0xD2DD, 0xD2FD, 0xDEDD, 0xDEFD, 0xF2DD, 0xF2FD]),
    ],
];

/// Combining marks of the Unicode compound table: sắc, huyền, hỏi, ngã, nặng.
pub static UNICODE_COMPOUND_MARK: [u16; 5] = [0x0301, 0x0300, 0x0309, 0x0303, 0x0323];

pub static QUICK_TELEX: &[(u32, &[u16])] = &[
    (KEY_G as u32, &[KEY_G, KEY_I]),
    (KEY_C as u32, &[KEY_C, KEY_H]),
    (KEY_Q as u32, &[KEY_Q, KEY_U]),
    (KEY_T as u32, &[KEY_T, KEY_H]),
    (KEY_U as u32, &[KEY_U, KEY_U]),
    (KEY_P as u32, &[KEY_P, KEY_H]),
    (KEY_K as u32, &[KEY_K, KEY_H]),
    (KEY_N as u32, &[KEY_N, KEY_G]),
];

/// A character of the US keyboard and the key that types it, sorted by character.
const CHARACTER_MAP: &[(u32, u32)] = &[
    (b' ' as u32, KEY_SPACE as u32),
    (b'!' as u32, KEY_1 as u32 | CAPS_MASK),
    (b'"' as u32, KEY_QUOTE as u32 | CAPS_MASK),
    (b'#' as u32, KEY_3 as u32 | CAPS_MASK),
    (b'$' as u32, KEY_4 as u32 | CAPS_MASK),
    (b'%' as u32, KEY_5 as u32 | CAPS_MASK),
    (b'&' as u32, KEY_7 as u32 | CAPS_MASK),
    (b'\'' as u32, KEY_QUOTE as u32),
    (b'(' as u32, KEY_9 as u32 | CAPS_MASK),
    (b')' as u32, KEY_0 as u32 | CAPS_MASK),
    (b'*' as u32, KEY_8 as u32 | CAPS_MASK),
    (b'+' as u32, KEY_EQUALS as u32 | CAPS_MASK),
    (b',' as u32, KEY_COMMA as u32),
    (b'-' as u32, KEY_MINUS as u32),
    (b'.' as u32, KEY_DOT as u32),
    (b'/' as u32, KEY_SLASH as u32),
    (b'0' as u32, KEY_0 as u32),
    (b'1' as u32, KEY_1 as u32),
    (b'2' as u32, KEY_2 as u32),
    (b'3' as u32, KEY_3 as u32),
    (b'4' as u32, KEY_4 as u32),
    (b'5' as u32, KEY_5 as u32),
    (b'6' as u32, KEY_6 as u32),
    (b'7' as u32, KEY_7 as u32),
    (b'8' as u32, KEY_8 as u32),
    (b'9' as u32, KEY_9 as u32),
    (b':' as u32, KEY_SEMICOLON as u32 | CAPS_MASK),
    (b';' as u32, KEY_SEMICOLON as u32),
    (b'<' as u32, KEY_COMMA as u32 | CAPS_MASK),
    (b'=' as u32, KEY_EQUALS as u32),
    (b'>' as u32, KEY_DOT as u32 | CAPS_MASK),
    (b'?' as u32, KEY_SLASH as u32 | CAPS_MASK),
    (b'@' as u32, KEY_2 as u32 | CAPS_MASK),
    (b'A' as u32, KEY_A as u32 | CAPS_MASK),
    (b'B' as u32, KEY_B as u32 | CAPS_MASK),
    (b'C' as u32, KEY_C as u32 | CAPS_MASK),
    (b'D' as u32, KEY_D as u32 | CAPS_MASK),
    (b'E' as u32, KEY_E as u32 | CAPS_MASK),
    (b'F' as u32, KEY_F as u32 | CAPS_MASK),
    (b'G' as u32, KEY_G as u32 | CAPS_MASK),
    (b'H' as u32, KEY_H as u32 | CAPS_MASK),
    (b'I' as u32, KEY_I as u32 | CAPS_MASK),
    (b'J' as u32, KEY_J as u32 | CAPS_MASK),
    (b'K' as u32, KEY_K as u32 | CAPS_MASK),
    (b'L' as u32, KEY_L as u32 | CAPS_MASK),
    (b'M' as u32, KEY_M as u32 | CAPS_MASK),
    (b'N' as u32, KEY_N as u32 | CAPS_MASK),
    (b'O' as u32, KEY_O as u32 | CAPS_MASK),
    (b'P' as u32, KEY_P as u32 | CAPS_MASK),
    (b'Q' as u32, KEY_Q as u32 | CAPS_MASK),
    (b'R' as u32, KEY_R as u32 | CAPS_MASK),
    (b'S' as u32, KEY_S as u32 | CAPS_MASK),
    (b'T' as u32, KEY_T as u32 | CAPS_MASK),
    (b'U' as u32, KEY_U as u32 | CAPS_MASK),
    (b'V' as u32, KEY_V as u32 | CAPS_MASK),
    (b'W' as u32, KEY_W as u32 | CAPS_MASK),
    (b'X' as u32, KEY_X as u32 | CAPS_MASK),
    (b'Y' as u32, KEY_Y as u32 | CAPS_MASK),
    (b'Z' as u32, KEY_Z as u32 | CAPS_MASK),
    (b'[' as u32, KEY_LEFT_BRACKET as u32),
    (b'\\' as u32, KEY_BACK_SLASH as u32),
    (b']' as u32, KEY_RIGHT_BRACKET as u32),
    (b'^' as u32, KEY_6 as u32 | CAPS_MASK),
    (b'_' as u32, KEY_MINUS as u32 | CAPS_MASK),
    (b'`' as u32, KEY_BACKQUOTE as u32),
    (b'a' as u32, KEY_A as u32),
    (b'b' as u32, KEY_B as u32),
    (b'c' as u32, KEY_C as u32),
    (b'd' as u32, KEY_D as u32),
    (b'e' as u32, KEY_E as u32),
    (b'f' as u32, KEY_F as u32),
    (b'g' as u32, KEY_G as u32),
    (b'h' as u32, KEY_H as u32),
    (b'i' as u32, KEY_I as u32),
    (b'j' as u32, KEY_J as u32),
    (b'k' as u32, KEY_K as u32),
    (b'l' as u32, KEY_L as u32),
    (b'm' as u32, KEY_M as u32),
    (b'n' as u32, KEY_N as u32),
    (b'o' as u32, KEY_O as u32),
    (b'p' as u32, KEY_P as u32),
    (b'q' as u32, KEY_Q as u32),
    (b'r' as u32, KEY_R as u32),
    (b's' as u32, KEY_S as u32),
    (b't' as u32, KEY_T as u32),
    (b'u' as u32, KEY_U as u32),
    (b'v' as u32, KEY_V as u32),
    (b'w' as u32, KEY_W as u32),
    (b'x' as u32, KEY_X as u32),
    (b'y' as u32, KEY_Y as u32),
    (b'z' as u32, KEY_Z as u32),
    (b'{' as u32, KEY_LEFT_BRACKET as u32 | CAPS_MASK),
    (b'|' as u32, KEY_BACK_SLASH as u32 | CAPS_MASK),
    (b'}' as u32, KEY_RIGHT_BRACKET as u32 | CAPS_MASK),
    (b'~' as u32, KEY_BACKQUOTE as u32 | CAPS_MASK),
];

/// Looks a key up in a keyed table. A key with no entry has no rows.
/// The key of the code table and the position in its row that write `character`.
pub fn find_key_code(character: u16, code_table: usize) -> Option<(u32, usize)> {
    CODE_TABLE[code_table].iter().find_map(|(key, characters)| {
        characters
            .iter()
            .position(|&candidate| candidate == character)
            .map(|position| (*key, position))
    })
}

pub fn rows<K: Copy + PartialEq, R>(table: &'static [(K, &'static [R])], key: K) -> &'static [R] {
    table.iter().find(|entry| entry.0 == key).map_or(&[], |entry| entry.1)
}

pub fn has_key<K: Copy + PartialEq, R>(table: &[(K, &[R])], key: K) -> bool {
    table.iter().any(|entry| entry.0 == key)
}

const NO_KEY: u32 = u32::MAX;

/// `CHARACTER_MAP` by character.
static KEY_OF_CHARACTER: [u32; 128] = {
    let mut keys = [NO_KEY; 128];
    // backwards, so that the first entry of a character wins
    let mut entry = CHARACTER_MAP.len();
    while entry > 0 {
        entry -= 1;
        keys[CHARACTER_MAP[entry].0 as usize] = CHARACTER_MAP[entry].1;
    }
    keys
};

/// `CHARACTER_MAP` by key: the characters typed without Shift, then the ones typed with it.
static CHARACTER_OF_KEY: [[u8; 128]; 2] = {
    let mut characters = [[0; 128]; 2];
    let mut entry = CHARACTER_MAP.len();
    while entry > 0 {
        entry -= 1;
        let (character, key) = CHARACTER_MAP[entry];
        characters[(key & CAPS_MASK != 0) as usize][(key & !CAPS_MASK) as usize] = character as u8;
    }
    characters
};

/// The key that types a character of the US keyboard, with `CAPS_MASK` when it needs Shift.
pub fn character_to_key(character: u32) -> Option<u32> {
    match KEY_OF_CHARACTER.get(character as usize) {
        Some(&key) if key != NO_KEY => Some(key),
        _ => None,
    }
}

/// The character a key types, or 0 when the key (with its `CAPS_MASK`) types none.
pub fn key_code_to_character(key_code: u32) -> u16 {
    let with_shift = key_code & CAPS_MASK != 0;
    // a key code with any other bit set is past the end, and types nothing
    match CHARACTER_OF_KEY[with_shift as usize].get((key_code & !CAPS_MASK) as usize) {
        Some(&character) => character as u16,
        None => 0,
    }
}
