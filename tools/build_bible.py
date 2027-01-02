#!/usr/bin/env python3
"""Builds data/bible.pack and data/media.pack, the Bible for the app.

Sources: STEPBible's tagged Hebrew OT and Greek NT, tagged Arabic (Van Dyck) and lexicon; Hinneh's lists of
pictures and recordings (the files themselves are downloaded by the app when first needed).

bible.pack: 4 bytes with the length of a compressed index, the index, then each chapter compressed.
media.pack: compressed lines "checksum [path]": SHA-256 and a path at Hinneh, or SHA-1 and a whole address.
A word recording's path follows from its checksum.

Run from the project root:  python3 -I tools/build_bible.py   (takes about a minute)
"""
import collections, difflib, difflib, glob, io, json, pathlib, re, struct, unicodedata, urllib.parse, zipfile, zlib

STEP = "reference/texts/stepbible-data"
HEB = sorted(glob.glob(f"{STEP}/Translators Amalgamated OT+NT/TAHOT *.txt"))
GREEK = sorted(glob.glob(f"{STEP}/Translators Amalgamated OT+NT/TAGNT *.txt"))
ARA = f"{STEP}/Tagged-Bibles/Arabic Bibles"
LEX = {"H": glob.glob(f"{STEP}/Lexicons/TBESH*.txt")[0], "G": glob.glob(f"{STEP}/Lexicons/TBESG*.txt")[0]}
EBIBLE = "reference/texts/ebible"
HINNEH = "reference/apps/hinneh/static"
TIMINGS = "reference/apps/gbt-study-app/database_builder/lib/src/audio/timing_data/timings_tk.csv"
RECORDING = "/audio-chirho/sha256-chirho/{}-chirho.mp3"
ENDINGS = ("H9014", "H9015", "H9016", "H9017", "H9018")  # maqqef, verse end and other punctuation
# Pictures for these would mislead: Hinneh shows a money bag for "to be", for example.
NO_ICON = {"H1961", "H3426", "H0369", "G1510", "G1096"}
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
Mal Malachi|ملاخي
Mat Matthew|متى
Mrk Mark|مرقس
Luk Luke|لوقا
Jhn John|يوحنا
Act Acts|أعمال الرسل
Rom Romans|رومية
1Co 1 Corinthians|كورنثوس الأولى
2Co 2 Corinthians|كورنثوس الثانية
Gal Galatians|غلاطية
Eph Ephesians|أفسس
Php Philippians|فيلبي
Col Colossians|كولوسي
1Th 1 Thessalonians|تسالونيكي الأولى
2Th 2 Thessalonians|تسالونيكي الثانية
1Ti 1 Timothy|تيموثاوس الأولى
2Ti 2 Timothy|تيموثاوس الثانية
Tit Titus|تيطس
Phm Philemon|فليمون
Heb Hebrews|العبرانيين
Jas James|يعقوب
1Pe 1 Peter|بطرس الأولى
2Pe 2 Peter|بطرس الثانية
1Jn 1 John|يوحنا الأولى
2Jn 2 John|يوحنا الثانية
3Jn 3 John|يوحنا الثالثة
Jud Jude|يهوذا
Rev Revelation|رؤيا يوحنا""".strip().splitlines()]
OLD, NEW = BOOKS[:39], BOOKS[39:]


def lexicon(letter):
    """Groups STEPBible's finer senses into dictionary words: {sense code: word id} and {word id: (form, meaning, outline)}."""
    ids, entries = {}, {}
    for line in open(LEX[letter], encoding="utf-8-sig"):
        c = line.split("\t")
        if len(c) < 7 or not re.match(r"[HG]\d{4}(?!\d)", c[0]):
            continue
        word, sense = c[0].strip().upper(), re.match(r"[HG]\d{4}[A-Z]?", c[1])[0]
        ids[sense] = word
        if letter == "G" and "a Form of" in c[1]:  # Such as "me" for "I".
            ids[sense] = c[2].strip()[:5]
            continue
        main = not re.search(r"= *(a |in |combination)", c[1])
        entry = (c[3].split(",")[0].strip(), c[6].split(":")[0].strip(), c[7] if len(c) > 7 else "")
        if word not in entries or (main and not entries[word][1]):
            entries[word] = (entry, main)
    return ids, {k: e for k, (e, _) in entries.items()}


