//! Conversions between the UTF-8 the app stores and the UTF-16 code units the engine types.
//!
//! Text ends at its first NUL. Bytes that are not UTF-8, and code units that are not UTF-16,
//! become U+FFFD.

pub(crate) fn before_nul<T: Copy + PartialEq + Default>(text: &[T]) -> &[T] {
    let end = text.iter().position(|&unit| unit == T::default()).unwrap_or(text.len());
    &text[..end]
}

pub fn utf16_units(text: &[u8]) -> Vec<u16> {
    String::from_utf8_lossy(before_nul(text)).encode_utf16().collect()
}

pub fn utf8_bytes(units: &[u16]) -> Vec<u8> {
    String::from_utf16_lossy(before_nul(units)).into_bytes()
}
