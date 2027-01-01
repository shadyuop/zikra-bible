#!/usr/bin/env python3
"""Builds data/bible.pack and data/media.pack, the Old Testament for the app.

Sources: STEPBible's tagged Hebrew OT, tagged Arabic (Van Dyck) and lexicon; Hinneh's lists of
pictures and recordings (the files themselves are downloaded by the app when first needed).

bible.pack: 4 bytes with the length of a compressed index, the index, then each chapter compressed.
media.pack: compressed lines "SHA-256 [path]". A recording's path follows from its checksum.

Run from the project root:  python3 -I tools/build_bible.py   (takes about a minute)
"""
import collections, difflib, glob, io, json, pathlib, re, struct, zipfile, zlib

STEP = "reference/texts/stepbible-data"
HEB = sorted(glob.glob(f"{STEP}/Translators Amalgamated OT+NT/TAHOT *.txt"))
ARA = f"{STEP}/Tagged-Bibles/Arabic Bibles"
LEX = glob.glob(f"{STEP}/Lexicons/TBESH*.txt")[0]
HINNEH = "reference/apps/hinneh/static"
RECORDING = "/audio-chirho/sha256-chirho/{}-chirho.mp3"
ENDINGS = ("H9014", "H9015", "H9016", "H9017", "H9018")  # maqqef, verse end and other punctuation
# Pictures for these would mislead: Hinneh shows a money bag for "to be", for example.
NO_ICON = {"H1961", "H3426", "H0369"}
JOINED = {"2Ki.4.43": "2Ki.4.44", "Psa.72.19": "Psa.72.20"}
# In the order of Hinneh's library and the Van Dyck: STEPBible's code, and the book's name.
BOOKS = [line.split(" ", 1) for line in """
Gen Genesis|التكوين
Exo Exodus|الخروج
Lev Leviticus|اللاويين
Num Numbers|العدد
Deu Deuteronomy|التثنية
Jos Joshua|يشوع
Jdg Judges|القضاة
Rut Ruth|راعوث
1Sa 1 Samuel|صموئيل الأول
2Sa 2 Samuel|صموئيل الثاني
1Ki 1 Kings|الملوك الأول
2Ki 2 Kings|الملوك الثاني
1Ch 1 Chronicles|أخبار الأيام الأول
2Ch 2 Chronicles|أخبار الأيام الثاني
Ezr Ezra|عزرا
Neh Nehemiah|نحميا
Est Esther|أستير
Job Job|أيوب
Psa Psalms|المزامير
Pro Proverbs|الأمثال
Ecc Ecclesiastes|الجامعة
Sng Song of Songs|نشيد الأنشاد
Isa Isaiah|إشعياء
Jer Jeremiah|إرميا
Lam Lamentations|مراثي إرميا
Ezk Ezekiel|حزقيال
Dan Daniel|دانيال
Hos Hosea|هوشع
Jol Joel|يوئيل
Amo Amos|عاموس
Oba Obadiah|عوبديا
Jon Jonah|يونان
Mic Micah|ميخا
Nam Nahum|ناحوم
Hab Habakkuk|حبقوق
Zep Zephaniah|صفنيا
Hag Haggai|حجي
Zec Zechariah|زكريا
Mal Malachi|ملاخي""".strip().splitlines()]


def lexicon():
    """Groups STEPBible's finer senses into dictionary words: {sense code: word id} and {word id: (form, meaning, outline)}."""
    ids, entries = {}, {}
    for line in open(LEX, encoding="utf-8-sig"):
        c = line.split("\t")
        if len(c) < 7 or not re.match(r"H\d{4}", c[0]):
            continue
        word, sense = c[0].strip().upper(), re.match(r"H\d{4}[A-Z]?", c[1])[0]
        ids[sense] = word
        main = not re.search(r"= *(a |in |combination)", c[1])
        entry = (c[3].split(",")[0].strip(), c[6].split(":")[0].strip(), c[7] if len(c) > 7 else "")
        if word not in entries or (main and not entries[word][1]):
            entries[word] = (entry, main)
    return ids, {k: e for k, (e, _) in entries.items()}


def consonants(text):
    return re.sub(r"[^א-ת]", "", text)


def with_title(ref):
    """A psalm's title is numbered 0. It is shown with verse 1, as in the Van Dyck."""
    return re.sub(r"\.0$", ".1", ref)


def in_order(words):
    return " ".join(t for _, t in sorted(words, key=lambda w: w[0]))


