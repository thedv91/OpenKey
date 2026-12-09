//! The C boundary: the functions and variables that `include/Engine.h` declares for the app.
//! The names are the app's, so they do not follow Rust's naming.
//!
//! Every function that reaches the engine goes through [`with_boundary`], which gives the engine
//! the app's settings, catches a failure of the engine, and copies the engine's answer to the
//! [`vKeyHookState`] the app reads. A key that makes the engine fail goes on to the focused app
//! untouched and the word starts again; the input method keeps running.
//!
//! All the `unsafe` code of the crate is in this file.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use crate::convert_tool::ConvertOptions;
use crate::engine::{Engine, KeyEvent, KeyEventState, MAX_BUFF, Options};
use crate::smart_switch::SmartSwitch;
use crate::tables::{UNICODE_COMPOUND_MARK, key_code_to_character};
use crate::text::before_nul;
use std::cell::UnsafeCell;
use std::ffi::{CStr, CString, c_char, c_int};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, Ordering};

// The app's settings. The app reads and writes them as plain C variables, which an atomic allows:
// it has the size and the bits of the integer it holds.

#[unsafe(no_mangle)]
pub static vInputType: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vFreeMark: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vCodeTable: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vCheckSpelling: AtomicI32 = AtomicI32::new(1);
#[unsafe(no_mangle)]
pub static vUseModernOrthography: AtomicI32 = AtomicI32::new(1);
#[unsafe(no_mangle)]
pub static vQuickTelex: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vRestoreIfWrongSpelling: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vUseMacro: AtomicI32 = AtomicI32::new(1);
#[unsafe(no_mangle)]
pub static vAutoCapsMacro: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vUpperCaseFirstChar: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vAllowConsonantZFWJ: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vQuickStartConsonant: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vQuickEndConsonant: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vRestoreOnEsc: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vRestoreEnglishWord: AtomicI32 = AtomicI32::new(0);
#[unsafe(no_mangle)]
pub static vAutoSwitchLanguage: AtomicI32 = AtomicI32::new(0);

#[unsafe(no_mangle)]
pub static convertToolToAllCaps: AtomicBool = AtomicBool::new(false);
#[unsafe(no_mangle)]
pub static convertToolToAllNonCaps: AtomicBool = AtomicBool::new(false);
#[unsafe(no_mangle)]
pub static convertToolToCapsFirstLetter: AtomicBool = AtomicBool::new(false);
#[unsafe(no_mangle)]
pub static convertToolToCapsEachWord: AtomicBool = AtomicBool::new(false);
#[unsafe(no_mangle)]
pub static convertToolRemoveMark: AtomicBool = AtomicBool::new(false);
#[unsafe(no_mangle)]
pub static convertToolFromCode: AtomicU8 = AtomicU8::new(0);
#[unsafe(no_mangle)]
pub static convertToolToCode: AtomicU8 = AtomicU8::new(0);

/// The marks of the "Unicode compound" code table, in the order of the mark keys.
#[unsafe(no_mangle)]
pub static _unicodeCompoundMark: [u16; 5] = UNICODE_COMPOUND_MARK;

/// Set by the app to fill in the parts of a macro that change on each use, such as the date.
/// Gets the saved content and returns the text to type, which the engine copies at once.
#[unsafe(no_mangle)]
pub static mut macroContentExpander: Option<unsafe extern "C" fn(content: *const c_char) -> *const c_char> = None;

fn options() -> Options {
    let read = |setting: &AtomicI32| setting.load(Ordering::Relaxed);
    Options {
        input_type: read(&vInputType),
        free_mark: read(&vFreeMark),
        code_table: read(&vCodeTable),
        check_spelling: read(&vCheckSpelling),
        use_modern_orthography: read(&vUseModernOrthography),
        quick_telex: read(&vQuickTelex),
        restore_if_wrong_spelling: read(&vRestoreIfWrongSpelling),
        use_macro: read(&vUseMacro),
        auto_caps_macro: read(&vAutoCapsMacro),
        upper_case_first_char: read(&vUpperCaseFirstChar),
        allow_consonant_zfwj: read(&vAllowConsonantZFWJ),
        quick_start_consonant: read(&vQuickStartConsonant),
        quick_end_consonant: read(&vQuickEndConsonant),
        restore_on_esc: read(&vRestoreOnEsc),
        restore_english_word: read(&vRestoreEnglishWord),
        auto_switch_language: read(&vAutoSwitchLanguage),
    }
}

