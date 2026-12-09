//
//  OpenKey.m
//  OpenKey
//
//  Created by Tuyen on 1/18/19.
//  Copyright © 2019 Tuyen Mai. All rights reserved.
//
#import <Cocoa/Cocoa.h>
#import <Carbon/Carbon.h>
#import <Foundation/Foundation.h>
#import "Engine.h"
#import "EngineBridge.h"
#import "AppDelegate.h"
#include <string>
#include <vector>

using namespace std;

#define FRONT_APP [[NSWorkspace sharedWorkspace] frontmostApplication].bundleIdentifier
#define OTHER_CONTROL_KEY (_flag & kCGEventFlagMaskCommand) || (_flag & kCGEventFlagMaskControl) || \
                            (_flag & kCGEventFlagMaskAlternate) || (_flag & kCGEventFlagMaskSecondaryFn) || \
                            (_flag & kCGEventFlagMaskNumericPad) || (_flag & kCGEventFlagMaskHelp)

#define DYNA_DATA(macro, pos) (macro ? pData->macroData[pos] : pData->charData[pos])
#define MAX_UNICODE_STRING  20
#define EMPTY_HOTKEY 0xFE0000FE
#define LOAD_DATA(VAR, KEY) VAR = (int)[[NSUserDefaults standardUserDefaults] integerForKey:@#KEY]

// Ignore code for Modifier keys and numpad
// Reference: https://eastmanreference.com/complete-list-of-applescript-key-codes
NSDictionary *keyStringToKeyCodeMap = @{
    // Characters from number row
    @"`": @50, @"~": @50, @"1": @18, @"!": @18, @"2": @19, @"@": @19, @"3": @20, @"#": @20, @"4": @21, @"$": @21,
    @"5": @23, @"%": @23, @"6": @22, @"^": @22, @"7": @26, @"&": @26, @"8": @28, @"*": @28, @"9": @25, @"(": @25,
    @"0": @29, @")": @29, @"-": @27, @"_": @27, @"=": @24, @"+": @24,
    // Characters from first keyboard row
    @"q": @12, @"w": @13, @"e": @14, @"r": @15, @"t": @17, @"y": @16, @"u": @32, @"i": @34, @"o": @31, @"p": @35,
    @"[": @33, @"{": @33, @"]": @30, @"}": @30, @"\\": @42, @"|": @42,
    // Characters from second keyboard row
    @"a": @0, @"s": @1, @"d": @2, @"f": @3, @"g": @5, @"h": @4, @"j": @38, @"k": @40, @"l": @37,
    @";": @41, @":": @41, @"'": @39, @"\"": @39,
    // Characters from second third row
    @"z": @6, @"x": @7, @"c": @8, @"v": @9, @"b": @11, @"n": @45, @"m": @46,
    @",": @43, @"<": @43, @".": @47, @">": @47, @"/": @44, @"?": @44
};

//stands for {clipboard} at the end of an expanded macro; a private use character, so no text contains it by accident
static const Uint16 CLIPBOARD_MARK = 0xF8FE;

