// Replays a command stream through Engine.h and prints the hash of everything the app could read
// after each command. tests/support/replay.rs replays the same stream on the engine itself; the
// two hashes are equal when the header, the library and the C boundary hand the app what the
// engine answered. scripts/test-engine.sh runs both.
//
//   replay WORD_LIST_FOLDER STREAM FAULTS SCRATCH_FILE
//
// FAULTS lists the commands that make the engine fail, as `trace run` writes them. The commands
// are described in tests/support/replay.rs.

#include "../../include/Engine.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define FAULT_MARKER 0xFA17
#define MAX_TOKENS 8
#define OPTION_COUNT 16

static uint64_t hash = 0xcbf29ce484222325ULL;
static vKeyHookState* hook;

static void fail(const char* message, const char* detail) {
    fprintf(stderr, "%s %s\n", message, detail);
    exit(2);
}

static void mix(uint32_t value) {
    for (int byte = 0; byte < 4; byte++)
        hash = (hash ^ ((value >> (8 * byte)) & 0xFF)) * 0x100000001b3ULL;
}

static void mixBytes(const Byte* bytes, size_t size) {
    mix((uint32_t)size);
    for (size_t i = 0; i < size; i++)
        mix(bytes[i]);
}

static void mixText(const char* text) {
    mixBytes((const Byte*)text, strlen(text));
}

static void mixState(void) {
    mix(hook->code);
    mix(hook->backspaceCount);
    mix(hook->newCharCount);
    mix(hook->extCode);
    for (int i = 0; i < MAX_BUFF; i++)
        mix(hook->charData[i]);
    mix((uint32_t)hook->macroDataCount);
    for (size_t i = 0; i < hook->macroDataCount; i++)
        mix(hook->macroData[i]);
    mix((uint32_t)vCheckSpelling);
    if (hook->languageSwitch != vKeepLanguage)
        mix(hook->languageSwitch);
}

typedef struct {
    Byte* bytes; //with a NUL after them, so text can go to the engine as it is
    size_t size;
} Buffer;

static Buffer readFile(const char* path) {
    FILE* file = fopen(path, "rb");
    if (file == NULL)
        fail("cannot read", path);
    fseek(file, 0, SEEK_END);
    Buffer buffer = {NULL, (size_t)ftell(file)};
    rewind(file);
    buffer.bytes = malloc(buffer.size + 1);
    if (fread(buffer.bytes, 1, buffer.size, file) != buffer.size)
        fail("cannot read", path);
    buffer.bytes[buffer.size] = 0;
    fclose(file);
    return buffer;
}

//hex, or "-" for no bytes
static Buffer unhex(const char* text) {
    Buffer buffer = {NULL, strcmp(text, "-") == 0 ? 0 : strlen(text) / 2};
    buffer.bytes = malloc(buffer.size + 1);
    for (size_t i = 0; i < buffer.size; i++) {
        unsigned int byte;
        sscanf(text + 2 * i, "%2x", &byte);
        buffer.bytes[i] = (Byte)byte;
    }
    buffer.bytes[buffer.size] = 0;
    return buffer;
}

static const char* textOf(Buffer buffer) {
    return (const char*)buffer.bytes;
}

//same as expand_test_content in tests/support/replay.rs
static const char* expandTestContent(const char* content) {
    static char expanded[8192];
    static const char clipboard[] = "{clipboard}";
    const size_t length = strlen(content), markLength = strlen(clipboard);
    if (strcmp(content, "{date}") == 0)
        return "07/12";
    if (length >= markLength && length < sizeof(expanded) && strcmp(content + length - markLength, clipboard) == 0) {
        memcpy(expanded, content, length - markLength);
        strcpy(expanded + length - markLength, "\xEF\xA3\xBE");
        return expanded;
    }
    return content;
}

static int* optionSlot(int option) {
    static int* const slots[OPTION_COUNT] = {
        &vInputType, &vFreeMark, &vCodeTable, &vCheckSpelling, &vUseModernOrthography, &vQuickTelex,
        &vRestoreIfWrongSpelling, &vUseMacro, &vAutoCapsMacro, &vUpperCaseFirstChar, &vAllowConsonantZFWJ,
        &vQuickStartConsonant, &vQuickEndConsonant, &vRestoreOnEsc, &vRestoreEnglishWord,
        &vAutoSwitchLanguage,
    };
    if (option < 0 || option >= OPTION_COUNT)
        fail("unknown option", "");
    return slots[option];
}