def letters(text):
    """A word's letters without accents, vowel points or punctuation, for comparing spellings."""
    return re.sub(r"[^א-תα-ω]", "", unicodedata.normalize("NFD", text).lower().replace("ς", "σ"))


def with_title(ref):
    """A psalm's title is numbered 0. It is shown with verse 1, as in the Van Dyck."""
    return re.sub(r"\.0$", ".1", ref)


def in_order(words):
    return " ".join(t for _, t in sorted(words, key=lambda w: w[0]))


def places(verse, note):
    """The original words that an Arabic word translates: "#05" in this verse, "(3.1)#05" or "[3:1]#05" in another."""
    return [(f"{verse[:3]}.{other.replace(':', '.')}" if other else verse, int(n)) for other, n in re.findall(r"(?:[(\[](\d+[.:]\d+)[)\]])?#(\d+)", note)]


def arabic(testament):
    """{verse: full text}, {(Hebrew or Greek verse, word number): Arabic words} and, where the Van Dyck
    numbers a verse differently from the Greek, {(Greek verse, word number): Van Dyck verse}"""
    if testament == "new":
        text = open(glob.glob(f"{ARA}/*_NT_*.txt")[0], encoding="utf-8-sig").read()
    else:
        with zipfile.ZipFile(glob.glob(f"{ARA}/*_OT_*.zip")[0]) as z:
            text = io.TextIOWrapper(z.open(z.namelist()[0]), encoding="utf-8-sig").read()
    full, by_word, late, moved = {}, collections.defaultdict(list), collections.defaultdict(list), {}
    for m in re.finditer(r"^(\w{3}\.\d+\.\d+)\s*\n=+>>>\n.*?\n(.*?)<<<=+", text.replace("\r", ""), re.M | re.S):
        words = []
        for line in m[2].splitlines():
            c = line.split("\t")
            if testament == "new" and len(c) >= 9:
                for source, n in places(m[1], c[8]):
                    # A few words are listed twice. The verse with the Greek number wins.
                    if source == m[1] or (source, n) not in moved:
                        moved[source, n] = m[1]
            if len(c) < 9 or c[1].strip() in ("", "-"):
                continue
            at = int(re.search(r"\d+", c[0])[0])
            # The Van Dyck file joins two verses to the ones before them.
            later = JOINED.get(m[1], m[1])
            if later != m[1] and f"({later[4:]})" in c[8]:
                late[later].append((at, c[1].strip()))
            else:
                words.append((at, c[1].strip()))
            for source, n in places(m[1], c[8]):
                by_word[source, n].append(c[1].strip())
        full[m[1]] = in_order(words)
    full |= {ref: in_order(words) for ref, words in late.items()}
    return full, by_word, moved


def ebible(name, books):
    """{verse: text} of a Bible from eBible.org, which has one verse on a line."""
    lines = [line.rstrip("\n").split(" ", 2) for line in open(f"{EBIBLE}/{name}_vpl.txt", encoding="utf-8")]
    found = list(dict.fromkeys(line[0] for line in lines))
    assert len(found) == len(books), name
    codes = dict(zip(found, books))
    text = {f"{codes[book]}.{ref.replace(':', '.')}": " ".join(t.split()) for book, ref, t in lines}
    return text


def split(text, ref, start):
    """Gives the end of a verse, from `start`, a number of its own, as in the Van Dyck."""
    book, chapter, verse = ref.split(".")
    at = text[ref].index(start)
    text[f"{book}.{chapter}.{int(verse) + 1}"], text[ref] = text[ref][at:], text[ref][:at].strip()


