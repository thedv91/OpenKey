//! Converts text between the Vietnamese code tables, and changes its case.

use crate::tables::*;
use crate::text::{utf8_bytes, utf16_units};

/// `from_code` and `to_code` are code tables in the order of [`CODE_TABLE`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ConvertOptions {
    pub to_all_caps: bool,
    pub to_all_non_caps: bool,
    pub to_caps_first_letter: bool,
    pub to_caps_each_word: bool,
    pub remove_mark: bool,
    pub from_code: u8,
    pub to_code: u8,
}

/// Unicode compound keeps the mark in the top three bits of a character.
fn compound_mark_bits(mark: u16) -> u16 {
    UNICODE_COMPOUND_MARK
        .iter()
        .position(|&candidate| candidate == mark)
        .map_or(0, |index| ((index + 1) << 13) as u16)
}

// The case of letters outside the code tables only changes for ASCII, as the C locale does.

fn to_upper(unit: u16) -> u16 {
    if unit < 128 {
        (unit as u8).to_ascii_uppercase() as u16
    } else {
        unit
    }
}

fn to_lower(unit: u16) -> u16 {
    if unit < 128 {
        (unit as u8).to_ascii_lowercase() as u16
    } else {
        unit
    }
}

impl ConvertOptions {
    /// The character of the target table for position `position` of `key`, in the wanted case.
    /// Capitals are at even positions, each followed by its small letter.
    fn target(&self, key: u32, position: usize, should_upper_case: bool) -> u16 {
        let characters = rows(CODE_TABLE[self.to_code as usize], key);
        let mut target = characters[position];
        if (self.to_all_caps || should_upper_case) && position % 2 != 0 {
            target = characters[position - 1];
        } else if (self.to_all_non_caps || !should_upper_case) && position % 2 == 0 {
            target = characters[position + 1];
        }

        if self.remove_mark {
            target = key_code_to_character(key & 0xFF);
            if self.to_all_caps {
                target = to_upper(target);
            } else if self.to_all_non_caps {
                target = to_lower(target);
            }
        }
        target
    }

    pub fn convert(&self, source: &[u8]) -> Vec<u8> {
        let data = utf16_units(source);
        let mut converted: Vec<u16> = Vec::with_capacity(data.len());
        let mut has_break = false;
        let mut should_upper_case = (self.to_caps_first_letter || self.to_caps_each_word) && !self.to_all_non_caps;

        let mut i = 0;
        while i < data.len() {
            // a character written as two code units
            if i + 1 < data.len() {
                let (character, extra_units) = match self.from_code {
                    2 | 4 => ((data[i] as u32 | (data[i + 1] as u32) << 8) as u16, 1),
                    3 => match compound_mark_bits(data[i + 1]) {
                        0 => (data[i], 0),
                        mark => (data[i] | mark, 1),
                    },
                    _ => (data[i], 0),
                };
                if let Some((key, position)) = find_key_code(character, self.from_code as usize) {
                    let target = self.target(key, position, should_upper_case);
                    match self.to_code {
                        0 | 1 => converted.push(target),
                        2 | 4 => {
                            converted.push(target & 0xFF);
                            if target >> 8 > 32 {
                                converted.push(target >> 8);
                            }
                        }
                        3 => {
                            if target >> 13 > 0 {
                                converted.push(target & 0x1FFF);
                                converted.push(UNICODE_COMPOUND_MARK[(target >> 13) as usize - 1]);
                            } else {
                                converted.push(target);
                            }
                        }
                        _ => {}
                    }
                    should_upper_case = false;
                    has_break = false;
                    i += extra_units + 1;
                    continue;
                }
            }

            let unit = data[i];
            i += 1;
            if let Some((key, position)) = find_key_code(unit, self.from_code as usize) {
                converted.push(self.target(key, position, should_upper_case));
                should_upper_case = false;
                has_break = false;
                continue;
            }

            // not a Vietnamese letter
            if self.to_all_caps || should_upper_case {
                converted.push(to_upper(unit));
            } else {
                converted.push(to_lower(unit));
            }

            if unit == b'\n' as u16 || (has_break && unit == b' ' as u16) {
                if self.to_caps_first_letter || self.to_caps_each_word {
                    should_upper_case = true;
                }
            } else if unit == b' ' as u16 && self.to_caps_each_word {
                should_upper_case = true;
            } else if matches!(unit, 0x2E | 0x3F | 0x21) {
                // . ? !
                has_break = true;
            } else {
                should_upper_case = false;
                has_break = false;
            }
        }
        utf8_bytes(&converted)
    }
}
