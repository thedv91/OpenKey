#!/usr/bin/env python3
"""Build the word lists behind "restore English words" from a Gõ Nhanh checkout.

Usage: scripts/build-word-lists.py <path to khaphanspace/gonhanh.org>
"""
import re
import sys
import unicodedata
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
OUTPUT = REPO / "Sources/OpenKey/macOS/ModernKey/WordLists"
MARKS = {"́": "1", "̀": "2", "̉": "3", "̃": "4", "̣": "5"}
TONES = {"̂": "^", "̛": "+", "̆": "+"}

ENGLISH_WORD_COUNT = 50000
# Past this rank, two and three letter entries are mostly codes and initials, and they
# would undo interjections such as "ấ" (aas).
SHORT_WORD_MAX_RANK = 5000
# Spanish and French words that would make "less" and "loss" look like "les" and "los"
# typed on purpose.
FOREIGN_WORDS = {"les", "los", "mas"}
# Common today but missing from the frequency list, which comes from older text
MODERN_WORDS = set(
    """
    airpods apps async aws backend devops docker firefox freelancer frontend ios ipad json kubernetes
    localhost logout macbook macos params reddit rebase refactor refactoring regex saas smartphone
    smartphones spotify tiktok twitter usa webhook webhooks wordpress wow yaml youtube
    """.split()
)
# Code and shell words whose keys type a syllable. Without them the automatic language switch would
# turn "tar" into "tả". "gif" and "buf" are left out: they are how people type "gì" and "bù".
CODE_WORDS = set("bufs chown def deps dir dirs mongo os ref tar uri usr var vars".split())
# Rare or foreign entries that are how people type a common syllable: của, cám, chỉ, còn. In the
# list, they would keep the automatic language switch from reading that syllable. In film subtitles
# each is used less than 2 times per million words, its syllable at least 79 times.
SYLLABLES_NOT_ENGLISH = set(
    "bajo cams casi chir conf cura gaya haji mays mons sachs seeps soong tama tiene toms tris".split()
)
# Their keys also type a Vietnamese syllable ("is" is "í"), and the English word wins. The list
# marks them with "!", which load_english_words() in engine/src/english_words.rs reads. In film
# subtitles the syllable is used less than 12 times per million words, the English word at least
# 20 times and 10 times as often. Syllables that everyday text uses more than subtitles do are
# left out: "ốp" (oops), "mâm" (mama),
# "rét" (rest), "trê" (tree).
WORDS_OVER_VIETNAMESE = set(
    """
    air arm best boom box burn chest chose cops cost dawn days didn dust gary gas harm has here hero
    his honor horn how if is keeps laura lips list lose mary most must nor now of room row runs
    see seen sense sons taxi terms test trust turn us was were won
    """.split()
)
# Computing terms and loanwords that Vietnamese text uses more than film subtitles do
WORDS_OVER_VIETNAMESE |= set("docs host refs reset sofa term tips usa virus visa".split())
# Letters typed alone, as when spelling a word out: ă â ê ô ơ ư đ ấ
SINGLE_LETTERS = {"a+", "a^", "e^", "o^", "o+", "u+", "d^", "a^1"}


def spelling(syllable):
    """Same format as write_spelling() in engine/src/english_words.rs."""
    letters, mark = "", ""
    for char in unicodedata.normalize("NFD", syllable.lower().replace("đ", "d^")):
        if char in MARKS:
            mark = MARKS[char]
        else:
            letters += TONES.get(char, char)
    return letters + mark


def is_usable_english(word, rank):
    return (
        re.fullmatch("[a-z]{2,}", word)
        and re.search("[aeiouy]", word)
        # "dd" starts Vietnamese abbreviations (ddt, ddm), never an English word
        and not word.startswith("dd")
        and not re.search(r"(.)\1\1", word)
        and word not in FOREIGN_WORDS
        and (len(word) > 3 or rank < SHORT_WORD_MAX_RANK)
    )


def main():
    data = Path(sys.argv[1]) / "core/tests/data"

    by_frequency = (data / "english_100k.txt").read_text(encoding="utf-8").split()
    english = [word for rank, word in enumerate(by_frequency) if is_usable_english(word, rank)]

    phrases = (data / "vietnamese_22k.txt").read_text(encoding="utf-8")
    pairs = (data / "vietnamese_telex_pairs.txt").read_text(encoding="utf-8")
    phrases += "\n".join(line.split("\t")[1] for line in pairs.splitlines() if "\t" in line)
    syllables = {spelling(syllable) for syllable in re.split(r"[\s\-]+", phrases)}
    # A syllable without tone or mark is plain ASCII, which typing cannot have changed
    syllables = {s for s in syllables if re.fullmatch(r"[a-z^+]+[1-5]?", s) and re.search(r"[\^+1-5]", s)}

    english_words = MODERN_WORDS.union(CODE_WORDS, english[:ENGLISH_WORD_COUNT]) - SYLLABLES_NOT_ENGLISH
    if not WORDS_OVER_VIETNAMESE <= english_words:
        sys.exit(f"not in the English list: {sorted(WORDS_OVER_VIETNAMESE - english_words)}")

    for name, words in (
        ("EnglishWords.txt", {w + "!" if w in WORDS_OVER_VIETNAMESE else w for w in english_words}),
        ("VietnameseSyllables.txt", syllables | SINGLE_LETTERS),
    ):
        (OUTPUT / name).write_text("\n".join(sorted(words)) + "\n", encoding="ascii")
        print(f"{name}: {len(words)}")


main()