fn convert_options() -> ConvertOptions {
    let read = |setting: &AtomicBool| setting.load(Ordering::Relaxed);
    ConvertOptions {
        to_all_caps: read(&convertToolToAllCaps),
        to_all_non_caps: read(&convertToolToAllNonCaps),
        to_caps_first_letter: read(&convertToolToCapsFirstLetter),
        to_caps_each_word: read(&convertToolToCapsEachWord),
        remove_mark: read(&convertToolRemoveMark),
        from_code: convertToolFromCode.load(Ordering::Relaxed),
        to_code: convertToolToCode.load(Ordering::Relaxed),
    }
}

/// The engine's answer to a key, as the app reads it. The app also edits it between keys, and
/// the engine sees those edits.
#[repr(C)]
pub struct vKeyHookState {
    pub code: u8,
    pub backspaceCount: u8,
    pub newCharCount: u8,
    pub extCode: u8,
    pub charData: [u32; MAX_BUFF],
    /// The text of a macro, valid until the next call of the engine.
    pub macroData: *const u32,
    pub macroDataCount: usize,
    pub languageSwitch: u8,
}

struct Boundary {
    engine: Engine,
    smart_switch: SmartSwitch,
    // What the pointers returned to the app point at. Each one is valid until the next call of
    // the function that returned it.
    macro_save_data: Vec<u8>,
    smart_switch_save_data: Vec<u8>,
    macro_text: CString,
    macro_content: CString,
    converted_text: CString,
}

impl Boundary {
    fn new() -> Self {
        let mut engine = Engine::new();
        engine.macros.content_expander = Some(Box::new(expand_with_the_app));
        Boundary {
            engine,
            smart_switch: SmartSwitch::new(),
            macro_save_data: Vec::new(),
            smart_switch_save_data: Vec::new(),
            macro_text: CString::default(),
            macro_content: CString::default(),
            converted_text: CString::default(),
        }
    }
}

/// The bytes of `text` up to its first NUL, as a C string.
fn c_string(text: &[u8]) -> CString {
    CString::new(before_nul(text)).unwrap_or_default()
}

fn expand_with_the_app(content: &[u8]) -> Vec<u8> {
    // SAFETY: the app sets the variable once, before the first key, on the thread that types.
    let Some(expand) = (unsafe { macroContentExpander }) else {
        return content.to_vec();
    };
    let content = c_string(content);
    // SAFETY: the app's function gets a C string and returns one, or null.
    let expanded = unsafe { expand(content.as_ptr()) };
    if expanded.is_null() {
        return content.into_bytes();
    }
    // SAFETY: not null, and the app keeps it alive until its function is called again.
    unsafe { CStr::from_ptr(expanded) }.to_bytes().to_vec()
}

struct Shared {
    /// Whether a call is inside the engine.
    is_busy: AtomicBool,
    boundary: UnsafeCell<Option<Boundary>>,
    hook: UnsafeCell<vKeyHookState>,
}

// SAFETY: `is_busy` lets one call at a time reach `boundary` and `hook`.
unsafe impl Sync for Shared {}

static SHARED: Shared = Shared {
    is_busy: AtomicBool::new(false),
    boundary: UnsafeCell::new(None),
    hook: UnsafeCell::new(vKeyHookState {
        code: 0,
        backspaceCount: 0,
        newCharCount: 0,
        extCode: 0,
        charData: [0; MAX_BUFF],
        macroData: std::ptr::null(),
        macroDataCount: 0,
        languageSwitch: 0,
    }),
};

struct BusyUntilDropped;

impl Drop for BusyUntilDropped {
    fn drop(&mut self) {
        SHARED.is_busy.store(false, Ordering::Release);
    }
}