static const char* expandMacroContent(const char* content) {
    if (strchr(content, '{') == NULL)
        return content;
    
    NSString* expanded = [NSString stringWithUTF8String:content];
    if (expanded == nil)
        return content;
    NSDateFormatter* formatter = [[NSDateFormatter alloc] init];
    formatter.locale = [NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"];
    formatter.dateFormat = @"dd/MM/yyyy";
    expanded = [expanded stringByReplacingOccurrencesOfString:@"{date}" withString:[formatter stringFromDate:[NSDate date]]];
    formatter.dateFormat = @"HH:mm";
    expanded = [expanded stringByReplacingOccurrencesOfString:@"{time}" withString:[formatter stringFromDate:[NSDate date]]];
    if ([expanded hasSuffix:@"{clipboard}"])
        expanded = [[expanded substringToIndex:expanded.length - @"{clipboard}".length] stringByAppendingString:[NSString stringWithCharacters:&CLIPBOARD_MARK length:1]];
    static string result; //the engine copies the text before it calls again
    result = expanded.UTF8String;
    return result.c_str();
}

extern "C" {
    //app which must sent special empty character
    NSArray* _niceSpaceApp = @[@"com.sublimetext.3",
                               @"com.sublimetext.2",
                             ];
    
    //app which error with unicode Compound
    NSArray* _unicodeCompoundApp = @[@"com.apple.",
                                     @"com.google.Chrome", @"com.brave.Browser",
                                     @"com.microsoft.edgemac.Dev", @"com.microsoft.edgemac.Beta", @"com.microsoft.Edge.Dev", @"com.microsoft.Edge"];
    NSArray* _recommendWorkaroundDisabledApp = @[@"com.apple.Spotlight"];
    
    CGEventSourceRef myEventSource = NULL;
    vKeyHookState* pData;
    CGEventRef eventBackSpaceDown;
    CGEventRef eventBackSpaceUp;
    UniChar _newChar, _newCharHi;
    CGEventRef _newEventDown, _newEventUp;
    CGKeyCode _keycode;
    CGEventFlags _flag, _lastFlag = 0, _privateFlag;
    CGEventTapProxy _proxy;

    //defined in OpenKeyManager.m
    extern void OpenKeyReEnableEventTap(void);
    
    Uint16 _newCharString[MAX_UNICODE_STRING];
    Uint16 _newCharSize;
    bool _willContinuteSending = false;
    
    vector<Uint16> _syncKey;
    
    Uint16 _uniChar[2];
    int _i, _j, _k;
    Uint32 _tempChar;
    bool _hasJustUsedHotKey = false;

    int _languageTemp = 0; //use for smart switch key
    
    NSString* _frontMostApp = @"UnknownApp";
    
    NSDictionary<NSString*, NSNumber*>* _appRules;
    int _frontAppRules = 0; //cached, because the callback needs it for every event
    
    void RequestNewSession();
    
    //unlike OnActiveAppChanged, runs whether or not smart switch key is on
    void OnFrontAppChanged() {
        NSString* frontApp = FRONT_APP;
        int rules = frontApp != nil ? _appRules[frontApp].intValue : 0;
        //like any switch between Vietnamese and English. Other app changes keep the session: this
        //notification can arrive after the first keys of a word typed in the new app
        if ((rules ^ _frontAppRules) & APP_RULE_ALWAYS_ENGLISH)
            RequestNewSession();
        _frontAppRules = rules;
    }
    
    void OnAppRulesChanged() {
        _appRules = [[NSUserDefaults standardUserDefaults] dictionaryForKey:@"appRules"];
        OnFrontAppChanged();
    }
    
    bool IsFrontAppAlwaysEnglish() {
        return _frontAppRules & APP_RULE_ALWAYS_ENGLISH;
    }
    
    bool shouldSendKeyStepByStep() {
        return vSendKeyStepByStep || (_frontAppRules & APP_RULE_SEND_KEY_STEP_BY_STEP);
    }
    
    NSData* readWordList(NSString* name) {
        return [NSData dataWithContentsOfURL:[[NSBundle mainBundle] URLForResource:name withExtension:@"txt"]];
    }
    
    void OnRestoreEnglishWordChanged() {
        static bool isLoaded = false;
        if (!vRestoreEnglishWord || isLoaded)
            return;
        NSData* englishWords = readWordList(@"EnglishWords");
        NSData* vietnameseSyllables = readWordList(@"VietnameseSyllables");
        initVietnameseSyllables((const char*)vietnameseSyllables.bytes, vietnameseSyllables.length);
        initEnglishWords((const char*)englishWords.bytes, englishWords.length);
        isLoaded = true;
    }
    
    void OpenKeyInit() {
        //load saved data
        vFreeMark = 0;//(int)[[NSUserDefaults standardUserDefaults] integerForKey:@"FreeMark"];
        LOAD_DATA(vCodeTable, CodeTable); if (vCodeTable < 0) vCodeTable = 0;
        LOAD_DATA(vCheckSpelling, Spelling);
        LOAD_DATA(vQuickTelex, QuickTelex);
        LOAD_DATA(vUseModernOrthography, ModernOrthography);
        LOAD_DATA(vRestoreIfWrongSpelling, RestoreIfInvalidWord);
        LOAD_DATA(vFixRecommendBrowser, FixRecommendBrowser);
        LOAD_DATA(vUseMacro, UseMacro);
        LOAD_DATA(vUseMacroInEnglishMode, UseMacroInEnglishMode);
        LOAD_DATA(vAutoCapsMacro, vAutoCapsMacro);
        LOAD_DATA(vSendKeyStepByStep, SendKeyStepByStep);
        LOAD_DATA(vUseSmartSwitchKey, UseSmartSwitchKey);
        LOAD_DATA(vUpperCaseFirstChar, UpperCaseFirstChar);
        
        LOAD_DATA(vTempOffSpelling, vTempOffSpelling);
        LOAD_DATA(vAllowConsonantZFWJ, vAllowConsonantZFWJ);
        LOAD_DATA(vQuickEndConsonant, vQuickEndConsonant);
        LOAD_DATA(vQuickStartConsonant, vQuickStartConsonant);
        LOAD_DATA(vRememberCode, vRememberCode);
        LOAD_DATA(vOtherLanguage, vOtherLanguage);
        LOAD_DATA(vTempOffOpenKey, vTempOffOpenKey);
        LOAD_DATA(vRestoreOnEsc, vRestoreOnEsc);
        LOAD_DATA(vRestoreEnglishWord, vRestoreEnglishWord);
        OnRestoreEnglishWordChanged();
        LOAD_DATA(vAutoSwitchLanguage, vAutoSwitchLanguage);
        OnAppRulesChanged();
        
        LOAD_DATA(vFixChromiumBrowser, vFixChromiumBrowser);
        
        LOAD_DATA(vPerformLayoutCompat, vPerformLayoutCompat);
        
        myEventSource = CGEventSourceCreate(kCGEventSourceStatePrivate);
        pData = (vKeyHookState*)vKeyInit();

        eventBackSpaceDown = CGEventCreateKeyboardEvent (myEventSource, 51, true);
        eventBackSpaceUp = CGEventCreateKeyboardEvent (myEventSource, 51, false);
        
        //init and load macro data
        NSUserDefaults *prefs = [NSUserDefaults standardUserDefaults];
        NSData *data = [prefs objectForKey:@"macroData"];
        initMacroMap((Byte*)data.bytes, (int)data.length);
        macroContentExpander = expandMacroContent;
        
        //init and load smart switch key data
        data = [prefs objectForKey:@"smartSwitchKey"];
        initSmartSwitchKey((Byte*)data.bytes, (int)data.length);
        
        //init convert tool
        convertToolDontAlertWhenCompleted = ![prefs boolForKey:@"convertToolDontAlertWhenCompleted"];
        convertToolToAllCaps = [prefs boolForKey:@"convertToolToAllCaps"];
        convertToolToAllNonCaps = [prefs boolForKey:@"convertToolToAllNonCaps"];
        convertToolToCapsFirstLetter = [prefs boolForKey:@"convertToolToCapsFirstLetter"];
        convertToolToCapsEachWord = [prefs boolForKey:@"convertToolToCapsEachWord"];
        convertToolRemoveMark = [prefs boolForKey:@"convertToolRemoveMark"];
        convertToolFromCode = [prefs integerForKey:@"convertToolFromCode"];
        convertToolToCode = [prefs integerForKey:@"convertToolToCode"];
        convertToolHotKey = (int)[prefs integerForKey:@"convertToolHotKey"];
        if (convertToolHotKey == 0) {
            convertToolHotKey = EMPTY_HOTKEY;
        }
    }
    
    void RequestNewSession() {
        //send event signal to Engine
        vKeyHandleEvent(vKeyEvent::Mouse, vKeyEventState::MouseDown, 0, 0, false);
        
        if (IS_DOUBLE_CODE(vCodeTable)) { //VNI
            _syncKey.clear();
        }
    }
    
    void queryFrontMostApp() {
        if ([[[NSWorkspace sharedWorkspace] frontmostApplication].bundleIdentifier compare:OPENKEY_BUNDLE] != 0) {
            _frontMostApp = [[NSWorkspace sharedWorkspace] frontmostApplication].bundleIdentifier;
            if (_frontMostApp == nil)
                _frontMostApp = [[NSWorkspace sharedWorkspace] frontmostApplication].localizedName != nil ?
                [[NSWorkspace sharedWorkspace] frontmostApplication].localizedName : @"UnknownApp";
        }
    }
    
    NSString* ConvertUtil(NSString* str) {
        //NULL means the engine gave no answer
        const char* converted = convertUtil([str UTF8String]);
        return converted != NULL ? [NSString stringWithUTF8String:converted] : nil;
    }
    
    BOOL containUnicodeCompoundApp(NSString* topApp) {
        if (topApp == nil) return false;
        for (_j = 0; _j < [_unicodeCompoundApp count]; _j++) {
            if ([topApp hasPrefix:[_unicodeCompoundApp objectAtIndex:_j]] || [[_unicodeCompoundApp objectAtIndex:_j] isEqualToString:topApp])
                return true;
        }
        return false;
    }

    BOOL isSpotlightWindow(NSDictionary* window) {
        if ([window[(__bridge NSString *)kCGWindowOwnerName] isEqualToString:@"Spotlight"])
            return true;
        //on macOS 27 the search field belongs to Siri, which also has normal windows at layer 0
        if ([window[(__bridge NSString *)kCGWindowLayer] intValue] == 0)
            return false;
        pid_t owner = [window[(__bridge NSString *)kCGWindowOwnerPID] intValue];
        return [[NSRunningApplication runningApplicationWithProcessIdentifier:owner].bundleIdentifier isEqualToString:@"com.apple.campo"];
    }

    //runs for every key that changes the text. Asking for the owners of the windows is the slow part,
    //so it is only done when the windows on screen are not the same as last time
    BOOL isSpotlightVisible() {
        static CFArrayRef lastWindowIDs = NULL;
        static BOOL isVisible = false;
        
        CFArrayRef windowIDs = CGWindowListCreate(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID);
        if (windowIDs == NULL)
            return false;
        if (lastWindowIDs != NULL && CFEqual(windowIDs, lastWindowIDs)) {
            CFRelease(windowIDs);
            return isVisible;
        }
        if (lastWindowIDs != NULL)
            CFRelease(lastWindowIDs);
        lastWindowIDs = NULL;
        
        isVisible = false;
        NSArray *windows = CFBridgingRelease(CGWindowListCreateDescriptionFromArray(windowIDs));
        for (NSDictionary *window in windows) {
            if (isSpotlightWindow(window)) {
                isVisible = true;
                break;
            }
        }
        if (windows != nil)
            lastWindowIDs = windowIDs;
        else
            CFRelease(windowIDs); //ask again for the next key
        return isVisible;
    }

    BOOL shouldUseRecommendWorkaround(NSString* topApp, BOOL isInSpotlight) {
        if (!vFixRecommendBrowser) return false;
        if (isInSpotlight) return false;
        if (topApp == nil) return true;
        return ![_recommendWorkaroundDisabledApp containsObject:topApp];
    }

    BOOL shouldUseSelectionReplacement(NSString* topApp, BOOL isInSpotlight) {
        return isInSpotlight || [_recommendWorkaroundDisabledApp containsObject:topApp];
    }
    
    void saveSmartSwitchKeyData() {
        size_t size;
        const Byte* savedData = getSmartSwitchKeySaveData(&size);
        //NULL means the engine gave no answer; saving that would erase the saved apps
        if (savedData == NULL)
            return;
        NSData* _data = [NSData dataWithBytes:savedData length:size];
        NSUserDefaults *prefs = [NSUserDefaults standardUserDefaults];
        [prefs setObject:_data forKey:@"smartSwitchKey"];
    }
    
    void OnActiveAppChanged() { //use for smart switch key; improved on Sep 28th, 2019
        queryFrontMostApp();
        _languageTemp = getAppInputMethodStatus(_frontMostApp.UTF8String, vLanguage | (vCodeTable << 1));
        if ((_languageTemp & 0x01) != vLanguage) { //for input method
            if (_languageTemp != -1) {
                vLanguage = _languageTemp;
                [appDelegate onImputMethodChanged:NO];
                startNewSession();
            } else {
                saveSmartSwitchKeyData();
            }
        }
        if (vRememberCode && (_languageTemp >> 1) != vCodeTable) { //for remember table code feature
            if (_languageTemp != -1) {
                [appDelegate onCodeTableChanged:(_languageTemp >> 1)];
            } else {
                saveSmartSwitchKeyData();
            }
        }
    }
    
    void OnTableCodeChange() {
        onTableCodeChange();
        if (vRememberCode) {
            queryFrontMostApp();
            setAppInputMethodStatus(_frontMostApp.UTF8String, vLanguage | (vCodeTable << 1));
            saveSmartSwitchKeyData();
        }
    }
    
    //the user switched the language, with the hot key or in the menu
    void OnInputMethodChanged() {
        vLanguageChosenByUser();
        if (vUseSmartSwitchKey) {
            queryFrontMostApp();
            setAppInputMethodStatus(_frontMostApp.UTF8String, vLanguage | (vCodeTable << 1));
            saveSmartSwitchKeyData();
        }
    }
    
    void OnSpellCheckingChanged() {
        vSetCheckSpelling();
    }
    
    void InsertKeyLength(const Uint8& len) {
        _syncKey.push_back(len);
    }
    
    void SendPureCharacter(const Uint16& ch) {
        _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
        _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
        CGEventKeyboardSetUnicodeString(_newEventDown, 1, &ch);
        CGEventKeyboardSetUnicodeString(_newEventUp, 1, &ch);
        CGEventTapPostEvent(_proxy, _newEventDown);
        CGEventTapPostEvent(_proxy, _newEventUp);
        CFRelease(_newEventDown);
        CFRelease(_newEventUp);
        if (IS_DOUBLE_CODE(vCodeTable)) {
            InsertKeyLength(1);
        }
    }
    
    void SendKeyCode(Uint32 data) {
        _newChar = (Uint16)data;
        if (!(data & CHAR_CODE_MASK)) {
            if (IS_DOUBLE_CODE(vCodeTable)) //VNI
                InsertKeyLength(1);
            
            _newEventDown = CGEventCreateKeyboardEvent(myEventSource, _newChar, true);
            _newEventUp = CGEventCreateKeyboardEvent(myEventSource, _newChar, false);
            _privateFlag = CGEventGetFlags(_newEventDown);
            
            if (data & CAPS_MASK) {
                _privateFlag |= kCGEventFlagMaskShift;
            } else {
                _privateFlag &= ~kCGEventFlagMaskShift;
            }
            _privateFlag |= kCGEventFlagMaskNonCoalesced;
            
            CGEventSetFlags(_newEventDown, _privateFlag);
            CGEventSetFlags(_newEventUp, _privateFlag);
            CGEventTapPostEvent(_proxy, _newEventDown);
            CGEventTapPostEvent(_proxy, _newEventUp);
        } else {
            if (vCodeTable == 0) { //unicode 2 bytes code
                _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
                _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
                CGEventKeyboardSetUnicodeString(_newEventDown, 1, &_newChar);
                CGEventKeyboardSetUnicodeString(_newEventUp, 1, &_newChar);
                CGEventTapPostEvent(_proxy, _newEventDown);
                CGEventTapPostEvent(_proxy, _newEventUp);
            } else if (vCodeTable == 1 || vCodeTable == 2 || vCodeTable == 4) { //others such as VNI Windows, TCVN3: 1 byte code
                _newCharHi = HIBYTE(_newChar);
                _newChar = LOBYTE(_newChar);
                
                _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
                _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
                CGEventKeyboardSetUnicodeString(_newEventDown, 1, &_newChar);
                CGEventKeyboardSetUnicodeString(_newEventUp, 1, &_newChar);
                CGEventTapPostEvent(_proxy, _newEventDown);
                CGEventTapPostEvent(_proxy, _newEventUp);
                if (_newCharHi > 32) {
                    if (vCodeTable == 2) //VNI
                        InsertKeyLength(2);
                    CFRelease(_newEventDown);
                    CFRelease(_newEventUp);
                    _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
                    _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
                    CGEventKeyboardSetUnicodeString(_newEventDown, 1, &_newCharHi);
                    CGEventKeyboardSetUnicodeString(_newEventUp, 1, &_newCharHi);
                    CGEventTapPostEvent(_proxy, _newEventDown);
                    CGEventTapPostEvent(_proxy, _newEventUp);
                } else {
                    if (vCodeTable == 2) //VNI
                        InsertKeyLength(1);
                }
            } else if (vCodeTable == 3) { //Unicode Compound
                _newCharHi = (_newChar >> 13);
                _newChar &= 0x1FFF;
                _uniChar[0] = _newChar;
                _uniChar[1] = _newCharHi > 0 ? (_unicodeCompoundMark[_newCharHi - 1]) : 0;
                InsertKeyLength(_newCharHi > 0 ? 2 : 1);
                _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
                _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
                CGEventKeyboardSetUnicodeString(_newEventDown, (_newCharHi > 0 ? 2 : 1), _uniChar);
                CGEventKeyboardSetUnicodeString(_newEventUp, (_newCharHi > 0 ? 2 : 1), _uniChar);
                CGEventTapPostEvent(_proxy, _newEventDown);
                CGEventTapPostEvent(_proxy, _newEventUp);
            }
        }
        CFRelease(_newEventDown);
        CFRelease(_newEventUp);
    }
    
    void SendEmptyCharacter() {
        if (IS_DOUBLE_CODE(vCodeTable)) //VNI or Unicode Compound
            InsertKeyLength(1);
        
        _newChar = 0x202F; //empty char
        if ([_niceSpaceApp containsObject:FRONT_APP]) {
            _newChar = 0x200C; //Unicode character with empty space
        }
        
        _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
        _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
        CGEventKeyboardSetUnicodeString(_newEventDown, 1, &_newChar);
        CGEventKeyboardSetUnicodeString(_newEventUp, 1, &_newChar);
        CGEventTapPostEvent(_proxy, _newEventDown);
        CGEventTapPostEvent(_proxy, _newEventUp);
        CFRelease(_newEventDown);
        CFRelease(_newEventUp);
    }
    
    void SendVirtualKey(const Byte& vKey) {
        CGEventRef eventVkeyDown = CGEventCreateKeyboardEvent (myEventSource, vKey, true);
        CGEventRef eventVkeyUp = CGEventCreateKeyboardEvent (myEventSource, vKey, false);
        
        CGEventTapPostEvent(_proxy, eventVkeyDown);
        CGEventTapPostEvent(_proxy, eventVkeyUp);
        
        CFRelease(eventVkeyDown);
        CFRelease(eventVkeyUp);
    }

    void SendBackspace() {
        CGEventTapPostEvent(_proxy, eventBackSpaceDown);
        CGEventTapPostEvent(_proxy, eventBackSpaceUp);
        
        //empty for the last key of a whole word in a Chromium browser, where SendShiftAndLeftArrow
        //took one length more
        if (IS_DOUBLE_CODE(vCodeTable) && !_syncKey.empty()) { //VNI or Unicode Compound
            if (_syncKey.back() > 1) {
                if (!(vCodeTable == 3 && containUnicodeCompoundApp(FRONT_APP))) {
                    CGEventTapPostEvent(_proxy, eventBackSpaceDown);
                    CGEventTapPostEvent(_proxy, eventBackSpaceUp);
                }
            }
            _syncKey.pop_back();
        }
    }
    
    void SendShiftAndLeftArrow() {
        CGEventRef eventVkeyDown = CGEventCreateKeyboardEvent (myEventSource, KEY_LEFT, true);
        CGEventRef eventVkeyUp = CGEventCreateKeyboardEvent (myEventSource, KEY_LEFT, false);
        _privateFlag = CGEventGetFlags(eventVkeyDown);
        _privateFlag |= kCGEventFlagMaskShift;
        CGEventSetFlags(eventVkeyDown, _privateFlag);
        CGEventSetFlags(eventVkeyUp, _privateFlag);
        
        CGEventTapPostEvent(_proxy, eventVkeyDown);
        CGEventTapPostEvent(_proxy, eventVkeyUp);
        
        if (IS_DOUBLE_CODE(vCodeTable) && !_syncKey.empty()) { //VNI or Unicode Compound
            if (_syncKey.back() > 1) {
                if (!(vCodeTable == 3 && containUnicodeCompoundApp(FRONT_APP))) {
                    CGEventTapPostEvent(_proxy, eventVkeyDown);
                    CGEventTapPostEvent(_proxy, eventVkeyUp);
                }
            }
            _syncKey.pop_back();
        }
        CFRelease(eventVkeyDown);
        CFRelease(eventVkeyUp);
    }
    
    void SendCommandKey(const CGKeyCode& keyCode) {
        CGEventRef eventVkeyDown = CGEventCreateKeyboardEvent (myEventSource, keyCode, true);
        CGEventRef eventVkeyUp = CGEventCreateKeyboardEvent (myEventSource, keyCode, false);
        CGEventSetFlags(eventVkeyDown, kCGEventFlagMaskCommand);
        CGEventSetFlags(eventVkeyUp, kCGEventFlagMaskCommand);
        
        CGEventTapPostEvent(_proxy, eventVkeyDown);
        CGEventTapPostEvent(_proxy, eventVkeyUp);
        
        CFRelease(eventVkeyDown);
        CFRelease(eventVkeyUp);
    }
    
    //key code that types "v" on the current keyboard layout: on Dvorak, Command with the QWERTY position is another shortcut
    CGKeyCode getPasteKeyCode() {
        TISInputSourceRef source = TISCopyCurrentKeyboardLayoutInputSource();
        if (source == NULL)
            return KEY_V;
        CGKeyCode pasteKeyCode = KEY_V;
        CFDataRef layoutData = (CFDataRef)TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
        if (layoutData != NULL) {
            const UCKeyboardLayout* layout = (const UCKeyboardLayout*)CFDataGetBytePtr(layoutData);
            for (CGKeyCode keyCode = 0; keyCode < 50; keyCode++) {
                UInt32 deadKeyState = 0;
                UniCharCount length = 0;
                UniChar character = 0;
                //Command state, because "Dvorak - QWERTY ⌘" switches layout while Command is down
                UCKeyTranslate(layout, keyCode, kUCKeyActionDown, cmdKey >> 8, LMGetKbdType(),
                               kUCKeyTranslateNoDeadKeysMask, &deadKeyState, 1, &length, &character);
                if (length == 1 && character == 'v') {
                    pasteKeyCode = keyCode;
                    break;
                }
            }
        }
        CFRelease(source);
        return pasteKeyCode;
    }
    
    //false for Enter, Tab, arrows and shortcuts. After a restore these go on to the app as the original
    //event: a new one would lose the modifiers, and Shift + Enter would become Enter
    bool isPressedKeyPrintable() {
        return keyCodeToCharacter(_keycode) != 0 && !(OTHER_CONTROL_KEY);
    }
    
    //the pressed key with its Shift state; Caps Lock only changes letters
    Uint32 getPressedKeyData() {
        Uint16 character = keyCodeToCharacter(_keycode);
        bool isLetter = character >= 'a' && character <= 'z';
        bool isCaps = (_flag & kCGEventFlagMaskShift) || (isLetter && (_flag & kCGEventFlagMaskAlphaShift));
        return _keycode | (isCaps ? CAPS_MASK : 0);
    }
    
    void SendNewCharString(const bool& dataFromMacro=false, const Uint16& offset=0) {
        _j = 0;
        _newCharSize = dataFromMacro ? pData->macroDataCount : pData->newCharCount;
        _willContinuteSending = false;
        
        if (_newCharSize > 0) {
            for (_k = dataFromMacro ? offset : pData->newCharCount - 1 - offset;
                 dataFromMacro ? _k < pData->macroDataCount : _k >= 0;
                 dataFromMacro ? _k++ : _k--) {
                
                if (_j >= 16) {
                    _willContinuteSending = true;
                    break;
                }
                
                _tempChar = DYNA_DATA(dataFromMacro, _k);
                if (_tempChar & PURE_CHARACTER_MASK) {
                    _newCharString[_j++] = _tempChar;
                    if (IS_DOUBLE_CODE(vCodeTable)) {
                        InsertKeyLength(1);
                    }
                } else if (!(_tempChar & CHAR_CODE_MASK)) {
                    if (IS_DOUBLE_CODE(vCodeTable)) //VNI
                        InsertKeyLength(1);
                    _newCharString[_j++] = keyCodeToCharacter(_tempChar);
                } else {
                    if (vCodeTable == 0) {  //unicode 2 bytes code
                        _newCharString[_j++] = _tempChar;
                    } else if (vCodeTable == 1 || vCodeTable == 2 || vCodeTable == 4) { //others such as VNI Windows, TCVN3: 1 byte code
                        _newChar = _tempChar;
                        _newCharHi = HIBYTE(_newChar);
                        _newChar = LOBYTE(_newChar);
                        _newCharString[_j++] = _newChar;
                        
                        if (_newCharHi > 32) {
                            if (vCodeTable == 2) //VNI
                                InsertKeyLength(2);
                            _newCharString[_j++] = _newCharHi;
                            _newCharSize++;
                        } else {
                            if (vCodeTable == 2) //VNI
                                InsertKeyLength(1);
                        }
                    } else if (vCodeTable == 3) { //Unicode Compound
                        _newChar = _tempChar;
                        _newCharHi = (_newChar >> 13);
                        _newChar &= 0x1FFF;
                        
                        InsertKeyLength(_newCharHi > 0 ? 2 : 1);
                        _newCharString[_j++] = _newChar;
                        if (_newCharHi > 0) {
                            _newCharSize++;
                            _newCharString[_j++] = _unicodeCompoundMark[_newCharHi - 1];
                        }
                        
                    }
                }
            }//end for
        }
        
        if (!_willContinuteSending && (pData->code == vRestore || pData->code == vRestoreAndStartNewSession) && isPressedKeyPrintable()) { //if is restore
            _newCharSize++;
            _newCharString[_j++] = keyCodeToCharacter(getPressedKeyData());
            if (IS_DOUBLE_CODE(vCodeTable)) //Backspace takes this length back
                InsertKeyLength(1);
        }
        if (!_willContinuteSending && pData->code == vRestoreAndStartNewSession) {
            startNewSession();
        }
        
        _newEventDown = CGEventCreateKeyboardEvent(myEventSource, 0, true);
        _newEventUp = CGEventCreateKeyboardEvent(myEventSource, 0, false);
        CGEventKeyboardSetUnicodeString(_newEventDown, _willContinuteSending ? 16 : _newCharSize - offset, _newCharString);
        CGEventKeyboardSetUnicodeString(_newEventUp, _willContinuteSending ? 16 : _newCharSize - offset, _newCharString);
        CGEventTapPostEvent(_proxy, _newEventDown);
        CGEventTapPostEvent(_proxy, _newEventUp);
        CFRelease(_newEventDown);
        CFRelease(_newEventUp);

        if (_willContinuteSending) {
            SendNewCharString(dataFromMacro, dataFromMacro ? _k : 16);
        }
    }
            
    bool checkHotKey(int hotKeyData, bool checkKeyCode=true) {
        if ((hotKeyData & (~0x8000)) == EMPTY_HOTKEY)
            return false;
        if (HAS_CONTROL(hotKeyData) ^ GET_BOOL(_lastFlag & kCGEventFlagMaskControl))
            return false;
        if (HAS_OPTION(hotKeyData) ^ GET_BOOL(_lastFlag & kCGEventFlagMaskAlternate))
            return false;
        if (HAS_COMMAND(hotKeyData) ^ GET_BOOL(_lastFlag & kCGEventFlagMaskCommand))
            return false;
        if (HAS_SHIFT(hotKeyData) ^ GET_BOOL(_lastFlag & kCGEventFlagMaskShift))
            return false;
        if (checkKeyCode) {
            if (GET_SWITCH_KEY(hotKeyData) != _keycode)
                return false;
        }
        return true;
    }
    
    void switchLanguage() {
        if (IsFrontAppAlwaysEnglish()) {
            NSBeep();
            return;
        }
        if (vLanguage == 0)
            vLanguage = 1;
        else
            vLanguage = 0;
        if (HAS_BEEP(vSwitchKeyStatus))
            NSBeep();
        [appDelegate onImputMethodChanged:YES];
        startNewSession();
    }
    
    void handleMacro() {
        const BOOL isInSpotlight = isSpotlightVisible();
        
        //fix autocomplete
        if (shouldUseRecommendWorkaround(FRONT_APP, isInSpotlight)) {
            SendEmptyCharacter();
            pData->backspaceCount++;
        }
        
        if (shouldUseSelectionReplacement(FRONT_APP, isInSpotlight)) {
            for (int i = 0; i < pData->backspaceCount; i++) {
                SendShiftAndLeftArrow();
            }
            pData->backspaceCount = 0;
        }
        
        //send backspace
        if (pData->backspaceCount > 0) {
            for (int i = 0; i < pData->backspaceCount; i++) {
                SendBackspace();
            }
        }
        const bool endsWithClipboard = pData->macroDataCount > 0 && pData->macroData[pData->macroDataCount - 1] == (CLIPBOARD_MARK | PURE_CHARACTER_MASK);
        if (endsWithClipboard)
            pData->macroDataCount--;
        
        //send real data
        if (!shouldSendKeyStepByStep()) {
            if (pData->macroDataCount > 0)
                SendNewCharString(true);
        } else {
            for (int i = 0; i < pData->macroDataCount; i++) {
                if (pData->macroData[i] & PURE_CHARACTER_MASK) {
                    SendPureCharacter(pData->macroData[i]);
                } else {
                    SendKeyCode(pData->macroData[i]);
                }
            }
        }
        
        if (endsWithClipboard) {
            //the focused app pastes the clipboard itself, because macOS asks the user before it lets
            //OpenKey read it, and that question would block the event tap. The pressed key is dropped:
            //apps built on Chromium paste late, so a space would land before the pasted text and
            //Return would send a chat message without it
            SendCommandKey(getPasteKeyCode());
            RequestNewSession(); //the engine does not know the pasted text, so it must not edit it
        } else {
            SendKeyCode(getPressedKeyData());
        }
    }

    //types the answer of the engine. Returns true when the pressed key has to go on to the app
    bool SendEngineAnswer() {
        const BOOL isInSpotlight = isSpotlightVisible();
        
        //fix autocomplete
        if (shouldUseRecommendWorkaround(FRONT_APP, isInSpotlight) && pData->extCode != 4) {
            if (vFixChromiumBrowser && [_unicodeCompoundApp containsObject:FRONT_APP]) {
                if (pData->backspaceCount > 0) {
                    SendShiftAndLeftArrow();
                    if (pData->backspaceCount == 1)
                        pData->backspaceCount--;
                }
            } else {
                SendEmptyCharacter();
                pData->backspaceCount++;
            
            }
        }

        if (shouldUseSelectionReplacement(FRONT_APP, isInSpotlight) && pData->backspaceCount > 0) {
            for (_i = 0; _i < pData->backspaceCount; _i++) {
                SendShiftAndLeftArrow();
            }
            pData->backspaceCount = 0;
        }
        
        //send backspace
        if (pData->backspaceCount > 0 && pData->backspaceCount < MAX_BUFF) {
            for (_i = 0; _i < pData->backspaceCount; _i++) {
                SendBackspace();
            }
        }
        
        //send new character
        if (!shouldSendKeyStepByStep()) {
            SendNewCharString();
        } else {
            if (pData->newCharCount > 0 && pData->newCharCount <= MAX_BUFF) {
                for (int i = pData->newCharCount - 1; i >= 0; i--) {
                    SendKeyCode(pData->charData[i]);
                }
            }
            if ((pData->code == vRestore || pData->code == vRestoreAndStartNewSession) && isPressedKeyPrintable()) {
                SendKeyCode(getPressedKeyData());
            }
            if (pData->code == vRestoreAndStartNewSession) {
                startNewSession();
            }
        }
        
        if ((pData->code == vRestore || pData->code == vRestoreAndStartNewSession) && !isPressedKeyPrintable()) {
            if (IS_DOUBLE_CODE(vCodeTable)) //same as the break key above
                _syncKey.clear();
            return true;
        }
        return false;
    }
    
    //"turn off Vietnamese when in other language" is on and the system types another language
    bool IsOffForSystemLanguage() {
        if (!vOtherLanguage)
            return false;
        TISInputSourceRef isource = TISCopyCurrentKeyboardInputSource();
        if (isource == NULL)
            return false;
        CFArrayRef languages = (CFArrayRef) TISGetInputSourceProperty(isource, kTISPropertyInputSourceLanguages);
        
        bool isOtherLanguage = false;
        if (languages != NULL && CFArrayGetCount(languages) > 0) {
            //owned by isource, must not be released here
            NSString *currentLanguage = (__bridge NSString *)CFArrayGetValueAtIndex(languages, 0);
            isOtherLanguage = ![currentLanguage isLike:@"en"];
        }
        CFRelease(isource);
        return isOtherLanguage;
    }
    
    //1 with Shift, 2 with Caps Lock
    Uint8 getCapsStatus() {
        return _flag & kCGEventFlagMaskShift ? 1 : (_flag & kCGEventFlagMaskAlphaShift ? 2 : 0);
    }
    
    //not saved for the app in front: "smart switch key" remembers what the user chose
    void FollowLanguageSwitch() {
        if (pData->languageSwitch == vKeepLanguage)
            return;
        if (vLanguage != (pData->languageSwitch == vSwitchToVietnamese))
            [appDelegate onImputMethodChanged:NO];
    }
    
    //English mode with the automatic language switch. Returns true when the event has to go on to the app
    bool HandleEnglishEvent(CGEventType type) {
        if (type == kCGEventKeyUp)
            return true;
        if (type != kCGEventKeyDown) {
            RequestNewSession();
            return true;
        }
        
        //a key of another system language types no Latin word, so it ends the word like a shortcut does
        const bool isOtherControlKey = OTHER_CONTROL_KEY;
        vEnglishKey(_keycode, getCapsStatus(), isOtherControlKey || IsOffForSystemLanguage());
        FollowLanguageSwitch();
        if (pData->code == vDoNothing)
            return true;
        if (IS_DOUBLE_CODE(vCodeTable)) //nothing counts the characters typed in English mode
            _syncKey.assign(pData->backspaceCount, 1);
        return SendEngineAnswer();
    }

    // TODO: Research API to convert character into CGKeyCode more elegantly!
    int ConvertKeyStringToKeyCode(NSString *keyString, CGKeyCode fallback) {
        // Infomation about capitalization (shift/caps) is already included
        // in the original CGEvent, only find out which position on keyboard a key is pressed
        NSString *lowercasedKeyString = [keyString lowercaseString];
        if (!lowercasedKeyString) {
            return fallback;
        }
        
        NSNumber *keycode = [keyStringToKeyCodeMap objectForKey:lowercasedKeyString];

        if (keycode) {
            return [keycode intValue];
        }
        return fallback;
    }

    // If conversion fails, return fallbackKeyCode
    CGKeyCode ConvertEventToKeyboadLayoutCompatKeyCode(CGEventRef keyEvent, CGKeyCode fallbackKeyCode) {
        NSEvent *kbLayoutCompatEvent = [NSEvent eventWithCGEvent:keyEvent];
        NSString *kbLayoutCompatKeyString = kbLayoutCompatEvent.charactersIgnoringModifiers;
        return ConvertKeyStringToKeyCode(kbLayoutCompatKeyString,
                                         fallbackKeyCode);
    }

    /**
     * MAIN HOOK entry, very important function.
     * MAIN Callback.
     */
    CGEventRef OpenKeyCallback(CGEventTapProxy proxy, CGEventType type, CGEventRef event, void *refcon) {
        //macOS turns the tap off if this callback misses its deadline (heavy system load)
        //or after certain user input, and tells us through these two pseudo event types.
        //Without re-enabling here, OpenKey silently stops converting until it is relaunched.
        if (type == kCGEventTapDisabledByTimeout || type == kCGEventTapDisabledByUserInput) {
            //keys and modifiers pressed while the tap was off never reached the engine,
            //so continuing the old word would delete the wrong characters
            RequestNewSession();
            _lastFlag = 0;
            OpenKeyReEnableEventTap();
            return event;
        }

        //dont handle my event
        if (CGEventGetIntegerValueField(event, kCGEventSourceStateID) == CGEventSourceGetSourceStateID(myEventSource)) {
            return event;
        }
        
        _flag = CGEventGetFlags(event);
        _keycode = (CGKeyCode)CGEventGetIntegerValueField(event, kCGKeyboardEventKeycode);
        
        if (type == kCGEventKeyDown && vPerformLayoutCompat) {
            // If conversion fail, use current keycode
           _keycode = ConvertEventToKeyboadLayoutCompatKeyCode(event, _keycode);
        }
        
        //switch language shortcut; convert hotkey
        if (type == kCGEventKeyDown) {
            if (GET_SWITCH_KEY(vSwitchKeyStatus) != _keycode && GET_SWITCH_KEY(convertToolHotKey) != _keycode) {
                _lastFlag = 0;
            } else {
                if (GET_SWITCH_KEY(vSwitchKeyStatus) == _keycode && checkHotKey(vSwitchKeyStatus, GET_SWITCH_KEY(vSwitchKeyStatus) != 0xFE)){
                    switchLanguage();
                    _lastFlag = 0;
                    _hasJustUsedHotKey = true;
                    return NULL;
                }
                if (GET_SWITCH_KEY(convertToolHotKey) == _keycode && checkHotKey(convertToolHotKey, GET_SWITCH_KEY(convertToolHotKey) != 0xFE)){
                    [appDelegate onQuickConvert];
                    _lastFlag = 0;
                    _hasJustUsedHotKey = true;
                    return NULL;
                }
            }
            _hasJustUsedHotKey = _lastFlag != 0;
        } else if (type == kCGEventFlagsChanged) {
            if (_lastFlag == 0 || _lastFlag < _flag) {
                _lastFlag = _flag;
            } else if (_lastFlag > _flag)  {
                //check switch
                if (checkHotKey(vSwitchKeyStatus, GET_SWITCH_KEY(vSwitchKeyStatus) != 0xFE)) {
                    _lastFlag = 0;
                    switchLanguage();
                    _hasJustUsedHotKey = true;
                    return NULL;
                }
                if (checkHotKey(convertToolHotKey, GET_SWITCH_KEY(convertToolHotKey) != 0xFE)) {
                    _lastFlag = 0;
                    [appDelegate onQuickConvert];
                    _hasJustUsedHotKey = true;
                    return NULL;
                }
                //check temporarily turn off spell checking
                if (vTempOffSpelling && !_hasJustUsedHotKey && _lastFlag & kCGEventFlagMaskControl) {
                    vTempOffSpellChecking();
                }
                if (vTempOffOpenKey && !_hasJustUsedHotKey && _lastFlag & kCGEventFlagMaskCommand) {
                    vTempOffEngine(true);
                }
                _lastFlag = 0;
                _hasJustUsedHotKey = false;
            }
        }

        // Also check correct event hooked
        if ((type != kCGEventKeyDown) && (type != kCGEventKeyUp) &&
            (type != kCGEventLeftMouseDown) && (type != kCGEventRightMouseDown) &&
            (type != kCGEventLeftMouseDragged) && (type != kCGEventRightMouseDragged))
            return event;
        
        _proxy = proxy;
        
        //If is in english mode
        if (vLanguage == 0 || IsFrontAppAlwaysEnglish()) {
            if (vUseMacro && vUseMacroInEnglishMode && type == kCGEventKeyDown) {
                vEnglishMode((type == kCGEventKeyDown ? vKeyEventState::KeyDown : vKeyEventState::MouseDown),
                             _keycode,
                             (_flag & kCGEventFlagMaskShift) || (_flag & kCGEventFlagMaskAlphaShift),
                             OTHER_CONTROL_KEY);
                
                if (pData->code == vReplaceMaro) { //handle macro in english mode
                    handleMacro();
                    return NULL;
                }
            }
            if (vAutoSwitchLanguage && !IsFrontAppAlwaysEnglish())
                return HandleEnglishEvent(type) ? event : NULL;
            return event;
        }
        
        //handle mouse
        if (type == kCGEventLeftMouseDown || type == kCGEventRightMouseDown || type == kCGEventLeftMouseDragged || type == kCGEventRightMouseDragged) {
            RequestNewSession();
            return event;
        }

        if (IsOffForSystemLanguage())
            return event;
        
        //handle keyboard
        if (type == kCGEventKeyDown) {
            //send event signal to Engine
            vKeyHandleEvent(vKeyEvent::Keyboard,
                            vKeyEventState::KeyDown,
                            _keycode,
                            getCapsStatus(),
                            OTHER_CONTROL_KEY);
            FollowLanguageSwitch();
            if (pData->code == vDoNothing) { //do nothing
                if (IS_DOUBLE_CODE(vCodeTable)) { //VNI
                    if (pData->extCode == 1) { //break key
                        _syncKey.clear();
                    } else if (pData->extCode == 2) { //delete key
                        if (_syncKey.size() > 0) {
                            if (_syncKey.back() > 1 && (vCodeTable == 2 || !containUnicodeCompoundApp(FRONT_APP))) {
                                //send one more backspace
                                CGEventTapPostEvent(_proxy, eventBackSpaceDown);
                                CGEventTapPostEvent(_proxy, eventBackSpaceUp);
                            }
                            _syncKey.pop_back();
                        }
                       
                    } else if (pData->extCode == 3) { //normal key
                        InsertKeyLength(1);
                    }
                }
                return event;
            } else if (pData->code == vWillProcess || pData->code == vRestore || pData->code == vRestoreAndStartNewSession) { //handle result signal
                
                if (SendEngineAnswer())
                    return event; //arrives after everything posted here
            } else if (pData->code == vReplaceMaro) { //MACRO
                handleMacro();
            }
            
            return NULL;
        }
        
        return event;
    }
}
