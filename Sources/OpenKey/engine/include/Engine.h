//
//  Engine.h
//  OpenKey
//
//  The typing engine as the app sees it. The engine is the Rust crate in this folder, built as
//  libopenkey_engine.a, and src/ffi.rs holds the other side of everything declared here.
//  Nothing checks the two sides against each other: change them together.
//
//  Call the engine from one thread. A call made while another one is inside the engine
//  does nothing: it returns NULL, 0 or false, and vKeyHookState keeps the previous answer.
//

#ifndef Engine_h
#define Engine_h

#include <stdbool.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef unsigned char Byte;
typedef unsigned char Uint8;
typedef unsigned short Uint16;
typedef unsigned int Uint32;

#define MAX_BUFF 32

typedef enum vKeyEvent {
    Keyboard,
    Mouse
} vKeyEvent;

typedef enum vKeyEventState {
    KeyDown,
    KeyUp,
    MouseDown,
    MouseUp
} vKeyEventState;

typedef enum vKeyInputType {
    vTelex = 0,
    vVNI,
    vSimpleTelex1,
    vSimpleTelex2
} vKeyInputType;

typedef enum HoolCodeState {
    vDoNothing = 0, //do not do anything
    vWillProcess, //will reverse
    vBreakWord, //start new
    vRestore, //restore character to old char
    vReplaceMaro, //replace by macro
    vRestoreAndStartNewSession, //special flag: use for restore key if invalid word with break character (, . ")
} HoolCodeState;

typedef enum LanguageSwitch {
    vKeepLanguage = 0,
    vSwitchToEnglish,
    vSwitchToVietnamese
} LanguageSwitch;

typedef struct vKeyHookState {
    /* A HoolCodeState. The engine never answers vBreakWord. */
    Byte code;
    Byte backspaceCount;
    Byte newCharCount;
    
    /**
     * 1: Word Break
     * 2: Delete key
     * 3: Normal key
     * 4: Should not send empty character
     */
    Byte extCode;
    
    Uint32 charData[MAX_BUFF]; //new character will be put in queue
    
    //the text of a macro, valid until the next call of the engine. Lower the count to drop
    //characters from the end
    const Uint32* macroData;
    size_t macroDataCount;
    
    //A LanguageSwitch: the language of the next key
    Byte languageSwitch;
} vKeyHookState;

//key codes the app names
#define KEY_V                                   9
#define KEY_LEFT                                123

//bits of a character in charData and macroData
#define CAPS_MASK                               0x10000
#define CHAR_CODE_MASK                          0x2000000
#define PURE_CHARACTER_MASK                     0x80000000

#define IS_DOUBLE_CODE(code) (code == 2 || code == 3)

#ifndef LOBYTE
#define LOBYTE(data) (data & 0xFF)
#endif // !LOBYTE
#ifndef HIBYTE
#define HIBYTE(data) ((data>>8) & 0xFF)
#endif // !HIBYTE

#define GET_SWITCH_KEY(data) (data & 0xFF)
#define HAS_CONTROL(data) ((data & 0x100) ? 1 : 0)
#define HAS_OPTION(data) ((data & 0x200) ? 1 : 0)
#define HAS_COMMAND(data) ((data & 0x400) ? 1 : 0)
#define HAS_SHIFT(data) ((data & 0x800) ? 1 : 0)
#define GET_BOOL(data) (data ? 1 : 0)
#define HAS_BEEP(data) (data & 0x8000)

//
// Settings the engine reads, defined in src/ffi.rs
//

/*
 * 0: Telex
 * 1: VNI
 */
extern int vInputType;

/**
 * 0: No
 * 1: Yes
 */
extern int vFreeMark;

/*
 * 0: Unicode
 * 1: TCVN3 (ABC)
 * 2: VNI-Windows
 */
extern int vCodeTable;

/**
 * 0: No
 * 1: Yes
 */
extern int vCheckSpelling;

/*
 * 0: òa, úy
 * 1: oà uý
*/
extern int vUseModernOrthography;

/**
 * 0: No
 * 1: Yes
 * (cc=ch, gg=gi, kk=kh, nn=ng, qq=qu, pp=ph, tt=th, uu=ươ)
 */
