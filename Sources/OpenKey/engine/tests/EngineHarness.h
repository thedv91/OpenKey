//
//  EngineHarness.h
//  OpenKey
//
//  Types keys into the engine and applies its answers to a text buffer, the way the app does.
//

#ifndef EngineHarness_h
#define EngineHarness_h

#include <string>
#include "../Engine.h"

struct TypingResult {
    std::string text;       // what the user sees, UTF-8
    bool escapeReachedApp;  // the last Escape was passed on to the focused app
};

/**
 * keys: letters, digits and punctuation as typed on a US keyboard (capitals use Shift).
 * '<' is Backspace, '^' is Escape, '|' is a mouse click.
 */
TypingResult typeKeys(const std::string& keys);

// Puts every engine option back to the value the tests start from.
void resetEngineOptions();

#endif /* EngineHarness_h */
