//! Shortcuts that expand to longer text: "btw" to "by the way".

use crate::engine::{Options, character_code};
use crate::keys::*;
use crate::tables::*;
use crate::text::utf16_units;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

struct Macro {
    text: Vec<u8>,
    content: Vec<u8>,
    /// `content` as the engine types it in the current code table.
    content_code: Vec<u32>,
}

/// Fills in the parts of a macro that change on each use, such as the date. Gets the saved
/// content and returns the text to type.
pub type ContentExpander = Box<dyn Fn(&[u8]) -> Vec<u8>>;

/// The macros, sorted by the keys of their shortcut. The saved data and the exported file list
/// them in that order.
#[derive(Default)]
pub struct Macros {
    macros: BTreeMap<Vec<u32>, Macro>,
    pub content_expander: Option<ContentExpander>,
}

const FILE_HEADER: &[u8] = b";Compatible OpenKey Macro Data file for UniKey*** version=1 ***\n";

/// Text as the engine types it: a key for a character of the US keyboard, a character of the
/// code table for a Vietnamese letter, and the UTF-16 code unit itself for anything else.
fn convert(text: &[u8], code_table: i32) -> Vec<u32> {
    utf16_units(text)
        .into_iter()
        .map(|unit| {
            if let Some(key) = character_to_key(unit as u32) {
                key
            } else if let Some((key, position)) = find_key_code(unit, 0) {
                rows(CODE_TABLE[code_table as usize], key)[position] as u32 | CHAR_CODE_MASK
            } else {
                unit as u32 | PURE_CHARACTER_MASK
            }
        })
        .collect()
}

/// Changes the case of a typed character. Returns whether it changed.
fn modify_case(code: &mut u32, is_upper_case: bool, code_table: i32) -> bool {
    let before = *code;
    if *code & CHAR_CODE_MASK == 0 {
        // Only called to lower the case of a key. Raising it this way would drop the key code.
        *code &= if is_upper_case { CAPS_MASK } else { !CAPS_MASK };
        return *code != before;
    }

    let table = CODE_TABLE[code_table as usize];
    for (_, characters) in table {
        // capitals are at even positions, each followed by its small letter
        if let Some(mut position) = characters.iter().position(|&character| character == *code as u16) {
            if position % 2 == 0 && !is_upper_case {
                position += 1;
            } else if position % 2 != 0 && is_upper_case {
                position -= 1;
            }
            *code = characters[position] as u32 | CHAR_CODE_MASK;
            return *code != before;
        }
    }
    false
}

impl Macros {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the macros by saved data: the number of macros in two bytes, low byte first, then
    /// for each macro the length of its shortcut in one byte, the shortcut, the length of its
    /// content in two bytes, and the content. Data that ends early keeps the macros read so far.
    pub fn load(&mut self, data: &[u8], code_table: i32) {
        self.macros.clear();
        let Some(count) = data.get(..2) else {
            return;
        };
        let count = u16::from_le_bytes([count[0], count[1]]);
        let mut cursor = 2;
        for _ in 0..count {
            let Some(&text_size) = data.get(cursor) else {
                return;
            };
            cursor += 1;
            let Some(text) = data.get(cursor..cursor + text_size as usize) else {
                return;
            };
            cursor += text_size as usize;

            let Some(content_size) = data.get(cursor..cursor + 2) else {
                return;
            };
            let content_size = u16::from_le_bytes([content_size[0], content_size[1]]) as usize;
            cursor += 2;
            let Some(content) = data.get(cursor..cursor + content_size) else {
                return;
            };
            cursor += content_size;

            self.macros.insert(
                convert(text, code_table),
                Macro {
                    text: text.to_vec(),
                    content: content.to_vec(),
                    content_code: convert(content, code_table),
                },
            );
        }
    }

    /// The format of [`Macros::load`]. The lengths are cut to the size of their field, as the
    /// saved data of earlier versions has them.
    pub fn save_data(&self) -> Vec<u8> {
        let mut data = (self.macros.len() as u16).to_le_bytes().to_vec();
        for entry in self.macros.values() {
            data.push(entry.text.len() as u8);
            data.extend_from_slice(&entry.text);

            let content_size = entry.content.len() as u16;
            data.extend_from_slice(&content_size.to_le_bytes());
            data.extend_from_slice(&entry.content[..content_size as usize]);
        }
        data
    }

    fn content_code(&self, entry: &Macro, code_table: i32) -> Vec<u32> {
        match &self.content_expander {
            Some(expand) => {
                let content = expand(&entry.content);
                if content == entry.content {
                    entry.content_code.clone()
                } else {
                    convert(&content, code_table)
                }
            }
            None => entry.content_code.clone(),
        }
    }

