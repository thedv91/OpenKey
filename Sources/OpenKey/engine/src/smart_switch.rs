//! Remembers the language and code table last used in each app.

use std::collections::BTreeMap;

/// Saved as: the number of apps in two bytes, low byte first, then for each app the length of
/// its bundle identifier in one byte, the identifier, and its value in one byte. Apps are sorted
/// by identifier.
#[derive(Default)]
pub struct SmartSwitch {
    apps: BTreeMap<Vec<u8>, i8>,
    // the app in front is asked about again and again
    cache_key: Vec<u8>,
    cache_data: i8,
}

impl SmartSwitch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the apps by saved data. Data that ends early keeps the apps read so far.
    pub fn load(&mut self, data: &[u8]) {
        self.apps.clear();
        let Some(count) = data.get(..2) else {
            return;
        };
        let count = u16::from_le_bytes([count[0], count[1]]);
        let mut cursor = 2;
        for _ in 0..count {
            let Some(&bundle_id_size) = data.get(cursor) else {
                return;
            };
            cursor += 1;
            let Some(bundle_id) = data.get(cursor..cursor + bundle_id_size as usize) else {
                return;
            };
            cursor += bundle_id_size as usize;
            let Some(&value) = data.get(cursor) else {
                return;
            };
            cursor += 1;
            self.apps.insert(bundle_id.to_vec(), value as i8);
        }
    }

    pub fn save_data(&self) -> Vec<u8> {
        let mut data = (self.apps.len() as u16).to_le_bytes().to_vec();
        for (bundle_id, &value) in &self.apps {
            data.push(bundle_id.len() as u8);
            data.extend_from_slice(bundle_id);
            data.push(value as u8);
        }
        data
    }

    /// The value saved for the app. An app seen for the first time gets `current_input_method`
    /// and the answer is -1.
    pub fn app_input_method_status(&mut self, bundle_id: &[u8], current_input_method: i32) -> i32 {
        if self.cache_key == bundle_id {
            return self.cache_data as i32;
        }
        self.cache_key = bundle_id.to_vec();
        if let Some(&value) = self.apps.get(bundle_id) {
            self.cache_data = value;
            return value as i32;
        }
        self.cache_data = current_input_method as i8;
        self.apps.insert(bundle_id.to_vec(), self.cache_data);
        -1
    }

    pub fn set_app_input_method_status(&mut self, bundle_id: &[u8], language: i32) {
        self.apps.insert(bundle_id.to_vec(), language as i8);
        self.cache_key = bundle_id.to_vec();
        self.cache_data = language as i8;
    }
}
