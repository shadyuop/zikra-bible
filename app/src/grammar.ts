import { greekTopics } from './greek';

export interface Topic {
  id: string;
  title: string;
  body: string[];
  /** `hebrew` is the Hebrew or Greek form. */
  examples: { hebrew: string; arabic?: string; meaning: string }[];
}

const hebrewTopics: Topic[] = [
  {
    id: 'sounds',
    title: 'Sounds that match between Hebrew and Arabic',
    body: [
      'Many Hebrew and Arabic words come from the same root, but some letters changed in a regular way. Learn these matches and you will recognise words you have never studied.',
      'Matches are a clue, not proof. Always check the meaning: some words look alike and mean different things.',
    ],
    examples: [
      { hebrew: 'שׁ', arabic: 'س or ث', meaning: 'שָׁמַיִם / سَمَاء, sky; שְׁלִישִׁי / ثَالِث, third' },
      { hebrew: 'צ', arabic: 'ص or ض or ظ', meaning: 'אֶרֶץ / أَرْض, earth' },
      { hebrew: 'ז', arabic: 'ز or ذ', meaning: 'זֶרַע / زَرْع, seed; זָכָר / ذَكَر, male' },
      { hebrew: 'ח', arabic: 'ح or خ', meaning: 'חַי / حَيّ, alive; חֲמִישִׁי / خَامِس, fifth' },
      { hebrew: 'ע', arabic: 'ع or غ', meaning: 'עַל / عَلَى, on; עֶרֶב / غَرْب, evening / west' },
      { hebrew: 'י at the start', arabic: 'ي or و', meaning: 'יוֹם / يَوْم, day; יֶרֶק / وَرَق, green plants / leaves' },
    ],
  },
  {
    id: 'article',
    title: 'The article הַ',
    body: [
      'הַ is attached to the front of a noun, like الـ in Arabic. It usually doubles the next letter, much like a sun letter.',
      'An adjective that describes a definite noun takes הַ too, just as in Arabic.',
      'After the prepositions בְּ, כְּ and לְ the ה often disappears and only its vowel remains.',
    ],
    examples: [
      { hebrew: 'הַשָּׁמַיִם', arabic: 'السَّمَاوَات', meaning: 'the heavens' },
      { hebrew: 'לָאוֹר', arabic: 'لِلنُّور', meaning: 'to the light' },
    ],
  },
  {
    id: 'object',
    title: 'The object marker אֵת',
    body: [
      'אֵת comes before a definite direct object. It has no meaning of its own, so it is not translated.',
      'Arabic shows the object with the ending ـَ instead. The rare Arabic إِيَّا plays a similar role.',
    ],
    examples: [{ hebrew: 'בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם', arabic: 'خَلَقَ اللهُ السَّمَاوَاتِ', meaning: 'God created the heavens' }],
  },
  {
    id: 'construct',
    title: 'Two nouns together (construct)',
    body: [
      'Hebrew joins two nouns to mean "X of Y", exactly like الإضافة. The first noun may change its form and never takes הַ.',
      'If the second noun is definite, the whole phrase is definite.',
    ],
    examples: [
      { hebrew: 'רוּחַ אֱלֹהִים', arabic: 'رُوحُ اللهِ', meaning: 'the spirit of God' },
      { hebrew: 'פְּנֵי הַמָּיִם', arabic: 'وَجْهُ الْمِيَاهِ', meaning: 'the surface of the waters' },
    ],
  },
  {
    id: 'perfect',
    title: 'The perfect: a completed action',
    body: [
      'The perfect adds endings to the root, like الفعل الماضي. It usually describes something finished.',
      'With וְ in front it can point to the future or to a purpose. This is called the sequential perfect.',
    ],
    examples: [
      { hebrew: 'בָּרָא', arabic: 'خَلَقَ', meaning: 'he created' },
      { hebrew: 'הָיְתָה', arabic: 'كَانَتْ', meaning: 'she / it was' },
    ],
  },
  {
    id: 'imperfect',
    title: 'The imperfect, and wishes',
    body: [
      'The imperfect adds letters to the front, like الفعل المضارع. It describes something unfinished, repeated or in the future.',
      'The jussive is a wish or command about someone else: "let there be". It is often slightly shorter than the imperfect. Arabic uses لِـ with المضارع المجزوم.',
    ],
    examples: [
      { hebrew: 'יְהִי אוֹר', arabic: 'لِيَكُنْ نُورٌ', meaning: 'let there be light' },
      { hebrew: 'נַעֲשֶׂה', arabic: 'نَعْمَلُ', meaning: 'let us make' },
    ],
  },
  {
    id: 'wayyiqtol',
    title: 'Telling a story: וַיֹּאמֶר',
    body: [
      'This form looks like an imperfect, but with וַ and a doubled letter in front it tells the next event in a story. Translate it as past: "and he said".',
      'It is the most important verb form in Hebrew stories. Arabic has a similar surprise: لَمْ يَكْتُبْ looks present but means past.',
    ],
    examples: [
      { hebrew: 'וַיֹּאמֶר אֱלֹהִים', arabic: 'وَقَالَ اللهُ', meaning: 'and God said' },
      { hebrew: 'וַיַּרְא', arabic: 'وَرَأَى', meaning: 'and he saw' },
    ],
  },
  {
    id: 'participle',
    title: 'The participle',
    body: [
      'The participle describes someone doing an action, like اسم الفاعل. It can act as a verb, an adjective or a noun.',
      'It has no tense of its own, so the context decides.',
    ],
    examples: [{ hebrew: 'מְרַחֶפֶת', arabic: 'تَرِفُّ', meaning: 'hovering' }],
  },
  {
    id: 'infinitive',
    title: 'The infinitive',
    body: ['The infinitive names the action without saying who does it. With לְ it means "to do", close to لِـ with a verb or a مصدر.'],
    examples: [{ hebrew: 'לְהַבְדִּיל', arabic: 'لِتَفْصِلَ', meaning: 'to separate' }],
  },
  {
    id: 'imperative',
    title: 'Commands',
    body: ['The imperative gives a direct command, like فعل الأمر. It is close to the imperfect without its front letter.'],
    examples: [{ hebrew: 'פְּרוּ וּרְבוּ', arabic: 'أَثْمِرُوا وَاكْثُرُوا', meaning: 'be fruitful and multiply' }],
  },
  {
    id: 'patterns',
    title: 'Verb patterns (أوزان)',
    body: [
      'Hebrew puts a root into patterns that change its meaning, just as Arabic does. The comparisons below are close, not exact.',
    ],
    examples: [
      { hebrew: 'Qal', arabic: 'فَعَلَ', meaning: 'the basic meaning' },
      { hebrew: 'Niphal', arabic: 'اِنْفَعَلَ', meaning: 'passive or reflexive' },
      { hebrew: 'Piel', arabic: 'فَعَّلَ', meaning: 'doubled middle letter; often stronger or causing a state' },
      { hebrew: 'Hiphil', arabic: 'أَفْعَلَ', meaning: 'causing the action' },
    ],
  },
  {
    id: 'nouns',
    title: 'Gender and number',
    body: [
      'Nouns are masculine or feminine. Feminine nouns often end in ־ָה or ־ת, like ة.',
      'The usual plurals are ־ִים (masculine) and ־וֹת (feminine), like ـِينَ and ـَات.',
    ],
    examples: [
      { hebrew: 'יָמִים', arabic: 'أَيَّام', meaning: 'days' },
      { hebrew: 'מְאֹרֹת', arabic: 'أَنْوَار', meaning: 'lights' },
    ],
  },
  {
    id: 'suffixes',
    title: 'Attached pronouns',
    body: ['Pronouns join the end of nouns, verbs and prepositions, as in كِتَابُهُ and رَآهُ.'],
    examples: [
      { hebrew: 'לְמִינוֹ', arabic: 'كَجِنْسِهِ', meaning: 'according to its kind' },
      { hebrew: 'אֹתָם', arabic: 'إِيَّاهُمْ', meaning: 'them' },
    ],
  },
  {
    id: 'prefixes',
    title: 'Small words attached to the front',
    body: ['וְ "and", בְּ "in", לְ "to" and כְּ "like" join the next word. They match وَ, بِـ, لِـ and كَـ. מִן "from" can shrink to מִ.'],
    examples: [{ hebrew: 'בְּרֵאשִׁית', arabic: 'فِي الْبَدْء', meaning: 'in the beginning' }],
  },
  {
    id: 'aramaic',
    title: 'Aramaic parts',
    body: [
      'A few parts of the Old Testament are in Aramaic, a sister language of Hebrew: most of Daniel 2–7, parts of Ezra 4–7, and Jeremiah 10:11.',
      'Aramaic puts "the" at the end of a word (־ָא) instead of the front. Its usual masculine plural is ־ִין, like Arabic ـِين.',
      'Some letters match Arabic differently from Hebrew: Aramaic דְּהַב is Hebrew זָהָב and Arabic ذَهَب.',
      'Its verb patterns are close to the Hebrew ones: Peal is like Qal, Pael like Piel, and Haphel or Aphel like Hiphil.',
    ],
    examples: [
      { hebrew: 'מַלְכָּא', arabic: 'الْمَلِك', meaning: 'the king' },
      { hebrew: 'מַלְכִין', arabic: 'مُلُوك', meaning: 'kings' },
    ],
  },
];