def english_bible():
    text = ebible("engwebp", [b for b, _ in BOOKS])
    for n in (25, 26, 27):  # It has the end of Romans here, as most Greek manuscripts do.
        text[f"Rom.16.{n}"] = text.pop(f"Rom.14.{n - 1}")
    split(text, "1Ti.6.21", "Grace be")
    split(text, "3Jn.1.14", "Peace be")
    return text


def coptic_bible():
    """The text with church spelling, checked against Horner's edition.

    It has a few empty or misplaced verses, where the two differ. Those come from Horner, who has no accents."""
    books = [b for b, _ in NEW]
    church, horner = ebible("copcnt", books), ebible("copbhc", books)
    plain = lambda t: re.sub(r"\W|\d|_", "", unicodedata.normalize("NFD", t).lower())

    def alike(a, b, exact=False):
        a, b = plain(a), plain(b)
        match = difflib.SequenceMatcher(None, a, b, autojunk=False)
        rough = match.quick_ratio()  # Nearly the same letters: the slow comparison isn't needed.
        return rough if not exact and (rough > 0.93 or rough < 0.5) else match.ratio()

    last = {max((r for r in church if r.startswith(b)), key=lambda r: [int(n) for n in r.split(".")[1:]]) for b in books}
    text = {}
    for ref in {**church, **horner}:
        a, b = church.get(ref, ""), horner.get(ref, "")
        if not plain(b) and ref != "2Co.13.14":
            continue
        if ref in last and b:  # Without the note after the end of a book.
            words = a.split()
            a = " ".join(words[:max(range(1, len(words) + 1), key=lambda n: alike(" ".join(words[:n]), b, exact=True))])
        # Horner counts the last two verses of 2 Corinthians as one.
        if alike(a, b) < 0.7 and not ref.startswith("2Co.13."):
            text[ref] = b.lower()
            continue
        # The accent is written before its letter; Unicode puts it after.
        a = re.sub(r"\u2cff+\u0307?(\w)", "\\1\u0300", a).replace("\u2cff", "").replace("✠", "")
        text[ref] = re.sub(r"\s*\.[\s.]*$", ".", a).strip()
    split(text, "1Ti.6.21", "ⲡ̀ϩ̀ⲙⲟⲧ")
    text["2Co.13.14"] = text["2Co.13.14"].split("ⲁⲙⲏⲛ.")[0] + "ⲁⲙⲏⲛ."
    return text


class Media:
    """What Hinneh has for each verse. It numbers verses as Hebrew Bibles do."""

    def __init__(self):
        self.lessons, self.scenes, self.readings = {}, {}, {}
        self.clips, self.icons, self.lemma_icons = {}, {}, {}
        self.files = {}
        library = json.load(open(f"{HINNEH}/library-chirho/books-chirho.json", encoding="utf-8"))["books_chirho"]
        library.sort(key=lambda b: b["testament_chirho"] != "old")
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
        said = [letters("".join(q["text_chirho"] for q in t.get("qere_chirho") or []) or t["text_chirho"]) for t in tokens]
        matched = {}
        # Only words the two texts share: otherwise a recording would say another word.
        for a, b, size in difflib.SequenceMatcher(None, [letters(w["text"]) for w in words], said, False).get_matching_blocks():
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


def example(ref, word):
    """One use of a word, for the word lists and reviews."""
    return {"verse": ref} | {f: word[f] for f in ("text", "arabic", "literal", "audio") if f in word}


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
            lemmas[k]["senses"].append({"meaning": label, "count": len(places), "example": example(ref, word)})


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