def arabic():
    """{verse: full text} and {(Hebrew Bible verse, word number): Arabic words}"""
    with zipfile.ZipFile(glob.glob(f"{ARA}/*_OT_*.zip")[0]) as z:
        text = io.TextIOWrapper(z.open(z.namelist()[0]), encoding="utf-8-sig").read()
    full, by_word, late = {}, collections.defaultdict(list), collections.defaultdict(list)
    for m in re.finditer(r"^(\w{3}\.\d+\.\d+)\s*\n=+>>>\n.*?\n(.*?)<<<=+", text.replace("\r", ""), re.M | re.S):
        words = []
        for line in m[2].splitlines():
            c = line.split("\t")
            if len(c) < 9 or not c[1].strip():
                continue
            at = int(re.search(r"\d+", c[0])[0])
            # The Van Dyck file joins two verses to the ones before them.
            later = JOINED.get(m[1], m[1])
            if later != m[1] and f"({later[4:]})" in c[8]:
                late[later].append((at, c[1].strip()))
            else:
                words.append((at, c[1].strip()))
            for other, n in re.findall(r"(?:\((\d+\.\d+)\))?#(\d+)", c[8]):
                by_word[f"{m[1][:3]}.{other}" if other else m[1], int(n)].append(c[1].strip())
        full[m[1]] = in_order(words)
    full |= {ref: in_order(words) for ref, words in late.items()}
    return full, by_word


class Media:
    """What Hinneh has for each verse. It numbers verses as Hebrew Bibles do."""

    def __init__(self):
        self.lessons, self.scenes, self.readings = {}, {}, {}
        self.clips, self.icons, self.lemma_icons = {}, {}, {}
        self.files = {}
        library = json.load(open(f"{HINNEH}/library-chirho/books-chirho.json", encoding="utf-8"))["books_chirho"]
        library = [b for b in library if b["testament_chirho"] == "old"]
        assert len(library) == len(BOOKS)
        for (code, _), b in zip(BOOKS, library):
            own = lambda ref: f"{code}.{ref.split('.', 1)[1]}"
            for n in range(1, b["chapter_count_chirho"] + 1):
                text, audio, media = (self.load(k, b["slug_chirho"], n) for k in ("content", "audio", "media"))
                for v in text["verses_chirho"]:
                    self.lessons[own(v["id_chirho"])] = v["tokens_chirho"]
                for s in media.get("scenes_chirho", []):
                    self.scenes[own(s["lesson_id_chirho"])] = s
                for r in audio.get("readings_chirho", []):
                    self.readings[own(r["lesson_id_chirho"])] = r
                for c in audio.get("clips_chirho", []):
                    self.clips[own(c["lesson_id_chirho"]), c["token_id_chirho"]] = c
                for i in media.get("icons_chirho", []):
                    self.icons[own(i["lesson_id_chirho"]), i["token_id_chirho"]] = i
                for i in media.get("lemma_icons_chirho", []):
                    self.lemma_icons[i["lemma_id_chirho"], i["lemma_augment_chirho"]] = i

    def load(self, what, slug, n):
        path = pathlib.Path(HINNEH, f"{what}-chirho", slug, f"chapter-{n:02d}-chirho.json")
        if not path.exists():
            path = path.with_name(f"chapter-{n:03d}-chirho.json")
        assert path.exists() or what != "content", path
        return json.loads(path.read_text("utf-8")) if path.exists() else {}

    def file(self, asset):
        path, sha = asset["asset_path_chirho"], asset["sha256_chirho"]
        name = sha[:16] + pathlib.Path(path).suffix
        assert self.files.setdefault(name, [path, sha])[1] == sha
        return name

    def picture(self, asset):
        return asset and {"file": self.file(asset), "alt": re.sub(r"^Draft illustration intended for [^:]+:\d+: ", "", asset["alt_chirho"])}

    def reading(self, hebrew_ref):
        reading = self.readings.get(hebrew_ref)
        return reading and {"file": self.file(reading)}

    def add(self, hebrew_ref, words):
        """Gives the words of one Hebrew Bible verse their recordings and pictures."""
        tokens = self.lessons.get(hebrew_ref, [])
        # A recording says the word as read (qere), where that differs from what is written.
        said = [consonants("".join(q["text_chirho"] for q in t.get("qere_chirho") or []) or t["text_chirho"]) for t in tokens]
        matched = {}
        # Only words the two texts share: otherwise a recording would say another word.
        for a, b, size in difflib.SequenceMatcher(None, [consonants(w["text"]) for w in words], said, False).get_matching_blocks():
            matched |= {a + i: tokens[b + i] for i in range(size)}
        for i, word in enumerate(words):
            token = matched.get(i)
            clip = token and self.clips.get((hebrew_ref, token["id_chirho"]))
            word["audio"] = clip and {"file": self.file(clip), "start": round(clip["start_offset_chirho"], 3), "end": round(clip["end_offset_chirho"], 3)}
            drawable = word["kind"] in ("noun", "verb", "adjective", "number", "name") and word["lemma_id"] not in NO_ICON
            icon = token and drawable and (
                self.icons.get((hebrew_ref, token["id_chirho"]))
                or self.lemma_icons.get((token["lemma_id_chirho"], token["lemma_augment_chirho"])))
            word["icon"] = self.picture(icon) if icon else None


