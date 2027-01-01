#!/usr/bin/env python3
"""The Arabic under each Hebrew word, in data/arabic_words. RULES.md there says how it is written.

    python3 -I tools/arabic_words.py show Gen 1          prints a chapter to work from
    python3 -I tools/arabic_words.py check FILE [Gen 1]  looks for mistakes, in the whole file or in one chapter's verses
"""
import json
import pathlib
import re
import struct
import sys
import unicodedata
import zlib

MARKS = re.compile("[\u064b-\u0652\u0670]")
PRONOUN = re.compile("(ه|ها|هم|هن|هما|ك|كم|كن|كما|ي|نا|ني)$")
ALLOWED = re.compile("[\u0621-\u064a\u064b-\u0652\u0670\u0671 ()]+")


def chapters(book):
    pack = pathlib.Path("data/bible.pack").read_bytes()
    length = struct.unpack("<I", pack[:4])[0]
    index, rest = json.loads(zlib.decompress(pack[4:4 + length])), pack[4 + length:]
    for c in next(b for b in index["books"] if b["id"] == book)["chapters"]:
        yield json.loads(zlib.decompress(rest[c["at"]:c["at"] + c["length"]]))


def bare(hebrew):
    """Without the signs for chanting, which don't matter here."""
    return "".join(c for c in hebrew if not "\u0591" <= c <= "\u05af" and c != "\u05bd")


def show(book, number):
    for verse in next(c for c in chapters(book) if c["number"] == number)["verses"]:
        print(f"\n{verse['id']}  {verse['arabic']}")
        for w in verse["words"]:
            print(w["n"], bare(w["text"]), w["morph"][1:], w["gloss"], w["arabic"] or "-", sep=" | ")


def read(path):
    """{reference: entries}"""
    lines = pathlib.Path(path).read_text(encoding="utf-8").splitlines()
    return {ref: entries.split("|") for ref, entries in (line.split("\t") for line in lines if line.strip())}


def problems(word, entry):
    """`wrong` is never right; `look` can be."""
    parts, plain = word["morph"][1:].split("/"), MARKS.sub("", entry)
    marker = word["lemma_id"] == "H0853"
    if entry == "-":
        if not (marker and len(parts) == 1):
            yield "wrong: empty"
        return
    if not ALLOWED.fullmatch(entry) or entry != entry.strip():
        yield "wrong: strange characters or spaces"
        return
    if not MARKS.search(entry):
        yield "wrong: no vowels"
    if marker and len(parts) == 1:
        yield "look: the object marker alone is -"
    if parts[0] in ("C", "c") and len(parts) > 1 and not plain.startswith(("و", "أو")):
        yield "wrong: the Hebrew has “and”"
    if parts[0] not in ("C", "c") and re.match("وَ?(ال|لل|بال)", entry) and not re.match("وَال(ِي|ٍ|ِد)", entry):
        yield "wrong: the Hebrew has no “and”"
    article = any(p == "Td" or p == "Rd" and not after.startswith("S") for p, after in zip(parts, [*parts[1:], ""]))
    if article and word["kind"] != "name" and not re.search("ال|لل|الذ|الت|هذ", plain):
        yield "look: the Hebrew has “the”"
    construct = re.fullmatch("[NA].*c", parts[-1]) and word["kind"] != "name"
    if construct and re.match("[وفبكل]?(ال|لل)", plain) and not plain.lstrip("وفبكل").startswith(("اله", "الى")):
        yield "look: construct state with “the”"
    if re.match("S", parts[-1]) and parts[-1][:2] != "Sd" and parts[-1][:2] != "Sh" and not PRONOUN.search(plain.split(" ")[-1]):
        yield "look: the Hebrew has a pronoun at the end"
    if re.match("V.w", parts[-1] if not parts[-1].startswith("S") else parts[-2]) and re.match("وَ?[يت]َ?[^ ]*ُ$", entry):
        yield "look: a narrative verb is past"


def check(path, book=None, number=None):
    given = read(path)
    book = book or next(iter(given)).split(".")[0]
    counts = {"wrong": 0, "look": 0}
    words = 0
    for chapter in chapters(book):
        if number and chapter["number"] != number:
            continue
        for verse in chapter["verses"]:
            entries = given.get(verse["id"])
            if entries is None or len(entries) != len(verse["words"]):
                counts["wrong"] += 1
                print(f"{verse['id']} wrong: {'missing' if entries is None else f'{len(entries)} entries'} for {len(verse['words'])} words")
                continue
            words += len(entries)
            for word, entry in zip(verse["words"], entries):
                for problem in problems(word, unicodedata.normalize("NFC", entry)):
                    counts[problem.split(":")[0]] += 1
                    print(f"{verse['id']} word {word['n']} {bare(word['text'])} ({word['gloss']}) = {entry}   {problem}")
    print(f"{words} words, {counts['wrong']} wrong, {counts['look']} to look at")
    return not counts["wrong"]


if __name__ == "__main__":
    what, *rest = sys.argv[1:]
    if what == "show":
        show(rest[0], int(rest[1]))
    else:
        sys.exit(not check(rest[0], *([rest[1], int(rest[2])] if len(rest) > 1 else [])))