export const topics: Topic[] = [...hebrewTopics, ...greekTopics];

const stems: Record<string, string> = {
  q: 'Qal', N: 'Niphal', p: 'Piel', P: 'Pual', h: 'Hiphil', H: 'Hophal', t: 'Hithpael', Q: 'Qal passive',
  o: 'Polel (like Piel)', O: 'Polal (like Pual)', r: 'Hithpolel (like Hithpael)', l: 'Pilpel (like Piel)',
  u: 'Hothpaal (passive of Hithpael)', D: 'Nithpael (like Hithpael)', c: 'Tiphil (like Hiphil)',
  L: 'Polpal (like Pual)', f: 'Hithpalpel (like Hithpael)', v: 'Hishtaphel (like Hithpael)', m: 'Poel (like Piel)',
};
const aramaicStems: Record<string, string> = {
  q: 'Peal (like Hebrew Qal)', Q: 'Peil (passive of Peal)', p: 'Pael (like Piel)', P: 'Pual', h: 'Haphel (like Hiphil)',
  a: 'Aphel (like Hiphil)', e: 'Shaphel (like Hiphil)', H: 'Hophal', u: 'Hithpeel (reflexive of Peal)',
  i: 'Hithpeel (reflexive of Peal)', M: 'Hithpaal (like Hithpael)', v: 'Hishtaphel (like Hithpael)',
};
const forms: Record<string, [string, string]> = {
  p: ['perfect', 'perfect'],
  q: ['sequential perfect', 'perfect'],
  i: ['imperfect', 'imperfect'],
  u: ['imperfect joined with "and"', 'imperfect'],
  w: ['story past ("and then…")', 'wayyiqtol'],
  j: ['jussive (a wish)', 'imperfect'],
  h: ['cohortative (a wish)', 'imperfect'],
  v: ['command', 'imperative'],
  r: ['participle', 'participle'],
  s: ['passive participle', 'participle'],
  a: ['infinitive absolute', 'infinitive'],
  c: ['infinitive', 'infinitive'],
};
const pronouns: Record<string, string> = {
  '1s': 'I', '1p': 'we', '2ms': 'you', '2fs': 'you (feminine)', '2mp': 'you (plural)', '2fp': 'you (feminine plural)',
  '3ms': 'he', '3fs': 'she', '3mp': 'they', '3fp': 'they (feminine)', '3cp': 'they',
};
const pronounKinds: Record<string, string> = { d: 'pointing word (this, that)', i: 'question word', r: 'linking word', f: 'indefinite pronoun' };
const genders: Record<string, string> = { m: 'masculine', f: 'feminine', b: 'masculine or feminine', c: '' };
const numbers: Record<string, string> = { s: 'singular', p: 'plural', d: 'dual' };
const particles: Record<string, [string, string?]> = {
  d: ['the article "the"', 'article'],
  o: ['object marker', 'object'],
  r: ['linking word "which"'],
  j: ['exclamation'],
  c: ['linking word'],
  n: ['negative'],
  m: ['pointing word'],
  i: ['question word'],
  a: ['strengthening word'],
  e: ['strengthening word'],
};