def tidy(glosses):
    """Drops place names, usage codes and repeats from an ordinary word's meanings."""
    clean = []
    for g in glosses:
        g = re.sub(r"[\[({].*?[\])}]\+?|[{}\[\]+]", "", g).replace("|", "/").strip(" /")
        if g and g.lower() not in (c.lower().removeprefix("to ") for c in clean) and g not in clean:
            clean.append(g)
    return [g for g in clean if g[0].islower() or g == "I"] or clean or glosses[:1]


# Where the source explains a meaning only by a grammar note.
MEANINGS = {"PERSON": "the person, as in “his face” for “him”"}


STEM = re.compile(r"^\((Qal|Hiph|Hithp|(?:Ni|Pi|Hi|Ho|Pu|Po|Pa|Pe|Ha|A|I|Sh|Ti)[a-z]*(?:al|el|il|oel|eel|aal))\)\s*")
SHORT = {"Hiph": "Hiphil", "Hithp": "Hithpael"}


def definitions(outline):
    """The dictionary's outline of a word as [{stem, meanings}]. Empty if it has only one meaning."""
    text = re.split(r"<br>\s*(?:Aramaic|Hebrew) equivalent|Also means", outline, flags=re.I)[0]
    items = []
    for line in re.split(r"<br>|\s(?=\d+(?:[a-z]+\d*)*\) )", text, flags=re.I):
        line = re.sub(r"<[^>]+>|\((?:TWOT|BDB)\)", "", line).strip()
        if m := re.match(r"(\d+(?:[a-z]+\d*)*[a-z]*)\)\s*(.*)", line):
            items.append((m[1], m[2].strip()))
    groups, stems = [], {}
    for i, (number, line) in enumerate(items):
        if m := STEM.match(line):
            stems[number], line = SHORT.get(m[1], m[1]), line[m.end():].strip()
        has_parts = i + 1 < len(items) and items[i + 1][0].startswith(number) and items[i + 1][0] != number
        if has_parts or not line:  # Its parts say the same in more detail.
            continue
        stem = next((stems[number[:n]] for n in range(len(number), 0, -1) if number[:n] in stems), None)
        line = re.sub(r"\s+", " ", re.sub(r"^\(.*?\)\s*$", "", line))
        if not groups or groups[-1]["stem"] != stem:
            groups.append({"stem": stem, "meanings": []})
        if line and line not in groups[-1]["meanings"]:
            groups[-1]["meanings"].append(line)
    groups = [g for g in groups if g["meanings"]]
    return groups if sum(len(g["meanings"]) for g in groups) > 1 else []


def meaning_label(use):
    """"spirit:2_breath;_wind" as "breath, wind". None where the word has one meaning, or is part of a name."""
    if "@" in use or not (m := re.search(r":\d+_(.+)", use)):
        return None
    for note, label in MEANINGS.items():
        if f"({note}" in m[1]:
            return label
    label = re.sub(r"\[.*?\]|\([A-Z.]+\)", "", m[1]).replace("_", " ").replace("|", ", ")
    label = re.sub(r"(\w)\(", r"\1 (", re.sub(r"\)(\w)", r") \1", label))
    label = ", ".join(t for t in (t.strip() for t in re.split(r"[;,]", label)) if t)
    return label.replace("allegience", "allegiance") or m[1].strip("[]").split("]")[0].strip("[").replace("_", " ")


def add_meanings(lemmas, uses, verses):
    """Gives each word with several meanings their list, and each use the one it has."""
    for k, found in uses.items():
        groups = collections.defaultdict(list)
        for label, ref, word in found:
            groups[label].append((ref, word))
        if len(groups) < 2:
            continue
        ranked = sorted(groups.items(), key=lambda g: -len(g[1]))
        lemmas[k]["senses"] = []
        for i, (label, places) in enumerate(ranked):
            for _, word in places:
                word["sense"] = i

            def clumsy(place):  # A clear example is short, and its Arabic is one or two words.
                ref, word = place
                arabic = (word["arabic"] or "- - - - -").split()
                return (len(arabic) > 2, len(word["parts"]) > 2, not word["audio"], abs(len(verses[ref]) - 9))

            ref, word = min(places, key=clumsy)
            lemmas[k]["senses"].append({"meaning": label, "count": len(places), "example": {"verse": ref} | {f: word[f] for f in ("text", "arabic", "audio")}})