/// Runs `call` on the engine. Returns `None`, with the engine left alone, when another call is
/// inside the engine: one from another thread, or one the app made from its macro expander.
/// Returns `None` as well when the engine failed, after forgetting the word being typed.
fn with_boundary<R>(call: impl FnOnce(&mut Boundary) -> R) -> Option<R> {
    if SHARED.is_busy.swap(true, Ordering::Acquire) {
        return None;
    }
    let _busy = BusyUntilDropped;
    // SAFETY: `is_busy` was false, so no other reference to the two cells exists. The app holds
    // a C pointer to `hook`, which it uses between calls, on the thread that makes them.
    let (boundary, hook) = unsafe {
        (
            (*SHARED.boundary.get()).get_or_insert_with(Boundary::new),
            &mut *SHARED.hook.get(),
        )
    };

    let engine = &mut boundary.engine;
    engine.options = options();
    engine.hook.code = hook.code;
    engine.hook.backspace_count = hook.backspaceCount;
    engine.hook.new_char_count = hook.newCharCount;
    engine.hook.ext_code = hook.extCode;
    // the app shortens the macro text by lowering the count
    engine.hook.macro_data.truncate(hook.macroDataCount);

    let result = catch_unwind(AssertUnwindSafe(|| call(boundary))).ok();
    let engine = &mut boundary.engine;
    if result.is_none() {
        engine.reset_after_fault();
    }

    // "spell checking off for this word" is the one setting the engine changes
    vCheckSpelling.store(engine.options.check_spelling, Ordering::Relaxed);
    hook.code = engine.hook.code;
    hook.backspaceCount = engine.hook.backspace_count;
    hook.newCharCount = engine.hook.new_char_count;
    hook.extCode = engine.hook.ext_code;
    hook.charData = engine.hook.char_data;
    hook.macroData = engine.hook.macro_data.as_ptr();
    hook.macroDataCount = engine.hook.macro_data.len();
    hook.languageSwitch = engine.hook.language_switch;
    result
}

/// # Safety
/// `data` points at `size` bytes, or `size` is not positive.
unsafe fn bytes<'a>(data: *const u8, size: usize) -> &'a [u8] {
    if data.is_null() || size == 0 {
        return &[];
    }
    // SAFETY: the caller's contract.
    unsafe { std::slice::from_raw_parts(data, size) }
}

/// # Safety
/// `text` is a C string or null.
unsafe fn text_bytes<'a>(text: *const c_char) -> &'a [u8] {
    if text.is_null() {
        return &[];
    }
    // SAFETY: the caller's contract.
    unsafe { CStr::from_ptr(text) }.to_bytes()
}

/// # Safety
/// `size` is null or points at a `usize` to write.
unsafe fn write_size(size: *mut usize, value: usize) {
    if !size.is_null() {
        // SAFETY: the caller's contract.
        unsafe { *size = value };
    }
}

/// Forgets the word and the typing history. Returns where the engine puts its answers.
#[unsafe(no_mangle)]
pub extern "C" fn vKeyInit() -> *mut vKeyHookState {
    with_boundary(|boundary| boundary.engine.init());
    SHARED.hook.get()
}

/// The entry point for every key and mouse button. `event` and `state` are the values of
/// `vKeyEvent` and `vKeyEventState`; a call with any other value does nothing.
#[unsafe(no_mangle)]
pub extern "C" fn vKeyHandleEvent(event: u32, state: u32, data: u16, capsStatus: u8, otherControlKey: bool) {
    let event = match event {
        0 => KeyEvent::Keyboard,
        1 => KeyEvent::Mouse,
        _ => return,
    };
    let Some(state) = key_event_state(state) else {
        return;
    };
    with_boundary(|boundary| {
        boundary
            .engine
            .handle_event(event, state, data, capsStatus, otherControlKey)
    });
}

fn key_event_state(state: u32) -> Option<KeyEventState> {
    match state {
        0 => Some(KeyEventState::KeyDown),
        1 => Some(KeyEventState::KeyUp),
        2 => Some(KeyEventState::MouseDown),
        3 => Some(KeyEventState::MouseUp),
        _ => None,
    }
}

/// A key typed while the language is English, where only macros work.
#[unsafe(no_mangle)]
pub extern "C" fn vEnglishMode(state: u32, data: u16, isCaps: bool, otherControlKey: bool) {
    let Some(state) = key_event_state(state) else {
        return;
    };
    with_boundary(|boundary| boundary.engine.english_mode(state, data, isCaps, otherControlKey));
}

/// A key typed while the language is English, for `vAutoSwitchLanguage`. Call it after `vEnglishMode`.
#[unsafe(no_mangle)]
pub extern "C" fn vEnglishKey(data: u16, capsStatus: u8, otherControlKey: bool) {
    with_boundary(|boundary| boundary.engine.handle_english_key(data, capsStatus, otherControlKey));
}

#[unsafe(no_mangle)]
pub extern "C" fn vLanguageChosenByUser() {
    with_boundary(|boundary| boundary.engine.language_chosen_by_user());
}

#[unsafe(no_mangle)]
pub extern "C" fn startNewSession() {
    with_boundary(|boundary| boundary.engine.start_new_session());
}

#[unsafe(no_mangle)]
pub extern "C" fn vTempOffSpellChecking() {
    with_boundary(|boundary| boundary.engine.temp_off_spell_checking());
}

#[unsafe(no_mangle)]
pub extern "C" fn vSetCheckSpelling() {
    with_boundary(|boundary| boundary.engine.set_check_spelling());
}