extern int vQuickTelex;

/**
 * Work together with vCheckSpelling
 * 0: No
 * 1: Yes
 *
 */
extern int vRestoreIfWrongSpelling;

/**
 * Macro on or off
 */
extern int vUseMacro;

/**
 * Ex: define: btw -> by the way
 * Type: `Btw` -> `By the way`
 * Type: `BTW` -> `BY THE WAY`
 */
extern int vAutoCapsMacro;

/**
 * Auto write upper case character for first letter.
 * 0: No
 * 1: Yes
 */
extern int vUpperCaseFirstChar;

/**
 * Allow write word with consonant Z, F, W, J
 * 0: No
 * 1: Yes
 */
extern int vAllowConsonantZFWJ;

/**
 * 0: No; 1: Yes
 * f -> ph: fanh -> phanh,...
 * j ->gi: jang -> giang,...
 * w ->qu: wen -> quen,...
 */
extern int vQuickStartConsonant;

/**
 * 0: No; 1: Yes
 * g -> ng: hag -> hang,...
 * h -> nh: vih -> vinh,...
 * k -> ch: bak -> bach,...
 */
extern int vQuickEndConsonant;

/**
 * 0: No; 1: Yes
 * Esc gives the current word back as it was typed: thí -> this
 */
extern int vRestoreOnEsc;

/**
 * 0: No; 1: Yes
 * Give an English word back when the word ends: dât -> data. Needs initEnglishWords and
 * initVietnameseSyllables. Two Backspaces bring back a Vietnamese word replaced by mistake: is -> í
 */
extern int vRestoreEnglishWord;

/**
 * 0: No; 1: Yes
 * Switch to Vietnamese when a word typed in English mode is Vietnamese (truowngf -> trường), and to
 * English after three English words in a row. The Vietnamese words right before it, with only
 * spaces between, are written in Vietnamese too, up to 30 keys in all (ys kieens -> ý kiến). Two
 * Backspaces undo a switch to Vietnamese.
 * Needs vRestoreEnglishWord; does nothing with VNI
 */
extern int vAutoSwitchLanguage;

//
// Settings only the app reads, defined in AppDelegate.m
//

/*
 * 0: English
 * 1: Vietnamese
 */
extern int vLanguage;

/*
 * first 8 bit: keycode
 * bit 8: Control on/off
 * bit 9: Option on/off
 * bit 10: Command on/off
 */
extern int vSwitchKeyStatus;

/*
 * Fix recommend browser's address, excel,...
 * 0: No
 * 1: Yes
 */
extern int vFixRecommendBrowser;

/**
 * Still use macro if you are in english mode
 */
extern int vUseMacroInEnglishMode;

/**
 * auto switch language when switch app
 * 0: No
 * 1: Yes
 */
extern int vUseSmartSwitchKey;

/**
 * Temporarily turn off spell checking with Ctrl key
 * 0: No
 * 1: Yes
 */
extern int vTempOffSpelling;

/**
 * 0: No; 1: Yes
 * Auto remember table code for each application
 */
extern int vRememberCode;

/**
 * 0: No; 1: Yes
 * Turn off Vietnamese when typing in another language.
 */
extern int vOtherLanguage;

/**
 * 0: No; 1: Yes
 * Temporarily turn off OpenKey by hot key (Command)
 */
extern int vTempOffOpenKey;

//
// Typing
//

/**
 * Call this function first to receive data pointer
 */
vKeyHookState* vKeyInit(void);

/**
 * MAIN entry point for each key
 * event: mouse or keyboard event
 * state: additional state for event
 * data: key code
 * capsStatus: 1 when Shift is down, 2 when Caps Lock is on, else 0
 * otherControlKey: ctrl, option,... is pressing
 */
void vKeyHandleEvent(vKeyEvent event, vKeyEventState state, Uint16 data, Uint8 capsStatus, bool otherControlKey);

/**
 * Start a new word
 */
void startNewSession(void);

/**
 * do some task in english mode (use for macro)
 */
void vEnglishMode(vKeyEventState state, Uint16 data, bool isCaps, bool otherControlKey);

