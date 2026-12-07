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

    for name, words in (
        ("EnglishWords.txt", MODERN_WORDS.union(english[:ENGLISH_WORD_COUNT])),
        ("VietnameseSyllables.txt", syllables | SINGLE_LETTERS),
    ):
        (OUTPUT / name).write_text("\n".join(sorted(words)) + "\n", encoding="ascii")
        print(f"{name}: {len(words)}")


main()