    /// Looks for the macro typed as `key`, and puts its text into `content_code`. `key` comes
    /// back as the characters of the code table. With "auto caps", a shortcut typed with a
    /// capital first letter gives capitalised text, and one typed in capitals gives capitals.
    pub fn find(&self, key: &mut [u32], content_code: &mut Vec<u32>, options: &Options) -> bool {
        let code_table = options.code_table;
        for data in key.iter_mut() {
            *data = character_code(code_table, *data);
        }
        if let Some(entry) = self.macros.get(&*key) {
            *content_code = self.content_code(entry, code_table);
            return true;
        }
        if options.auto_caps_macro == 0 {
            return false;
        }

        let mut is_all_caps = false;
        if key.len() > 1 && modify_case(&mut key[1], false, code_table) {
            is_all_caps = true;
            for data in &mut key[2..] {
                modify_case(data, false, code_table);
            }
        }
        if key.is_empty() || !modify_case(&mut key[0], false, code_table) {
            return false;
        }
        let Some(entry) = self.macros.get(&*key) else {
            return false;
        };
        *content_code = self.content_code(entry, code_table);
        for (position, data) in content_code.iter_mut().enumerate() {
            if position != 0 && !is_all_caps {
                continue;
            }
            let character = key_code_to_character(*data);
            if character != 0 {
                let upper = (character as u8).to_ascii_uppercase();
                *data = character_to_key(upper as u32).unwrap_or(0);
            } else if *data & CHAR_CODE_MASK != 0 {
                modify_case(data, true, code_table);
            }
        }
        true
    }

    pub fn contains(&self, text: &[u8], code_table: i32) -> bool {
        self.macros.contains_key(&convert(text, code_table))
    }

    /// The shortcut and the content of every macro.
    pub fn all(&self) -> impl Iterator<Item = (&[u8], &[u8])> {
        self.macros
            .values()
            .map(|entry| (entry.text.as_slice(), entry.content.as_slice()))
    }

    /// Adds a macro. A shortcut that already exists keeps its spelling and gets the new content.
    pub fn add(&mut self, text: &[u8], content: &[u8], code_table: i32) {
        let content_code = convert(content, code_table);
        match self.macros.entry(convert(text, code_table)) {
            Entry::Occupied(mut entry) => {
                let entry = entry.get_mut();
                entry.content = content.to_vec();
                entry.content_code = content_code;
            }
            Entry::Vacant(entry) => {
                entry.insert(Macro {
                    text: text.to_vec(),
                    content: content.to_vec(),
                    content_code,
                });
            }
        }
    }

    /// Adds the macros of saved data to the ones there are. A shortcut in both keeps the content
    /// it has.
    pub fn merge(&mut self, data: &[u8], code_table: i32) {
        // Built aside, so a failure on the way leaves the macros there are.
        let mut merged = Macros::new();
        merged.load(data, code_table);
        for entry in self.macros.values() {
            merged.add(&entry.text, &entry.content, code_table);
        }
        self.macros = merged.macros;
    }

    pub fn remove(&mut self, text: &[u8], code_table: i32) -> bool {
        self.macros.remove(&convert(text, code_table)).is_some()
    }

    /// Call after the code table changed: the text of every macro is typed differently.
    pub fn on_table_code_change(&mut self, code_table: i32) {
        for entry in self.macros.values_mut() {
            entry.content_code = convert(&entry.content, code_table);
        }
    }

    /// The macros as a file UniKey can read: a header line, then one "shortcut:content" per line.
    pub fn export(&self) -> Vec<u8> {
        let mut file = FILE_HEADER.to_vec();
        for entry in self.macros.values() {
            file.extend_from_slice(&entry.text);
            file.push(b':');
            file.extend_from_slice(&entry.content);
            file.push(b'\n');
        }
        file
    }

    /// Adds the macros of an exported file. A shortcut that already exists is left alone.
    pub fn import(&mut self, file: &[u8], append: bool, code_table: i32) {
        if !append {
            self.macros.clear();
        }
        let mut lines: Vec<&[u8]> = file.split(|&byte| byte == b'\n').collect();
        if lines.last().is_some_and(|line| line.is_empty()) {
            lines.pop();
        }
        // the first line is the header
        for line in lines.into_iter().skip(1) {
            let Some(colon) = line.iter().position(|&byte| byte == b':') else {
                continue;
            };
            let mut name = line[..colon].to_vec();
            let mut content = &line[colon + 1..];
            // a shortcut that starts with ":" goes on to the next colon
            if name.is_empty() && !content.is_empty() {
                if let Some(colon) = content.iter().position(|&byte| byte == b':') {
                    name.push(b':');
                    name.extend_from_slice(&content[..colon]);
                    content = &content[colon + 1..];
                }
            }
            if !name.is_empty() && !self.contains(&name, code_table) {
                self.add(&name, content, code_table);
            }
        }
    }
}