#[unsafe(no_mangle)]
pub extern "C" fn vTempOffEngine(off: bool) {
    with_boundary(|boundary| boundary.engine.temp_off_engine(off));
}

/// The character a key types, or 0 when the key (with its `CAPS_MASK`) types none.
#[unsafe(no_mangle)]
pub extern "C" fn keyCodeToCharacter(keyCode: u32) -> u16 {
    key_code_to_character(keyCode)
}

/// Replaces the macros by saved data.
///
/// # Safety
/// `pData` points at `size` bytes, or `size` is not positive.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn initMacroMap(pData: *const u8, size: c_int) {
    // SAFETY: the caller's contract.
    let data = unsafe { bytes(pData, size.max(0) as usize) };
    with_boundary(|boundary| {
        let code_table = boundary.engine.options.code_table;
        boundary.engine.macros.load(data, code_table);
    });
}

/// Loads saved data and keeps the macros there are: one whose shortcut is also in the saved
/// data keeps its content.
///
/// # Safety
/// `pData` points at `size` bytes, or `size` is not positive.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mergeMacroMap(pData: *const u8, size: c_int) {
    // SAFETY: the caller's contract.
    let data = unsafe { bytes(pData, size.max(0) as usize) };
    with_boundary(|boundary| boundary.engine.macros.merge(data, boundary.engine.options.code_table));
}

/// The macros as data to save, valid until the next call. `size` gets its length.
///
/// # Safety
/// `size` is null or points at a `size_t` to write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getMacroSaveData(size: *mut usize) -> *const u8 {
    let data = with_boundary(|boundary| {
        boundary.macro_save_data = boundary.engine.macros.save_data();
        (boundary.macro_save_data.as_ptr(), boundary.macro_save_data.len())
    });
    let (data, length) = data.unwrap_or((std::ptr::null(), 0));
    // SAFETY: the caller's contract.
    unsafe { write_size(size, length) };
    data
}

/// # Safety
/// `macroText` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hasMacro(macroText: *const c_char) -> bool {
    // SAFETY: the caller's contract.
    let text = unsafe { text_bytes(macroText) };
    with_boundary(|boundary| {
        boundary
            .engine
            .macros
            .contains(text, boundary.engine.options.code_table)
    })
    .unwrap_or(false)
}

/// Adds a macro, or gives a new content to the one with this shortcut.
///
/// # Safety
/// `macroText` and `macroContent` are C strings or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addMacro(macroText: *const c_char, macroContent: *const c_char) {
    // SAFETY: the caller's contract.
    let (text, content) = unsafe { (text_bytes(macroText), text_bytes(macroContent)) };
    with_boundary(|boundary| {
        let code_table = boundary.engine.options.code_table;
        boundary.engine.macros.add(text, content, code_table);
    });
}

/// Returns whether there was a macro to delete.
///
/// # Safety
/// `macroText` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn deleteMacro(macroText: *const c_char) -> bool {
    // SAFETY: the caller's contract.
    let text = unsafe { text_bytes(macroText) };
    with_boundary(|boundary| {
        let code_table = boundary.engine.options.code_table;
        boundary.engine.macros.remove(text, code_table)
    })
    .unwrap_or(false)
}

#[unsafe(no_mangle)]
pub extern "C" fn macroCount() -> usize {
    with_boundary(|boundary| boundary.engine.macros.all().count()).unwrap_or(0)
}

/// The shortcut of a macro, in the order the macros are saved. Valid until the next call; null
/// when there is no such macro.
#[unsafe(no_mangle)]
pub extern "C" fn macroTextAt(index: usize) -> *const c_char {
    with_boundary(|boundary| {
        let (text, _) = boundary.engine.macros.all().nth(index)?;
        boundary.macro_text = c_string(text);
        Some(boundary.macro_text.as_ptr())
    })
    .flatten()
    .unwrap_or(std::ptr::null())
}

/// The content of a macro, in the order the macros are saved. Valid until the next call; null
/// when there is no such macro.
#[unsafe(no_mangle)]
pub extern "C" fn macroContentAt(index: usize) -> *const c_char {
    with_boundary(|boundary| {
        let (_, content) = boundary.engine.macros.all().nth(index)?;
        boundary.macro_content = c_string(content);
        Some(boundary.macro_content.as_ptr())
    })
    .flatten()
    .unwrap_or(std::ptr::null())
}