def describe(lemmas, books, counts, kinds, senses, dictionary, outline):
    """Completes the dictionary entries: uses, word class and short meanings."""
    for k, e in lemmas.items():
        e["counts"] = {b: counts[k][b] for b, _ in books if counts[k][b]}
        e["kind"] = kinds[k].most_common(1)[0][0]
        meaning = dictionary.get(k, ("", "", ""))[1]
        common = [s for s, _ in senses[k].most_common(3)]
        if e["kind"] == "name" or not meaning:
            e["glosses"] = common[:2] or [meaning or "(no short meaning)"]
        else:
            e["glosses"] = tidy([meaning, *common])[:3]
            if "senses" not in e and (found := outline(dictionary[k][2])):
                e["definitions"] = found


def old_testament(media, en):
    """{dictionary word: entry} and {(book, chapter): verses}"""
    (ar, ar_words, _), (ids, dictionary) = arabic("old"), lexicon("H")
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
    literal = {}  # data/arabic_words/RULES.md describes it. Only some books have it.
    for path in glob.glob("data/arabic_words/*.txt"):
        for line in open(path, encoding="utf-8"):
            ref, entries = line.rstrip("\n").split("\t")
            literal[ref] = entries.split("|")
    assert literal.keys() <= verses.keys()
    for ref, entries in literal.items():
        assert len(entries) == len(verses[ref]), ref
        for word, entry in zip(verses[ref], entries):
            word["literal"] = entry
    add_meanings(lemmas, uses, verses)
    describe(lemmas, OLD, counts, kinds, senses, dictionary, definitions)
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
            "id": ref, "number": int(number), "arabic": ar[ref], "english": en[ref], "coptic": "", "words": words,
            "scene": media.picture(media.scenes.get(scene)), "readings": readings if all(readings) else [],
        })
    return lemmas, chapters


# Short meanings where the dictionary's are unclear on a card.
GREEK_MEANINGS = {
    "G3588": ["the"], "G1473": ["I", "me", "my"], "G4771": ["you", "your"], "G0846": ["he, she, it", "self, same"], "G3778": ["this"], "G3739": ["who, which"],
    "G1161": ["but", "and"], "G1722": ["in", "by, with"], "G1519": ["into, to"], "G3756": ["not"], "G3361": ["not"], "G1537": ["out of, from"], "G0575": ["from"],
    "G3754": ["that", "because"], "G2443": ["so that"], "G3956": ["all, every"], "G0444": ["human being, man"], "G1492": ["to see", "to know"], "G1096": ["to become", "to happen"],
    "G2192": ["to have"], "G5100": ["someone, something"], "G5101": ["who? what? why?"], "G4314": ["to, towards", "with"], "G1909": ["on, upon", "at"], "G2596": ["according to", "against"],
    "G4100": ["to believe, trust"], "G4102": ["faith"], "G5613": ["as, like"], "G3303": ["on the one hand"], "G0302": ["(makes a statement depend on something)"], "G0235": ["but"],
}

# The Greek parsing codes by word class. Any other code is a small word.
GREEK_KINDS = {"N": "noun", "V": "verb", "A": "adjective", "S": "adjective", "T": "article", "PREP": "preposition", "CONJ": "and",
               **dict.fromkeys("PRDIXFKCQ", "pronoun")}
ENGLISH_ONLY = re.compile(r"\[\d+\.\d+\]\s*|¶")


def greek_kind(code):
    if re.match(r"N-\w+-(P|L|PG|LG)\b", code):
        return "name"
    if "NUI" in code:
        return "number"
    return GREEK_KINDS.get(re.split(r"[- ]", code)[0], "particle")


def greek_definitions(entry):
    """The numbered meanings in a Greek dictionary entry, as `definitions` gives the Hebrew ones."""
    verb = re.search(r"<b>to ", entry)
    entry = re.sub(r"<re>.*?</re>|<ref.*?</ref>|\[in LXX.*?\]", "", entry, flags=re.S)
    found = []
    for line in re.split(r"__\(?[\dIVXa-z]+[.)]\s*", entry)[1:]:
        meaning = " ".join(re.findall(r"<b>(.*?)</b>", line)[:1])
        meaning = re.sub(r"<[^>]+>|[\u0370-\u03ff\u1f00-\u1fff\u0590-\u05ff]+", "", meaning)
        meaning = re.sub(r"\s+", " ", meaning.replace("\u00ad", "")).strip(" ,;:.()-")
        # These say where the word is used, not what it means.
        where = re.match(r"(of|in|with|without|from|by|as|generically|adverbially|absolutely|metaphorically|properly)\b", meaning, re.I)
        if 2 < len(meaning) < 90 and not where and (not verb or meaning.startswith("to ")) and meaning.lower() not in (f.lower() for f in found):
            found.append(meaning)
    return [{"stem": None, "meanings": found}] if len(found) > 1 else []


