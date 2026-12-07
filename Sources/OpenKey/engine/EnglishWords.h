//
//  EnglishWords.h
//  OpenKey
//
//  Word lists that tell an English word typed in Vietnamese mode from a Vietnamese one.
//

#ifndef EnglishWords_h
#define EnglishWords_h

#include "DataType.h"
#include <string>

using namespace std;

/**
 * Load the lists: one entry per line. Until they are loaded no word is known.
 * English entries are lowercase a-z; Vietnamese entries use the spelling of getSpelling()
 */
void initEnglishWords(const char* pData, const size_t& size);
void initVietnameseSyllables(const char* pData, const size_t& size);

bool isEnglishWord(const string& letters);
bool isVietnameseSyllable(const string& spelling);

/**
 * Lowercase ASCII spelling of an engine word: "^" follows a letter with a hat or đ,
 * "+" follows ư, ơ and ă, and the number of the mark ends the word (được -> d^u+o+c5).
 * The place of the mark is left out, so "hòa" and "hoà" are spelled the same
 */
string getSpelling(const Uint32* word, const int& length);

#endif /* EnglishWords_h */
