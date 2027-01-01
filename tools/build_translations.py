#!/usr/bin/env python3
"""Builds data/{mushtaraka,hayat,bsb,kjv,lsv,fbv}.pack: whole-verse translations beside the Van Dyck and the World English Bible.

Each stays in a file of its own, because their licences differ (see README.md). The words and punctuation are
exactly the publisher's, without headings, notes and paragraph marks. Sources: https://ebible.org/Scriptures/<folder>_usfm.zip for
each folder in SOURCES, unpacked in reference/texts/ebible/<folder>. Needs data/bible.pack, for the chapters and verses.

A file is 4 bytes with the length of a compressed index, the index ({book: [[start, length] of each chapter]}),
then each chapter compressed: a list with the text of each verse, empty where the translation leaves it out."""
import glob, json, pathlib, re, struct, sys, zlib

SOURCES = {"mushtaraka": "arbgn", "hayat": "arbnav", "bsb": "engbsb", "kjv": "eng-kjv2006", "lsv": "englsv", "fbv": "engfbv"}
# Text that isn't part of a verse: headings, book names and notes on parallel passages.
SKIPPED = {"id", "h", "toc1", "toc2", "toc3", "mt1", "mt2", "s1", "s2", "ms1", "mr", "r", "sp", "cl", "qa", "rem", "ide"}


def read(folder):
    """{book: {(chapter, verse): text}}. A psalm's title belongs to verse 1. Verses printed as one appear at each, marked with their range."""
    books = {}
    for path in sorted(glob.glob(f"reference/texts/ebible/{folder}/*.usfm")):
        source = re.sub(r"\\rq .*?\\rq\*", "", open(path, encoding="utf-8-sig").read(), flags=re.S)
        # Notes, then marks around words, which can stand inside each other. The words themselves stay.
        source = re.sub(r"\\(f|x) .*?\\\1\*", "", source, flags=re.S)
        source = re.sub(r"\|[^\\|]*(?=\\\+?w\*)", "", source)
        source = re.sub(r"\\\+?(w|add|nd|wj|it|bd|tl)(\*|\s)", "", source)
        verses, chapter, at, title = {}, 0, None, []
        for marker, text in re.findall(r"\\(\w+\*?)\s?([^\\]*)", source):
            text = " ".join(text.split())
            if marker == "id":
                code = text[:3].title()
            elif marker == "c":
                chapter, at, title = int(text.split()[0]), None, []
            elif marker == "v":
                number, _, text = text.partition(" ")
                at = (chapter, number.replace("\u200f", ""))
                verses[at] = title + [text]
                title = []
            elif marker == "d":
                title.append(text)
            elif marker in SKIPPED or not text:
                continue
            elif at:
                verses[at].append(text)
            elif text.startswith("(") and text.endswith(")"):
                continue  # A note on the psalm.
            else:
                sys.exit(f"{path}: text before a verse: \\{marker} {text}")
        found = {}
        for (chapter, number), parts in verses.items():
            first, _, last = number.partition("-")
            text = " ".join(filter(None, parts))
            for n in range(int(first), int(last or first) + 1):
                found[chapter, n] = f"({number}) {text}" if last else text
        books[code] = found
    return books


# Verses that the Van Dyck counts as two, with how the second starts.
ENDS = {"1Ti": (6, 21), "3Jn": (1, 14)}
STARTS = {"bsb": ("Grace be", "Peace to"), "kjv": ("Grace be", "Peace be"), "lsv": ("The grace [is]", "Peace to"), "fbv": ("May grace", "May peace")}


def as_here(name, book, found):
    """An English Bible's verses by the numbers used here, without marks for paragraphs, lines and left-out verses."""
    for at, text in found.items():
        text = " ".join(re.sub(r"¶|\|\||^-$", "", text).split())
        found[at] = re.sub(r" (?=[,.;:?!])", "", text)  # A note stood between them.
    if book in ENDS:
        chapter, verse = ENDS[book]
        start = STARTS[name][list(ENDS).index(book)]
        if start in found[chapter, verse]:
            at = found[chapter, verse].index(start)
            found[chapter, verse], found[chapter, verse + 1] = found[chapter, verse][:at].strip(), found[chapter, verse][at:]
    if book == "Rev":  # Some start the next chapter a sentence earlier.
        found[13, 1] = f"{found.pop((12, 18), '')} {found[13, 1]}".strip()


def hebrew_numbers():
    """{book: {(chapter, verse) here: [the same in Hebrew Bibles]}}. Good News Arabic counts as they do."""
    places = {}
    for path in glob.glob("reference/texts/stepbible-data/Translators Amalgamated OT+NT/TAHOT *.txt"):
        for book, c, v, hc, hv in re.findall(r"^(\w{3})\.(\d+)\.(\d+)(?:\((\d+)\.(\d+)\))?#", open(path, encoding="utf-8-sig").read(), re.M):
            # A psalm's title is numbered 0. It is shown with verse 1.
            there = places.setdefault(book, {}).setdefault((int(c), int(v) or 1), [])
            source = (int(hc or c), int(hv or v))
            if source not in there:
                there.append(source)
    # Here it counts as English Bibles do, or has one verse more than either.
    for at in [at for at in places["2Ch"] if at[0] == 14]:
        places["2Ch"][at] = [at]
    places["Psa"] |= {(13, 5): [(13, 6)], (13, 6): [(13, 7)]}
    places["2Co"] = {(13, 12): [(13, 12)], (13, 13): [(13, 12)], (13, 14): [(13, 13)]}
    places["Rev"] = {(13, 1): [(12, 18), (13, 1)]}
    return places


def renumbered(book, found, places):
    """The verses of a book that counts as Hebrew Bibles do, by the numbers used here."""
    places = places.get(book, {})
    moved = {source for there in places.values() for source in there}
    places = {at: [at] for at in found if at not in moved} | places
    return {at: " ".join(dict.fromkeys(found[source] for source in there if source in found)) for at, there in places.items()}


def main():
    data = pathlib.Path("data/bible.pack").read_bytes()
    length = struct.unpack("<I", data[:4])[0]
    ours = json.loads(zlib.decompress(data[4:4 + length]))["books"]
    places = hebrew_numbers()
    for name, folder in SOURCES.items():
        books = read(folder)
        index, packed, at, missing, extra = {}, [], 0, [], []
        for book in ours:
            found = next(v for k, v in books.items() if k.lower() == book["id"].lower())
            if name == "mushtaraka":
                found = renumbered(book["id"], found, places)
                if book["id"] == "1Ti":  # The blessing is part of verse 21 there.
                    start = found[6, 21].index("لِتكُنِ")
                    found[6, 21], found[6, 22] = found[6, 21][:start].strip(), found[6, 21][start:]
            if name in STARTS:
                as_here(name, book["id"], found)
            index[book["id"]] = []
            for chapter, outline in enumerate(book["chapters"], 1):
                texts = [found.pop((chapter, n), "") for n in range(1, outline["verses"] + 1)]
                missing += [f"{book['id']}.{chapter}.{n}" for n, t in enumerate(texts, 1) if not t]
                part = zlib.compress(json.dumps(texts, ensure_ascii=False).encode(), 9)
                index[book["id"]].append([at, len(part)])
                packed.append(part)
                at += len(part)
            extra += [f"{book['id']}.{c}.{n}" for c, n in found]
        head = zlib.compress(json.dumps(index).encode(), 9)
        pathlib.Path(f"data/{name}.pack").write_bytes(struct.pack("<I", len(head)) + head + b"".join(packed))
        print(name, at + len(head) + 4, "bytes; no text at", missing, "; not shown:", extra)


main()
