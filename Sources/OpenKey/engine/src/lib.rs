//! The typing engine of OpenKey: turns keys into Vietnamese text.
//!
//! The app links this crate as a static library and calls the functions of [`ffi`], declared
//! for C in `include/Engine.h`. Everything else is safe Rust and knows nothing about the app.

pub mod convert_tool;
pub mod engine;
mod english_line;
pub mod english_words;
pub mod ffi;
pub mod keys;
pub mod macros;
pub mod smart_switch;
pub mod tables;
mod text;