/// Call after `vCodeTable` changed: the text of every macro is typed differently.
#[unsafe(no_mangle)]
pub extern "C" fn onTableCodeChange() {
    with_boundary(|boundary| {
        let code_table = boundary.engine.options.code_table;
        boundary.engine.macros.on_table_code_change(code_table);
    });
}

/// Writes the macros to a file UniKey can read. A file that cannot be written is left alone.
///
/// # Safety
/// `path` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn saveToFile(path: *const c_char) {
    // SAFETY: the caller's contract.
    let path = unsafe { text_bytes(path) };
    with_boundary(|boundary| {
        let _ = std::fs::write(path_of(path), boundary.engine.macros.export());
    });
}

/// Adds the macros of a file; with `append` false they replace the macros there are. A file that
/// cannot be read changes nothing.
///
/// # Safety
/// `path` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readFromFile(path: *const c_char, append: bool) {
    // SAFETY: the caller's contract.
    let path = unsafe { text_bytes(path) };
    with_boundary(|boundary| {
        if let Ok(file) = std::fs::read(path_of(path)) {
            let code_table = boundary.engine.options.code_table;
            boundary.engine.macros.import(&file, append, code_table);
        }
    });
}

fn path_of(path: &[u8]) -> &std::path::Path {
    use std::os::unix::ffi::OsStrExt;
    std::path::Path::new(std::ffi::OsStr::from_bytes(path))
}

/// Replaces the language saved for each app by saved data.
///
/// # Safety
/// `pData` points at `size` bytes, or `size` is not positive.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn initSmartSwitchKey(pData: *const u8, size: c_int) {
    // SAFETY: the caller's contract.
    let data = unsafe { bytes(pData, size.max(0) as usize) };
    with_boundary(|boundary| boundary.smart_switch.load(data));
}

/// The language of each app as data to save, valid until the next call. `size` gets its length.
///
/// # Safety
/// `size` is null or points at a `size_t` to write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getSmartSwitchKeySaveData(size: *mut usize) -> *const u8 {
    let data = with_boundary(|boundary| {
        boundary.smart_switch_save_data = boundary.smart_switch.save_data();
        (
            boundary.smart_switch_save_data.as_ptr(),
            boundary.smart_switch_save_data.len(),
        )
    });
    let (data, length) = data.unwrap_or((std::ptr::null(), 0));
    // SAFETY: the caller's contract.
    unsafe { write_size(size, length) };
    data
}

/// The value saved for the app. An app seen for the first time gets `currentInputMethod` and the
/// answer is -1.
///
/// # Safety
/// `bundleId` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getAppInputMethodStatus(bundleId: *const c_char, currentInputMethod: c_int) -> c_int {
    // SAFETY: the caller's contract.
    let bundle_id = unsafe { text_bytes(bundleId) };
    with_boundary(|boundary| {
        boundary
            .smart_switch
            .app_input_method_status(bundle_id, currentInputMethod)
    })
    .unwrap_or(-1)
}

/// # Safety
/// `bundleId` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn setAppInputMethodStatus(bundleId: *const c_char, language: c_int) {
    // SAFETY: the caller's contract.
    let bundle_id = unsafe { text_bytes(bundleId) };
    with_boundary(|boundary| boundary.smart_switch.set_app_input_method_status(bundle_id, language));
}

/// Converts text between code tables and cases, as the `convertTool` settings say. The result is
/// valid until the next call; null when the engine gave no answer. Bytes that are not UTF-8 come
/// back as U+FFFD.
///
/// # Safety
/// `sourceString` is a C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convertUtil(sourceString: *const c_char) -> *const c_char {
    // SAFETY: the caller's contract.
    let source = unsafe { text_bytes(sourceString) };
    with_boundary(|boundary| {
        boundary.converted_text = c_string(&convert_options().convert(source));
        boundary.converted_text.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

/// Loads the list of English words: one per line, lowercase a-z.
///
/// # Safety
/// `pData` points at `size` bytes, or `size` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn initEnglishWords(pData: *const c_char, size: usize) {
    // SAFETY: the caller's contract.
    let data = unsafe { bytes(pData.cast(), size) };
    with_boundary(|boundary| boundary.engine.words.load_english_words(data));
}

/// Loads the list of Vietnamese syllables: one per line, spelled as `write_spelling` spells a word.
///
/// # Safety
/// `pData` points at `size` bytes, or `size` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn initVietnameseSyllables(pData: *const c_char, size: usize) {
    // SAFETY: the caller's contract.
    let data = unsafe { bytes(pData.cast(), size) };
    with_boundary(|boundary| boundary.engine.words.load_vietnamese_syllables(data));
}
