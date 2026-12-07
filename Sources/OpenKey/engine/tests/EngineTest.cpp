//
//  EngineTest.cpp
//  OpenKey
//
//  Run with scripts/test-engine.sh
//

#include "EngineHarness.h"
#include "../EnglishWords.h"
#include "../Macro.h"
#include <fstream>
#include <iostream>
#include <sstream>

static int _failureCount = 0;

static void expect(const std::string& keys, const std::string& wanted) {
    const std::string text = typeKeys(keys).text;
    if (text == wanted)
        return;
    _failureCount++;
    std::cout << "FAILED \"" << keys << "\": wanted \"" << wanted << "\", got \"" << text << "\"\n";
}

static void expectEscape(const std::string& keys, const bool& reachesApp) {
    if (typeKeys(keys).escapeReachedApp == reachesApp)
        return;
    _failureCount++;
    std::cout << "FAILED \"" << keys << "\": Escape " << (reachesApp ? "did not reach" : "reached") << " the app\n";
}

static void expectPassedOn(const std::string& keyName) {
    if (((vKeyHookState*)vKeyInit())->code == vDoNothing)
        return;
    _failureCount++;
    std::cout << "FAILED " << keyName << " did not reach the app unchanged\n";
}

static std::string readFile(const std::string& path) {
    std::ifstream file(path);
    std::stringstream content;
    content << file.rdbuf();
    return content.str();
}

static void testVietnamese() {
    resetEngineOptions();
    expect("tieengs vieetj ", "tiếng việt ");
    expect("dduwowngf hoaf", "đường hòa");
    expect("xooong", "xoong");
    vInputType = vVNI;
    expect("d9uo7ng2 ", "đường ");
}

static void testEveryKeyTypesACharacter() {
    resetEngineOptions();
    expect("were ", "uể ");
    expect("aasa", "áa");
    expect("[oo", "oo");
    vCheckSpelling = 0;
    expect("qunf", "qùn");
    expect("qunff", "qunf");
    vUseModernOrthography = 1;
    expect("logif", "logì");
}

static void testStretchedVowelKeepsMark() {
    resetEngineOptions();
    expect("ddufuu", "đùuu");
    expect("mayfy", "màyy");
    expect("gifii", "gìii");
    expect("huuwj", "hựu");
    expect("hujuw", "hựu");
    // Backspace moves the mark back
    expect("huwuij<", "hựu");
    expect("cuuar<", "củu");
    expect("ddufuu<", "đùu");
}

static void testVniDigitAfterConsonant() {
    resetEngineOptions();
    vInputType = vVNI;
    expect("d9ot87", "đot87");
}

static void testRestoreWrongSpelling() {
    resetEngineOptions();
    vRestoreIfWrongSpelling = 1;
    expect("data ", "dât ");
    expect("windows ", "windows ");
    // keys of deleted characters stay deleted
    expect("chuws<ajk ", "chajk ");
    expect("dduwowcj<<k ", "dduwk ");
    // the keys of a word reached again through Backspace are unknown, so it is left alone
    expect("this a<<k ", "thík ");
    expect("this,<k ", "thík ");
    // after a click the old word is out of reach
    expect("thisk|moojt ", "thíkmột ");
    expect("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaas ", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaas ");
}

static void testEscape() {
    resetEngineOptions();
    expect("this^", "thí");
    expectEscape("this^", true);

    vRestoreOnEsc = 1;
    expect("this^", "this");
    expectEscape("this^", false);
    expectEscape("this^^", true);
    expect("This^", "This");
    expect("did^", "did");
    expect("add^", "add");
    expect("pass^", "pass");
    expect("[^", "[");
    // the rest of the word stays as typed
    expect("too^ns ", "toons ");
    expect("too^ toos", "too tố");
    vQuickStartConsonant = vQuickEndConsonant = 1;
    expect("too^k ", "took ");
    expect("foo^t ", "foot ");
    // the typed keys do not spell the word a quick consonant made
    expect("fair <<^", "phả");
    expectEscape("fair <<^", true);
    vQuickStartConsonant = vQuickEndConsonant = 0;
    expect("chuws<ajk^", "chajk");
    expect("aaa<s^", "as");
    expect("aasa<^", "as");
    expect("passwi<ord^", "password");
    expect("mujaff<^", "mua");
    expect("were<^", "w");
    expect("were^", "were");
    expect("wwindowsn<^", "wwindows");
    expect("axss<^", "a");
    expect("toasn<<^", "tos");
    expect("basz<as^", "bas");
    // nothing to undo: dialogs and editors get their Escape
    expectEscape("^", true);
    expectEscape("toi^", true);
    expectEscape("this ^", true);
    expectEscape("this,^", true);
    expectEscape("this|^", true);

    vUpperCaseFirstChar = 1;
    expect("a. this^", "a. This");

    resetEngineOptions();
    vRestoreOnEsc = 1;
    vInputType = vVNI;
    expect("a1^", "a1");
}

static void testEnglishWords(const std::string& wordListFolder) {
    const std::string englishWords = readFile(wordListFolder + "/EnglishWords.txt");
    const std::string vietnameseSyllables = readFile(wordListFolder + "/VietnameseSyllables.txt");
    initEnglishWords(englishWords.data(), englishWords.size());
    initVietnameseSyllables(vietnameseSyllables.data(), vietnameseSyllables.size());

    resetEngineOptions();
    expect("data ", "dât ");

    vRestoreEnglishWord = 1;
    expect("data ", "data ");
    expect("Data, DATA.", "Data, DATA.");
    expect("password different less ", "password different less ");
    expect("passwi<ord ", "password ");
    expect("ios ", "ios ");
    // a Vietnamese syllable wins
    expect("this too ", "thí tô ");
    expect("aas aa ddc ", "ấ â đc ");
    expect("hoaf hoafn ", "hòa hoàn ");
    // "of" typed as "off" on purpose
    expect("off ", "of ");
    expect("passs ", "pass ");

    vUseModernOrthography = 1;
    expect("hoaf ", "hoà ");

    typeKeys("data");
    vKeyHandleEvent(vKeyEvent::Keyboard, vKeyEventState::KeyDown, KEY_TAB, 0, true);
    expectPassedOn("Command + Tab");
}

static std::string fillInDate(const std::string& content) {
    return content == "{date}" ? "07/12" : content;
}

static void testMacro() {
    resetEngineOptions();
    vUseMacro = 1;
    addMacro("ko", "không");
    addMacro("nay", "{date}");
    expect("ko ", "không ");
    expect("ko,", "không,");
    macroContentExpander = fillInDate;
    expect("ko nay ", "không 07/12 ");
    macroContentExpander = nullptr;

    // a word given back by Escape is also the macro shortcut
    vRestoreOnEsc = 1;
    addMacro("as", "alias");
    expect("as^ ", "alias ");
    // the keys of a shortcut are not the keys of the text that replaced it
    expectEscape("ko <^", true);
}

int main(int argc, char** argv) {
    if (argc != 2) {
        std::cerr << "usage: EngineTest <folder with the word lists>\n";
        return 2;
    }
    testVietnamese();
    testEveryKeyTypesACharacter();
    testStretchedVowelKeepsMark();
    testVniDigitAfterConsonant();
    testRestoreWrongSpelling();
    testEscape();
    testEnglishWords(argv[1]);
    testMacro();

    std::cout << (_failureCount == 0 ? "All engine tests passed\n" : "Engine tests failed\n");
    return _failureCount == 0 ? 0 : 1;
}
