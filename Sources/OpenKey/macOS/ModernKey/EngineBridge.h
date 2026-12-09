//
//  EngineBridge.h
//  OpenKey
//

#ifndef EngineBridge_h
#define EngineBridge_h

#include <stdbool.h>
#include <stdint.h>

//The part of the engine the UI needs, with the settings only the app has.
//OpenKey.mm includes it together with Engine.h, so a type that drifts apart fails the build.

//see document in Engine.h
extern int vInputType;
extern int vFreeMark;
extern int vCodeTable;
extern int vCheckSpelling;
extern int vUseModernOrthography;
extern int vSwitchKeyStatus;
extern int vQuickTelex;
extern int vRestoreIfWrongSpelling;
extern int vFixRecommendBrowser;
extern int vUseMacro;
extern int vUseMacroInEnglishMode;
extern int vAutoCapsMacro;
extern int vUseSmartSwitchKey;
extern int vUpperCaseFirstChar;
extern int vTempOffSpelling;
extern int vAllowConsonantZFWJ;
extern int vQuickStartConsonant;
extern int vQuickEndConsonant;
extern int vRememberCode;
extern int vOtherLanguage;
extern int vTempOffOpenKey;
extern int vRestoreOnEsc;
extern int vRestoreEnglishWord;
extern int vAutoSwitchLanguage;

//macOS only, defined in AppDelegate.m
extern int vSendKeyStepByStep;
extern int vShowIconOnDock;
extern int vPerformLayoutCompat;
extern int vFixChromiumBrowser;

//convert tool. The first and the last are the app's own, defined in AppDelegate.m
extern bool convertToolDontAlertWhenCompleted;
extern bool convertToolToAllCaps;
extern bool convertToolToAllNonCaps;
extern bool convertToolToCapsFirstLetter;
extern bool convertToolToCapsEachWord;
extern bool convertToolRemoveMark;
extern uint8_t convertToolFromCode;
extern uint8_t convertToolToCode;
extern int convertToolHotKey;

//bits of a value in the "appRules" dictionary, whose keys are bundle identifiers
#define APP_RULE_ALWAYS_ENGLISH 1
#define APP_RULE_SEND_KEY_STEP_BY_STEP 2

#ifdef __cplusplus
extern "C" {
#endif

//defined in OpenKey.mm
void OnSpellCheckingChanged(void);
void OnRestoreEnglishWordChanged(void);
void OnAppRulesChanged(void);
bool IsFrontAppAlwaysEnglish(void);

#ifdef __cplusplus
}
#endif

#endif /* EngineBridge_h */