# How Greek is read today, which is how the recordings say it. Two letters together come first.
SAID = {"αι": "e", "ει": "i", "οι": "i", "υι": "i", "ου": "ou", "μπ": "b", "ντ": "nd", "γγ": "ng", "γκ": "ng", "γξ": "nx", "γχ": "nkh",
        **dict(zip("αβδεζηθικλμνξοπρστυφχψω", "a v dh e z i th i k l m n x o p r s t i f kh ps o".split()))}


def said(text):
    """A Greek word in Latin letters as the recordings say it, with a mark on the stressed vowel."""
    units = []  # [letter, stressed, starts a new sound]
    for c in unicodedata.normalize("NFD", text.lower().replace("ς", "σ")):
        if "α" <= c <= "ω":
            units.append([c, False, False])
        elif units and c in "\u0300\u0301\u0342":
            units[-1][1] = True
        elif units and c == "\u0308":
            units[-1][2] = True
    out, i = "", 0
    while i < len(units):
        pair = units[i][0] + units[i + 1][0] if i + 1 < len(units) and not units[i + 1][2] else ""
        size = 2 if pair in SAID or pair in ("αυ", "ευ", "ηυ") else 1
        here, after = pair if size == 2 else units[i][0], units[i + size][0] if i + size < len(units) else ""
        following = after + (units[i + size + 1][0] if i + size + 1 < len(units) else "")
        if here in ("αυ", "ευ", "ηυ"):
            sound = {"α": "a", "ε": "e", "η": "i"}[here[0]] + ("f" if not after or after in "θκξπσστφχψ" else "v")
        elif here == "γ":
            sound = "y" if after and (after in "εηιυ" or following in ("αι", "οι")) else "gh"
        else:
            sound = SAID[here]
        if any(u[1] for u in units[i:i + size]):
            sound = unicodedata.normalize("NFC", re.sub("ou|[aeiou]", lambda m: m[0] + "\u0301", sound, count=1))
        out += sound
        i += size
    return out


def readings():
    """{verse: where it is in the recording of its chapter}"""
    files = {(book, chapter): (path, sha) for book, chapter, path, sha in json.load(open("data/greek_readings.json", encoding="utf-8"))["files"]}
    found = {}
    for line in open(TIMINGS, encoding="utf-8"):
        c = line.strip().split(",")
        if c[0] == "id":
            continue
        book, chapter, verse = int(c[1]) // 10**6 - 40, int(c[1]) // 1000 % 1000, int(c[1]) % 1000
        path, sha = files[book, chapter]
        url = "https://archive.org/download/acts-19-28/" + urllib.parse.quote(path)
        found[f"{NEW[book][0]}.{chapter}.{verse}"] = {"asset_path_chirho": url, "sha256_chirho": sha}, float(c[3]), float(c[4])
    return found


def hebrew_behind(entry, kind, by_form):
    """The Hebrew words that the Greek Old Testament most often translates with this one, as word ids."""
    found = []
    if m := re.search(r"\[in LXX(.*?)\]", entry, re.S):
        for form in re.findall(r"[\u05d0-\u05ea][\u0590-\u05ff]*", m[1]):
            pointed = unicodedata.normalize("NFC", form)
            options = by_form.get(pointed) or by_form.get(letters(form), [])
            same = [o for o in options if o["kind"] == kind]
            # Without vowels a form can be several words: then only one of the same class is safe enough.
            best = max(same, key=lambda o: sum(o["counts"].values()), default=options[0] if by_form.get(pointed) else None)
            if best and best["id"] not in found:
                found.append(best["id"])
    return found[:3]