def kind(code, aramaic=False):
    """The word class used for colours, from one part of a parsing code."""
    if aramaic and code[:2] == "Ta":  # Aramaic puts "the" at the end of a word
        return "article"
    if code[:2] in ("Np", "Ng"):
        return "name"
    if code[:2] in ("Ac", "Ao"):
        return "number"
    return {"N": "noun", "V": "verb", "A": "adjective", "R": "preposition", "P": "pronoun", "S": "pronoun",
            "C": "and", "c": "and"}.get(code[:1], "article" if code[:2] == "Td" else "particle")


def main():
    (ar, ar_words), (ids, dictionary), media = arabic(), lexicon(), Media()
    counts = collections.defaultdict(collections.Counter)  # {word: {book: uses}}
    verses, by_hebrew, covers, lemmas = {}, {}, {}, {}
    uses = collections.defaultdict(list)  # {word: [(meaning, verse, its use there)]}
    senses, kinds = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for path in HEB:
        for line in open(path, encoding="utf-8-sig"):
            m = re.match(r"([1-3A-Z]\w{2})\.(\d+\.\d+)(?:\((\d+\.\d+)\))?#(\d+)=(\S*)", line)
            if not m or m[5] == "X":  # X: restored from other ancient versions, not in the Hebrew text
                continue
            c = line.rstrip("\n").split("\t")
            main_strong = re.search(r"\{(H\d{4}[A-Z]?)", c[4])
            if not main_strong:
                continue
            k = ids.get(main_strong[1], main_strong[1])
            ref, hebrew_ref = with_title(f"{m[1]}.{m[2]}"), f"{m[1]}.{m[3] or m[2]}"
            counts[k][m[1]] += 1
            tags = [t for t in re.split(r"[/\\]", c[11]) if "=" in t and not t.strip("{}").startswith(ENDINGS)]
            lemma = sense = use = None
            main_part = 0
            for at, t in enumerate(tags):
                f = t.strip("{}").split("=")
                if t.startswith("{"):
                    lemma, main_part = f[1], at
                    sense = f[2].split("»")[0].lstrip(": ").replace("_", " ") if len(f) > 2 else ""
                    use = meaning_label(f[2].split("»")[1]) if len(f) > 2 and "»" in f[2] else None
            # After a backslash comes punctuation. A part without a code is a joining mark or space.
            split = lambda text: re.sub(r"\\[^/]*", "", text).split("/")
            codes, hebrew = split(c[5]), split(c[1])
            assert len(hebrew) == len(codes), (ref, c[1], c[5])
            codes[0] = re.sub(r"^[HA]", "", codes[0])
            aramaic = c[5][0] == "A"
            parts = []
            for at, (text, code) in enumerate(zip(hebrew, codes)):
                if code and text:
                    parts.append((text, code, at == main_part))
                elif text:
                    parts[-1] = (parts[-1][0] + text.replace(" ", "\u00a0"), *parts[-1][1:])
            main_code = next((code for _, code, is_main in parts if is_main), parts[-1][1])
            word = {
                "n": 0, "text": "".join(t for t, _, _ in parts),
                "parts": [{"text": t, "kind": kind(code, aramaic)} for t, code, _ in parts],
                "kind": kind(main_code),
                "translit": c[2].replace("/", "").strip(), "gloss": re.sub(r"<([^>]*)>", r"(\1)", re.sub(r"\s*/\s*", " ", c[3]).replace("<obj.>", "(object marker)")).strip(),
                "lemma_id": k, "morph": c[5][0] + "/".join(code for _, code, _ in parts), "arabic": " ".join(ar_words.get((hebrew_ref, int(m[4])), [])) or None,
            }
            verses.setdefault(ref, []).append(word)
            if use:
                uses[k].append((use, ref, word))
            by_hebrew.setdefault(hebrew_ref, []).append(word)
            covers.setdefault(hebrew_ref, collections.Counter())[ref] += 1
            lemmas.setdefault(k, {"id": k, "lemma": dictionary.get(k, (lemma,))[0]})
            kinds[k][word["kind"]] += 1
            if sense:
                senses[k][sense] += 1
    for hebrew_ref, words in by_hebrew.items():
        media.add(hebrew_ref, words)
    add_meanings(lemmas, uses, verses)
    for k, e in lemmas.items():
        e["counts"] = {b: counts[k][b] for b, _ in BOOKS if counts[k][b]}
        e["kind"] = kinds[k].most_common(1)[0][0]
        meaning = dictionary.get(k, ("", "", ""))[1]
        common = [s for s, _ in senses[k].most_common(3)]
        if e["kind"] == "name" or not meaning:
            e["glosses"] = common[:2] or [meaning or "(no short meaning)"]
        else:
            e["glosses"] = tidy([meaning, *common])[:3]
            if "senses" not in e and (found := definitions(dictionary[k][2])):
                e["definitions"] = found
    related = json.load(open("data/related_arabic.json", encoding="utf-8"))
    for k, v in related["words"].items():
        lemmas[k]["related"] = v
    for k, (form, glosses) in related["display"].items():
        lemmas[k]["lemma"] = form or lemmas[k]["lemma"]
        lemmas[k]["glosses"] = glosses or lemmas[k]["glosses"]
    for fam in related["families"]:
        for k in fam["members"]:
            lemmas[k].setdefault("family", []).extend(x for x in fam["members"] if x != k)
            lemmas[k]["root"] = fam["root"]


    sources = collections.defaultdict(list)  # {verse: [(Hebrew Bible verse, words from it)]}
    for hebrew_ref, parts in covers.items():
        for ref, size in parts.items():
            sources[ref].append((hebrew_ref, size))
    chapters = {}
    for ref, words in verses.items():
        for n, word in enumerate(words, 1):
            word["n"] = n
        book, chapter, number = ref.split(".")
        # Verse 1 of a psalm can hold a title too: the picture and the verse itself come last.
        scene = sources[ref][-1][0] if book == "Psa" else max(sources[ref], key=lambda s: s[1])[0]
        # A reading is used only where it says these words and no others.
        readings = [media.reading(h) if len(covers[h]) == 1 else None for h, _ in sources[ref]]
        chapters.setdefault((book, int(chapter)), []).append({
            "id": ref, "number": int(number), "arabic": ar[ref], "words": words,
            "scene": media.picture(media.scenes.get(scene)), "readings": readings if all(readings) else [],
        })

    index, packed, at = [], [], 0
    numbered = {k: i for i, k in enumerate(sorted(lemmas))}
    for code, names in BOOKS:
        english, arabic_name = names.split("|")
        book = {"id": code, "name": english, "arabic": arabic_name, "chapters": []}
        for number in range(1, 1 + max(n for b, n in chapters if b == code)):
            found = chapters[code, number]
            assert [v["number"] for v in found] == list(range(1, len(found) + 1)), (code, number)
            times = collections.Counter(numbered[w["lemma_id"]] for v in found for w in v["words"])
            data = zlib.compress(dump({"book": code, "number": number, "verses": found}), 9)
            book["chapters"].append({"verses": len(found), "at": at, "length": len(data), "uses": sorted(times.items())})
            packed.append(data)
            at += len(data)
            # One use of each word, preferably with a recording, for the word lists and reviews.
            for v in found:
                for w in v["words"]:
                    e = lemmas[w["lemma_id"]]
                    e["icon"] = e.get("icon") or w["icon"]
                    if "example" not in e or (w["audio"] and not e["example"]["audio"]):
                        e["example"] = {"verse": v["id"]} | {k: w[k] for k in ("text", "arabic", "audio")}
        index.append(book)
    head = zlib.compress(dump({"books": index, "lemmas": {k: lemmas[k] for k in sorted(lemmas)}}), 9)
    pathlib.Path("data/bible.pack").write_bytes(struct.pack("<I", len(head)) + head + b"".join(packed))
    lines = [sha if path == RECORDING.format(sha) else f"{sha} {path}" for path, sha in sorted(media.files.values(), key=lambda f: f[1])]
    pathlib.Path("data/media.pack").write_bytes(zlib.compress("\n".join(lines).encode(), 9))

    for code, _ in BOOKS:
        vs = [v for (b, _), c in chapters.items() if b == code for v in c]
        ws = [w for v in vs for w in v["words"]]
        part = lambda found, all: f"{100 * sum(map(bool, found)) / len(all):4.0f}%"
        print(code, f"{len(vs):5} verses", "| words with Arabic", part((w["arabic"] for w in ws), ws), "sound", part((w["audio"] for w in ws), ws),
              "picture", part((w["icon"] for w in ws), ws), "| verses read", part((v["readings"] for v in vs), vs), "scene", part((v["scene"] for v in vs), vs))
    print(len(verses), "verses;", sum(map(len, verses.values())), "words;", len(lemmas), "lemmas;", len(media.files), "media files")


def dump(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


main()
