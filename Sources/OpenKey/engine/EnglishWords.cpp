//
//  EnglishWords.cpp
//  OpenKey
//

#include "EnglishWords.h"
#include "Vietnamese.h"
#include <unordered_set>

static unordered_set<string> _englishWords;
static unordered_set<string> _vietnameseSyllables;

static void readLines(const char* pData, const size_t& size, unordered_set<string>& lines) {
    lines.clear();
    string line;
    for (size_t i = 0; i < size; i++) {
        if (pData[i] != '\n' && pData[i] != '\r') {
            line += pData[i];
        } else if (!line.empty()) {
            lines.insert(line);
            line.clear();
        }
    }
    if (!line.empty())
        lines.insert(line);
}

void initEnglishWords(const char* pData, const size_t& size) {
    readLines(pData, size, _englishWords);
}

void initVietnameseSyllables(const char* pData, const size_t& size) {
    readLines(pData, size, _vietnameseSyllables);
}

bool isEnglishWord(const string& letters) {
    return _englishWords.find(letters) != _englishWords.end();
}

bool isVietnameseSyllable(const string& spelling) {
    return _vietnameseSyllables.find(spelling) != _vietnameseSyllables.end();
}

string getSpelling(const Uint32* word, const int& length) {
    string spelling;
    char mark = 0;
    for (int i = 0; i < length; i++) {
        spelling += (char)keyCodeToCharacter(word[i] & CHAR_MASK);
        if (word[i] & TONE_MASK) spelling += '^';
        if (word[i] & TONEW_MASK) spelling += '+';
        if (word[i] & MARK1_MASK) mark = '1';
        if (word[i] & MARK2_MASK) mark = '2';
        if (word[i] & MARK3_MASK) mark = '3';
        if (word[i] & MARK4_MASK) mark = '4';
        if (word[i] & MARK5_MASK) mark = '5';
    }
    if (mark)
        spelling += mark;
    return spelling;
}