export interface Parsed {
  text: string;
  topics: string[];
}

/** Turns a parsing code such as "HC/Td/Ncfsa" into plain words and related topics. */
export function parse(code: string): Parsed[] {
  const aramaic = code.startsWith('A');
  return code.replace(/^[HA]/, '').split('/').filter(Boolean).map((p) => parsePart(p, aramaic));
}

/** `code` is person, gender and number, such as "3ms". The first person has no gender. */
function pronoun(code: string): string {
  const key = code[0] === '1' ? `1${code[2]}` : code.slice(0, 3);
  return pronouns[key] ?? code;
}

function parsePart(p: string, aramaic: boolean): Parsed {
  const join = (...words: (string | undefined)[]) => words.filter(Boolean).join(', ');
  switch (p[0]) {
    case 'C':
      return { text: 'and', topics: ['prefixes'] };
    case 'c':
      return { text: '"and" that continues a story', topics: ['wayyiqtol'] };
    case 'D':
      return { text: 'adverb', topics: [] };
    case 'R':
      return p[1] === 'd'
        ? { text: 'preposition with "the"', topics: ['prefixes', 'article'] }
        : { text: 'preposition', topics: ['prefixes'] };
    case 'T': {
      if (aramaic && p[1] === 'a') return { text: 'the Aramaic article "the", at the end of the word', topics: ['aramaic'] };
      const [text, topic] = particles[p[1] ?? ''] ?? ['particle'];
      return { text, topics: topic ? [topic] : [] };
    }
    case 'P':
      return { text: p[1] === 'p' ? `pronoun "${pronoun(p.slice(2))}"` : pronounKinds[p[1] ?? ''] ?? 'pronoun', topics: [] };
    case 'S':
      if (p[1] !== 'p') return { text: 'ending that means "towards" or adds stress', topics: [] };
      return {
        text: `attached pronoun "${pronoun(p.slice(2))}"`,
        topics: ['suffixes'],
      };
    case 'N':
    case 'A': {
      if (p[1] === 'p') return { text: 'name', topics: [] };
      if (p[1] === 'g') return { text: 'name of a people', topics: [] };
      const kind = p[0] === 'N' ? 'noun' : p[1] === 'c' ? 'number' : p[1] === 'o' ? 'ordinal number' : 'adjective';
      const joined = p[4] === 'c';
      return {
        text: join(kind, genders[p[2] ?? ''], numbers[p[3] ?? ''], joined ? 'joined to the next word' : ''),
        topics: joined ? ['nouns', 'construct'] : ['nouns'],
      };
    }
    case 'V': {
      const form = forms[p[2] ?? ''];
      if (!form) break;
      const rest = p.slice(3);
      const isInfinitive = p[2] === 'a' || p[2] === 'c';
      const who = /^[123]/.test(rest)
        ? `"${pronoun(rest)}"`
        : isInfinitive ? '' : join(genders[rest[0] ?? ''], numbers[rest[1] ?? '']);
      return {
        text: join('verb', (aramaic ? aramaicStems : stems)[p[1] ?? ''], form[0], who),
        topics: [form[1], aramaic ? 'aramaic' : 'patterns'],
      };
    }
  }
  return { text: p, topics: [] };
}
