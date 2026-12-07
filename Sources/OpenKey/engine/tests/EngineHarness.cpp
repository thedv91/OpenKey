//
//  EngineHarness.cpp
//  OpenKey
//

#include "EngineHarness.h"

int vLanguage, vInputType, vFreeMark, vCodeTable, vSwitchKeyStatus, vCheckSpelling;
int vUseModernOrthography, vQuickTelex, vRestoreIfWrongSpelling, vFixRecommendBrowser;
int vUseMacro, vUseMacroInEnglishMode, vAutoCapsMacro, vUseSmartSwitchKey, vUpperCaseFirstChar;
int vTempOffSpelling, vAllowConsonantZFWJ, vQuickStartConsonant, vQuickEndConsonant;
int vRememberCode, vOtherLanguage, vTempOffOpenKey, vRestoreOnEsc, vRestoreEnglishWord;

static void appendCharData(std::wstring& text, const Uint32& data) {
    if (data & (CHAR_CODE_MASK | PURE_CHARACTER_MASK)) {
        text += (wchar_t)(data & CHAR_MASK);
        return;
    }
    // A key code with no character reaches the focused app as NUL; show it instead of hiding it.
    Uint16 character = keyCodeToCharacter(data);
    text += character ? (wchar_t)character : L'␀';
}

void resetEngineOptions() {
    vLanguage = 1;
    vInputType = vTelex;
    vCodeTable = 0;
    vCheckSpelling = 1;
    vFreeMark = vSwitchKeyStatus = vUseModernOrthography = vQuickTelex = vRestoreIfWrongSpelling = 0;
    vFixRecommendBrowser = vUseMacro = vUseMacroInEnglishMode = vAutoCapsMacro = vUseSmartSwitchKey = 0;
    vUpperCaseFirstChar = vTempOffSpelling = vAllowConsonantZFWJ = vQuickStartConsonant = 0;
    vQuickEndConsonant = vRememberCode = vOtherLanguage = vTempOffOpenKey = 0;
    vRestoreOnEsc = vRestoreEnglishWord = 0;
}

TypingResult typeKeys(const std::string& keys) {
    const vKeyHookState* hook = (vKeyHookState*)vKeyInit();
    vSetCheckSpelling();
    // Two clicks: a word left over from the previous call may answer the first one with a restore.
    vKeyHandleEvent(vKeyEvent::Mouse, vKeyEventState::MouseDown, 0);
    startNewSession();
    vKeyHandleEvent(vKeyEvent::Mouse, vKeyEventState::MouseDown, 0);

    std::wstring text;
    bool escapeReachedApp = false;
    for (const char& character : keys) {
        if (character == '|') {
            vKeyHandleEvent(vKeyEvent::Mouse, vKeyEventState::MouseDown, 0);
            continue;
        }

        const bool isBackspace = character == '<';
        const bool isEscape = character == '^';
        const Uint32 key = isBackspace ? KEY_DELETE : isEscape ? KEY_ESC : _characterMap.at((unsigned char)character);
        vKeyHandleEvent(vKeyEvent::Keyboard, vKeyEventState::KeyDown, key & CHAR_MASK, key & CAPS_MASK ? 1 : 0, false);

        const bool isPassedOn = hook->code == vDoNothing || hook->code == vRestore ||
                                hook->code == vRestoreAndStartNewSession;
        if (isEscape) escapeReachedApp = isPassedOn;

        if (hook->code != vDoNothing) {
            for (int i = 0; i < hook->backspaceCount && !text.empty(); i++) text.pop_back();
            if (hook->code == vReplaceMaro) {
                for (const Uint32& data : hook->macroData) appendCharData(text, data);
                text += (wchar_t)character;
            } else {
                for (int i = hook->newCharCount - 1; i >= 0; i--) appendCharData(text, hook->charData[i]);
            }
        }
        if (isPassedOn && isBackspace) {
            if (!text.empty()) text.pop_back();
        } else if (isPassedOn && !isEscape) {
            text += (wchar_t)(unsigned char)character;
        }
        if (hook->code == vRestoreAndStartNewSession) startNewSession();
    }
    return {wideStringToUtf8(text), escapeReachedApp};
}
