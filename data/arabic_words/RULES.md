# Arabic under each Hebrew word

There is a file for each book, such as `Gen.txt`. Each line is a verse: its reference, a tab, then one Arabic entry for every Hebrew word, in the Hebrew order, separated by `|`. The learner sees each entry under its Hebrew word. It must be honest to the Hebrew first, and use the Van Dyck's vocabulary second.

`python3 -I tools/arabic_words.py show Gen 1` prints a chapter to work from: for each word its number, the Hebrew, the grammar of its parts, the English, and the Van Dyck's word if there is one.

1. **Exactly what this Hebrew word says, no more and no less.** Its "and" (C), article (Td), preposition (R) and pronoun (S) all appear, in its own entry. What the Hebrew word doesn't have is left out, even if the Van Dyck has it: וְהָאָרֶץ is وَالأَرْضُ (Van Dyck: الأَرْضُ) and הָיְתָה is كَانَتْ (Van Dyck: وَكَانَتِ).
2. **The Van Dyck's word, if it means what the Hebrew word means.** Change only its prefixes, ending, number or tense. If the Van Dyck is free here, has a different word, or has nothing, use the plainest word with the Hebrew's meaning, preferring one the Van Dyck uses elsewhere, or a close relative of the Hebrew word that modern readers understand in this sense.
3. **Verbs** keep the Hebrew person and number. "And" with a narrative verb (Vqw and the like) is وَ with the past: וַיֹּאמֶר is وَقَالَ, never فَقَالَ. "And" with a Vqq verb that looks forward is وَ with the present. Commands stay commands. A participle is a participle (رَافٌّ), unless only a verb is natural. An infinitive is a verbal noun: לֵאמֹר is قَائِلاً.
4. **Gender** follows the Arabic noun, so that the Arabic is correct. God (אֱלֹהִים) takes the singular.
5. **Nouns** keep their number. A noun in the construct state (ending in `c`) has no الـ: רוּחַ אֱלֹהִים is رُوحُ | اللهِ. אֱלֹהִים is اللهُ for God, آلِهَةٌ for gods. יְהוָה is الرَّبُّ. Names are spelled as in the Van Dyck.
6. **Endings** are those the word would have in an Arabic sentence made of these entries in this order.
7. **The object marker** אֵת alone is `-`. With "and" it is وَ. With a pronoun it is إِيَّاهُ, إِيَّاهَا and so on. אֵת meaning "with" is مَعَ.
8. A word that Arabic needs and the Hebrew word doesn't have goes in parentheses, and only if the entry would be wrong without it. A Hebrew word is never left empty.
9. Full vowels as in the Van Dyck, with its spelling (الأَرْضُ, not الْأَرْضُ; اللهُ). No punctuation and no notes.

Settled while writing chapters 1–3, so that all chapters agree:

- הָאָדָם is الإِنْسَانُ. آدَمُ is only for the name (grammar Np).
- שָׁמַיִם is السَّمَاوَاتُ. אֶרֶץ and אֲדָמָה are الأَرْضُ. שָׂדֶה is الْحَقْلُ or, for wild animals and plants, الْبَرِّيَّةُ.
- כִּי is لأَنَّ or أَنَّ with the pronoun Arabic needs: لأَنَّهُ, أَنَّهَا. אֲשֶׁר is الَّذِي, الَّتِي or الَّذِينَ, or مَا after "all" and where it stands alone, or حَيْثُ for a place, even after an indefinite noun.
- הִנֵּה is هُوَذَا. יֵשׁ is يُوجَدُ. אֵין is لَيْسَ or لاَ يُوجَدُ. נָא is a polite word of its own: رَجَاءً. גַּם is أَيْضًا.
- לֵאמֹר is قَائِلاً, with the speaker's gender and number.
- אֶל is إِلَى, also after "said". לְ is لِ. בֵּין … וּבֵין is بَيْنَ … وَبَيْنَ. Drop a preposition only where it would make the Arabic wrong: "became (to)", "called (to)".
- Two people take the Arabic dual. Animals and things in the plural take the feminine singular.
- An infinitive before its own verb is a verbal noun: מוֹת תָּמוּת is مَوْتًا | تَمُوتُ.
- A participle with the article keeps it: הָרֹמֶשֶׂת is الدَّابَّةُ or الَّتِي تَدِبُّ.
- "Called" is دَعَا and يُدْعَى, not قَالَ.
- עֶבֶד is عَبْدٌ. בֵּן is ابْنٌ, بَنُو in the construct plural. בַּיִת is بَيْتٌ. אֹהֶל is خَيْمَةٌ. בְּרִית is عَهْدٌ. חֶסֶד is لُطْفٌ. נֶפֶשׁ is نَفْسٌ. פָּנִים is وَجْهٌ, and לִפְנֵי is أَمَامَ. עַתָּה is الآنَ.

Settled while writing chapters 4–50:

- A verb before its stated plural or dual subject is singular, as Arabic requires: וַיֹּאמְרוּ הָאֲנָשִׁים is وَقَالَ | الرِّجَالُ. Without a stated subject it keeps the Hebrew number.
- הִנְנִי is هأَنَذَا. אִישׁ … אָחִיו or רֵעֵהוּ is كُلُّ وَاحِدٍ … أَخِيهِ or صَاحِبِهِ. עַל־כֵּן is عَلَى | ذلِكَ. כִּי אִם is two entries: إِلاَّ | إِنْ, or بَلْ | إِنَّمَا.
- דִּבֶּר is تَكَلَّمَ. אָדוֹן is سَيِّدٌ or مَوْلًى, as the Van Dyck has it there. אֵל שַׁדַּי is اللهُ | الْقَدِيرُ. אַלּוּף is أَمِيرٌ.
- אַחֲרֵי הוֹלִידוֹ is بَعْدَ | أَنْ وَلَدَ. Ages keep the Hebrew order and each of its "years". "Teen" with a feminine noun is عَشْرَةَ.
- A name of a people in the singular stays singular: הַכְּנַעֲנִי is الْكَنْعَانِيُّ.
- After أَنْ, "be able", "refuse" and the like take أَنْ with a verb. Elsewhere an infinitive with בְּ or כְּ is عِنْدَ with a verbal noun.

For the books after Genesis:

- Aramaic (grammar starting with A) follows the same rules. Its ending ־ָא is the article.
- כֹּהֵן is كَاهِنٌ, נָבִיא نَبِيٌّ, מִזְבֵּחַ مَذْبَحٌ, אֲרוֹן تَابُوتٌ, עֹלָה مُحْرَقَةٌ, מִנְחָה تَقْدِمَةٌ, תּוֹרָה شَرِيعَةٌ, מִצְוָה وَصِيَّةٌ, מִשְׁפָּט حُكْمٌ, חֹק and חֻקָּה فَرِيضَةٌ, עָוֹן إِثْمٌ, פֶּשַׁע مَعْصِيَةٌ, חַטָּאת خَطِيَّةٌ or, for the offering, ذَبِيحَةُ خَطِيَّةٍ, עַם شَعْبٌ, גּוֹי أُمَّةٌ, לֵב قَلْبٌ, גֵּר غَرِيبٌ, עֵדָה جَمَاعَةٌ, שַׁבָּת سَبْتٌ, unless the Van Dyck there has another word with the same meaning.
- חֶסֶד is رَحْمَةٌ where the Van Dyck has that, otherwise لُطْفٌ. צֶדֶק and צְדָקָה are بِرٌّ or, where the Van Dyck has it, عَدْلٌ. אֱמֶת is حَقٌّ or أَمَانَةٌ, as the Van Dyck has it.
- אֲדֹנָי יְהוִה is السَّيِّدُ | الرَّبُّ. יְהוָה צְבָאוֹת is رَبُّ | الْجُنُودِ. נְאֻם יְהוָה is قَوْلُ | الرَّبِّ. אֹהֶל מוֹעֵד is خَيْمَةُ | الاجْتِمَاعِ. סֶלָה is سِلاَهْ.
- The ordinary words and choices of the Van Dyck in a poem or a prophecy stay, as long as they say what this Hebrew word says. Where the Hebrew is hard, follow the English gloss.

Settled while writing Exodus to Deuteronomy:

- Names of people, peoples and places are spelled as the Van Dyck spells them in that verse.
- "And" opening the result of a condition, or continuing a law or a command, is وَ with the present: וְשָׂרַפְתָּ is وَتَحْرِقُ, never فَ. "So that" after "and" is وَ with the subjunctive: וְיַעַבְדֻנִי is وَيَعْبُدُونِي.
- כִּי meaning "when" or "if" is إِذَا, and after a negative, "but", it is بَلْ. אִם is إِنْ, also in an oath. An infinitive before its verb stays: מוֹת יוּמָת is مَوْتًا | يُقْتَلُ or يُمَاتُ, as the Van Dyck has the verb.
- "Two" before an indefinite noun is اثْنَيْنِ | رَجُلَيْنِ. "The two" is كِلاَ or كِلْتَا. אִישׁ אִישׁ is كُلُّ | إِنْسَانٍ.
- עוֹלָם after another noun is أَبَدٍ: חֻקַּת עוֹלָם is فَرِيضَةُ | أَبَدٍ. בֵּין הָעַרְבָּיִם is بَيْنَ | الْعِشَاءَيْنِ. וָמַעְלָה is وَصَاعِدًا. מִי יִתֵּן is مَنْ | يُعْطِي.
- הִקְרִיב is قَرَّبَ, הִקְטִיר أَوْقَدَ, אִשֶּׁה وَقُودٌ, רֵיחַ נִיחֹחַ رَائِحَةُ | سَرُورٍ, שְׁלָמִים سَلاَمَةٌ, כִּפֶּר كَفَّرَ. נַחֲלָה is مِيرَاثٌ or نَصِيبٌ. מִשְׁפָּחָה is عَشِيرَةٌ, נָשִׂיא رَئِيسٌ, מַחֲנֶה مَحَلَّةٌ.
- נְאֻם of a person is وَحْيُ.
- A pronoun or preposition that only Arabic needs goes in parentheses: أَتَكَلَّمُ (بِهِ). אֲשֶׁר … שָׁם is حَيْثُ … هُنَاكَ.