/**
 * A key typed in English mode, for vAutoSwitchLanguage. Call it after vEnglishMode, and act on the
 * answer as after vKeyHandleEvent. The characters to delete are the keys as they were typed
 */
void vEnglishKey(Uint16 data, Uint8 capsStatus, bool otherControlKey);

/**
 * Call after the user switched the language. The next word typed in English mode stays as it is,
 * unless a Vietnamese one follows
 */
void vLanguageChosenByUser(void);

/**
 * temporarily turn off spell checking
 */
void vTempOffSpellChecking(void);

/**
 * reset spelling value
 */
void vSetCheckSpelling(void);

/**
 * temporarily turn off OpenKey engine
 */
void vTempOffEngine(bool off);

/**
 * The character a key types, 0 when the key (with its CAPS_MASK) types none
 */
Uint16 keyCodeToCharacter(Uint32 keyCode);

/**
 * The marks of the "Unicode compound" code table, in the order of the mark keys
 */
extern const Uint16 _unicodeCompoundMark[5];

/**
 * Load the lists: one entry per line. Until they are loaded no word is known.
 * English entries are lowercase a-z, with "!" after a word that wins over a Vietnamese syllable
 * typed with the same keys (of! -> of, not ò); a Vietnamese entry spells its syllable in ASCII: "^" follows
 * a letter with a hat or đ, "+" follows ư, ơ and ă, and the number of the mark ends it (được -> d^u+o+c5)
 */
void initEnglishWords(const char* pData, size_t size);
void initVietnameseSyllables(const char* pData, size_t size);

//
// Macro
//

/**
 * Call when you need to load macro data from disk
 */
void initMacroMap(const Byte* pData, int size);

/**
 * Load saved macro data and keep the macros in memory: a macro that is in both keeps its content
 */
void mergeMacroMap(const Byte* pData, int size);

/**
 * convert all macro data to save on disk. The data is valid until the next call; NULL when the
 * engine gave no answer
 */
const Byte* getMacroSaveData(size_t* size);

/**
 * Set by the app to fill in the parts of a macro that change on each use, such as the date.
 * Gets the saved content, returns the text to type, which must stay valid until the next call
 */
extern const char* (*macroContentExpander)(const char* content);

/**
 * check has this macro or not
 */
bool hasMacro(const char* macroText);

/**
 * Get all macro to show on macro table, in the order they are saved.
 * A text is valid until the next call of the same function; NULL when the index is past the end
 */
size_t macroCount(void);
const char* macroTextAt(size_t index);
const char* macroContentAt(size_t index);

/**
 * add new macro to memory, or change the content of the one with this text
 */
void addMacro(const char* macroText, const char* macroContent);

/**
 * delete macro from memory
 */
bool deleteMacro(const char* macroText);

/**
 * When table code changed, we have to call this function to reload all macroContentCode
 */
void onTableCodeChange(void);

/**
 * Save all macro data to disk
 */
void saveToFile(const char* path);

/**
 * Load macro data from disk
 */
void readFromFile(const char* path, bool append);

//
// Smart switch key
//

void initSmartSwitchKey(const Byte* pData, int size);

/**
 * convert all data to save on disk. The data is valid until the next call; NULL when the engine
 * gave no answer
 */
const Byte* getSmartSwitchKeySaveData(size_t* size);

/**
 * find and get language input method, if don't has set @currentInputMethod value for this app
 * return:
 * -1: don't have this bundleId
 * 0: English
 * 1: Vietnamese
 */
int getAppInputMethodStatus(const char* bundleId, int currentInputMethod);

/**
 * Set default language for this @bundleId
 */
void setAppInputMethodStatus(const char* bundleId, int language);

//
// Convert tool
//

extern bool convertToolToAllCaps;
extern bool convertToolToAllNonCaps;
extern bool convertToolToCapsFirstLetter;
extern bool convertToolToCapsEachWord;
extern bool convertToolRemoveMark;
extern Uint8 convertToolFromCode;
extern Uint8 convertToolToCode;

/**
 * The converted text is valid until the next call; NULL when the engine gave no answer
 */
const char* convertUtil(const char* sourceString);

#ifdef __cplusplus
}
#endif

#endif /* Engine_h */