static void execute(char** token, bool isFault, const char* scratchFile) {
    const char* command = token[0];
    #define IS(name) (strcmp(command, name) == 0)
    #define NUMBER(position) atoi(token[position])
    #define FLAG(position) (strcmp(token[position], "0") != 0)

    if (IS("L")) {
        vKeyInit();
    } else if (IS("K")) {
        vKeyHandleEvent(Keyboard, KeyDown, (Uint16)NUMBER(1), (Uint8)NUMBER(2), FLAG(3));
        //the Rust replay hashes the answer before it starts the new session, unless the key failed
        if (!isFault)
            mixState();
        if (hook->code == vRestoreAndStartNewSession)
            startNewSession();
    } else if (IS("M")) {
        vKeyHandleEvent(Mouse, MouseDown, 0, 0, false);
    } else if (IS("E")) {
        vEnglishMode(NUMBER(1) == 0 ? KeyDown : MouseDown, (Uint16)NUMBER(2), FLAG(3), FLAG(4));
    } else if (IS("Q")) {
        vEnglishKey((Uint16)NUMBER(1), (Uint8)NUMBER(2), FLAG(3));
    } else if (IS("J")) {
        vLanguageChosenByUser();
    } else if (IS("N")) {
        startNewSession();
    } else if (IS("S")) {
        vSetCheckSpelling();
    } else if (IS("T")) {
        vTempOffSpellChecking();
    } else if (IS("F")) {
        vTempOffEngine(FLAG(1));
    } else if (IS("O")) {
        *optionSlot(NUMBER(1)) = NUMBER(2);
    } else if (IS("C")) {
        onTableCodeChange();
    } else if (IS("A")) {
        Buffer text = unhex(token[1]), content = unhex(token[2]);
        addMacro(textOf(text), textOf(content));
        free(text.bytes);
        free(content.bytes);
    } else if (IS("D") || IS("H")) {
        Buffer text = unhex(token[1]);
        mix(IS("D") ? deleteMacro(textOf(text)) : hasMacro(textOf(text)));
        free(text.bytes);
    } else if (IS("G")) {
        size_t size;
        const Byte* data = getMacroSaveData(&size);
        mixBytes(data, size);
        const size_t count = macroCount();
        for (size_t i = 0; i < count; i++) {
            mixText(macroTextAt(i));
            mixText(macroContentAt(i));
        }
    } else if (IS("I")) {
        Buffer data = unhex(token[1]);
        initMacroMap(data.bytes, (int)data.size);
        free(data.bytes);
    } else if (IS("P")) {
        saveToFile(scratchFile);
        Buffer file = readFile(scratchFile);
        mixBytes(file.bytes, file.size);
        free(file.bytes);
    } else if (IS("R")) {
        Buffer content = unhex(token[2]);
        FILE* file = fopen(scratchFile, "wb");
        if (file == NULL)
            fail("cannot write", scratchFile);
        fwrite(content.bytes, 1, content.size, file);
        fclose(file);
        readFromFile(scratchFile, FLAG(1));
        free(content.bytes);
    } else if (IS("Y")) {
        macroContentExpander = FLAG(1) ? expandTestContent : NULL;
    } else if (IS("V")) {
        convertToolFromCode = (Uint8)NUMBER(1);
        convertToolToCode = (Uint8)NUMBER(2);
        convertToolToAllCaps = FLAG(3);
        convertToolToAllNonCaps = FLAG(4);
        convertToolToCapsFirstLetter = FLAG(5);
        convertToolToCapsEachWord = FLAG(6);
        convertToolRemoveMark = FLAG(7);
    } else if (IS("X")) {
        Buffer text = unhex(token[1]);
        const char* converted = convertUtil(textOf(text));
        if (converted == NULL)
            fail("convertUtil gave no answer for", token[1]);
        mixText(converted);
        free(text.bytes);
    } else if (IS("WI")) {
        Buffer data = unhex(token[1]);
        initSmartSwitchKey(data.bytes, (int)data.size);
        free(data.bytes);
    } else if (IS("WG")) {
        Buffer app = unhex(token[1]);
        mix((uint32_t)getAppInputMethodStatus(textOf(app), NUMBER(2)));
        free(app.bytes);
    } else if (IS("WS")) {
        Buffer app = unhex(token[1]);
        setAppInputMethodStatus(textOf(app), NUMBER(2));
        free(app.bytes);
    } else if (IS("WD")) {
        size_t size;
        const Byte* data = getSmartSwitchKeySaveData(&size);
        mixBytes(data, size);
    } else if (IS("B")) {
        const int change = NUMBER(1);
        hook->backspaceCount = change == 0 ? 0 : change == 1 ? hook->backspaceCount + 1 : hook->backspaceCount - 1;
    } else if (IS("U")) {
        if (hook->macroDataCount > 0)
            hook->macroDataCount--;
    } else {
        fail("unknown command", command);
    }
}

int main(int argc, char** argv) {
    if (argc != 5) {
        fprintf(stderr, "usage: replay WORD_LIST_FOLDER STREAM FAULTS SCRATCH_FILE\n");
        return 2;
    }
    char path[4096];
    snprintf(path, sizeof(path), "%s/EnglishWords.txt", argv[1]);
    Buffer englishWords = readFile(path);
    snprintf(path, sizeof(path), "%s/VietnameseSyllables.txt", argv[1]);
    Buffer syllables = readFile(path);
    //the Rust replay starts with every setting off
    for (int option = 0; option < OPTION_COUNT; option++)
        *optionSlot(option) = 0;
    hook = vKeyInit();
    initEnglishWords(textOf(englishWords), englishWords.size);
    initVietnameseSyllables(textOf(syllables), syllables.size);

    FILE* faults = fopen(argv[3], "r");
    FILE* stream = fopen(argv[2], "r");
    if (faults == NULL || stream == NULL)
        fail("cannot read", faults == NULL ? argv[3] : argv[2]);
    long nextFault = -1;
    if (fscanf(faults, "%ld", &nextFault) != 1)
        nextFault = -1;

    char* line = NULL;
    size_t capacity = 0;
    for (long index = 0; getline(&line, &capacity, stream) > 0; index++) {
        char* token[MAX_TOKENS] = {0};
        int count = 0;
        for (char* word = strtok(line, " \n"); word != NULL && count < MAX_TOKENS; word = strtok(NULL, " \n"))
            token[count++] = word;
        if (count == 0)
            fail("empty command", "");

        const bool isFault = index == nextFault;
        execute(token, isFault, argv[4]);
        if (isFault) {
            mix(FAULT_MARKER);
            if (fscanf(faults, "%ld", &nextFault) != 1)
                nextFault = -1;
        }
        mixState();
    }
    printf("%016llx\n", (unsigned long long)hash);
    return 0;
}