def received(c, number):
    """One Greek word as the Received Text has it, which the Van Dyck translates: (text, transliteration,
    English, code, what modern editions have). None if it isn't in that text."""
    text, translit = re.match(r"(.*?)\s*\((.*)\)\s*$", c[1]).groups()
    has = lambda editions: bool(re.search(r"\bTR\b", editions))
    main = (text, translit, c[2], c[3])
    if has(c[5]):
        return *main, ({"text": None, "gloss": None} if "N" not in number and "K" in number else None)
    for option in re.split(r"\s¦\s", " ¦ ".join(x for x in c[6:8] if x)):
        m = re.match(r"(\S+.*?)\s*\((?:\w=)?(.*?)\)\s*(.*?)\s+-\s+([GH]\d{4}.*?)\s+in:(.*)", option)
        if m and has(m[5]):
            differs = "(K)" in number or "(O)" in number
            return m[1], m[2], m[3], m[4], {"text": re.sub(r"[¶,.·;]", "", text).strip(), "gloss": ENGLISH_ONLY.sub("", c[2]).strip(" ,.;:")} if differs else None
    return None


def new_testament(media, hebrew, en):
    (ar, ar_words, moved), (ids, dictionary) = arabic("new"), lexicon("G")
    counts, kinds, senses = (collections.defaultdict(collections.Counter) for _ in range(3))
    verses, lemmas, uses, left_out = {}, {}, collections.defaultdict(list), collections.defaultdict(list)
    sources, parts, previous, ref = collections.defaultdict(collections.Counter), collections.defaultdict(set), "", ""
    for path in GREEK:
        for line in open(path, encoding="utf-8-sig"):
            m = re.match(r"(\w{3}\.\d+\.\d+)\S*?#(\d+)=(\S+)\t", line)
            if not m:
                continue
            c = line.rstrip("\n").split("\t")
            source, n = m[1], int(m[2])
            if "N" in m[3] or "O" in m[3] or source != previous:
                ref, previous = moved.get((source, n), source), source
            # Otherwise only the Received Text has the word, and it stays with the one before unless the Van Dyck places it.
            ref = moved.get((source, n), ref)
            sources[ref][source] += 1
            parts[source].add(ref)
            if not (found := received(c, m[3])):
                if "N" in m[3]:
                    left_out[ref].append(re.sub(r"\s*\(.*|[¶,.·;]", "", c[1]))
                continue
            text, translit, gloss, code, modern = found
            strong, code = code.split("=", 1)
            k = ids.get(strong, strong[:5])
            kind = greek_kind(code)
            form, short = (c[4].split("=", 1) + [""])[:2]
            word = {
                "n": 0, "text": unicodedata.normalize("NFC", re.sub(r"[¶¬]", "", text)).strip(), "parts": [], "kind": kind,
                "translit": said(text), "gloss": re.sub(r"<([^>]*)>", r"(\1)", ENGLISH_ONLY.sub("", gloss)).strip(" ,.;:·"),
                "lemma_id": k, "morph": code, "arabic": " ".join(ar_words.get((source, n), [])) or None,
            }
            word["parts"] = [{"text": word["text"], "kind": kind}]
            if modern:
                word["modern"] = modern
            verses.setdefault(ref, []).append(word)
            word["minor"] = "N" not in m[3]
            lemmas.setdefault(k, {"id": k, "lemma": dictionary.get(k, (form.split(",")[0],))[0]})
            use = c[9].split("»")[1] if c[9].startswith(":") and "»" in c[9] else ""
            if label := meaning_label(use.replace("|", ":", 1)):
                uses[k].append((label, ref, word))
            if short and c[3].startswith(strong):
                senses[k][short.split("  ")[0].strip()] += 1
    # Scrivener's text ends the letters with notes on who wrote them and where. They aren't in the Van Dyck.
    for book, _ in NEW[5:26]:
        last = verses[max((r for r in verses if r.startswith(book)), key=lambda r: [int(n) for n in r.split(".")[1:]])]
        amen = max((i for i, w in enumerate(last) if letters(w["text"]) == "αμην"), default=len(last))
        if all(w.get("minor") for w in last[amen + 1:]):
            del last[amen + 1:]
    counts.clear(), kinds.clear()
    for ref, words in verses.items():
        for w in words:
            counts[w["lemma_id"]][ref[:3]] += 1
            kinds[w["lemma_id"]][w["kind"]] += 1
            w.pop("minor", None)
        media.add(ref, words)
    for k in [k for k in lemmas if k not in counts]:
        del lemmas[k]
    for k, found in list(uses.items()):
        found = [u for u in found if "audio" in u[2]]  # Not the notes removed above.
        # The source notes the meaning only of some uses, and a single odd one is a slip.
        total, by_label = sum(counts[k].values()), collections.Counter(label for label, *_ in found)
        uses[k] = [] if 2 * len(found) < total else [u for u in found if by_label[u[0]] > 1 or total < 20]
    add_meanings(lemmas, uses, verses)
    describe(lemmas, NEW, counts, kinds, senses, dictionary, greek_definitions)
    for k, glosses in GREEK_MEANINGS.items():
        lemmas[k]["glosses"] = glosses
    by_form = collections.defaultdict(list)
    for e in hebrew.values():
        for form in {unicodedata.normalize("NFC", e["lemma"]), letters(e["lemma"])}:
            by_form[form].append(e)
    for k, e in lemmas.items():
        if k in dictionary and e["kind"] in ("noun", "verb", "adjective", "number") and (found := hebrew_behind(dictionary[k][2], e["kind"], by_form)):
            e["hebrew"] = found
    chapters, read, co = {}, readings(), coptic_bible()
    for ref in sorted(verses, key=lambda r: (r[:3], *map(int, r.split(".")[1:]))):  # Moved verses can be out of order.
        words = verses[ref]
        for n, word in enumerate(words, 1):
            word["n"] = n
        book, chapter, number = ref.split(".")
        source = sources[ref].most_common(1)[0][0]
        # A reading is used only where it says these words and no others.
        # The recording counts the end of 2 Corinthians as the Van Dyck does.
        reading = read.get(ref) if ref.startswith("2Co.13.") else read.get(source) if len(sources[ref]) == 1 and len(parts[source]) == 1 else None
        chapters.setdefault((book, int(chapter)), []).append({
            "id": ref, "number": int(number), "arabic": ar[ref], "english": en.get(ref, ""), "coptic": co.get(ref, ""), "words": words, "left_out": left_out[ref],
            "scene": media.picture(media.scenes.get(ref) or media.scenes.get(source)),
            "readings": [{"file": media.file(reading[0]), "start": reading[1], "end": reading[2]}] if reading else [],
        })
    return lemmas, chapters


def main():
    media, en = Media(), english_bible()
    lemmas, chapters = old_testament(media, en)
    greek, new_chapters = new_testament(media, lemmas, en)
    lemmas |= greek
    chapters |= new_chapters
    verses = [v for c in chapters.values() for v in c]
    index, packed, at = [], [], 0
    numbered = {k: i for i, k in enumerate(sorted(lemmas))}
    for code, names in BOOKS:
        english, arabic_name = names.split("|")
        book = {"id": code, "name": english, "arabic": arabic_name, "testament": "old" if [code, names] in OLD else "new", "chapters": []}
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
                        e["example"] = example(v["id"], w)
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
    print(len(verses), "verses;", sum(len(v["words"]) for v in verses), "words;", len(lemmas), "lemmas;", len(media.files), "media files")


def dump(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


main()
