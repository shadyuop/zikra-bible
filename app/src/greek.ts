import type { Parsed, Topic } from './grammar';

/** The article and nouns change their endings to show their job, as Arabic words do with رفع ونصب وجر. */
export type Case = 'nominative' | 'genitive' | 'dative' | 'accusative' | 'vocative';

const cases: Record<string, Case> = { N: 'nominative', G: 'genitive', D: 'dative', A: 'accusative', V: 'vocative' };
export const jobs: [Case, string, string][] = [
  ['nominative', 'Nominative, often the subject', 'رفع'],
  ['accusative', 'Accusative, often the object', 'نصب'],
  ['genitive', 'Genitive, often “of”', 'جر، مضاف إليه'],
  ['dative', 'Dative, often “to, in, with”', 'مثل لـ وبـ وفي'],
  ['vocative', 'Vocative, spoken to', 'منادى'],
];

const genders: Record<string, string> = { M: 'masculine', F: 'feminine', N: 'neuter' };
const numbers: Record<string, string> = { S: 'singular', P: 'plural' };
const people: Record<string, string> = { '1S': 'I', '1P': 'we', '2S': 'you', '2P': 'you (plural)', '3S': 'he, she or it', '3P': 'they' };
const kinds: Record<string, string> = {
  N: 'noun', A: 'adjective', T: 'article "the"', P: 'pronoun', R: 'linking word "who, which"', D: 'pointing word (this, that)',
  I: 'question word', X: 'indefinite word (someone, something)', F: 'reflexive pronoun (himself)', S: 'possessive word (my, your)',
  C: '"one another"', K: 'linking word (as many as, such as)', Q: 'question or linking word',
};
const whole: Record<string, [string, string?]> = {
  PREP: ['preposition', 'g-prepositions'], CONJ: ['joining word'], COND: ['"if"'], PRT: ['particle'], ADV: ['adverb'], INJ: ['exclamation'],
  HEB: ['Hebrew word'], ARAM: ['Aramaic word'],
};
const tenses: Record<string, string> = { P: 'present', I: 'imperfect', F: 'future', A: 'aorist', R: 'perfect', L: 'pluperfect' };
const voices: Record<string, string> = {
  A: 'active', M: 'middle', P: 'passive', E: 'middle or passive', D: 'middle in form, active in meaning',
  O: 'passive in form, active in meaning', N: 'middle or passive in form, active in meaning', Q: 'active',
};
const moods: Record<string, [string, string?]> = {
  I: [''], S: ['subjunctive', 'g-moods'], O: ['optative (a wish)', 'g-moods'], M: ['command', 'g-moods'],
  N: ['infinitive', 'g-moods'], P: ['participle', 'g-participles'], R: ['participle', 'g-participles'],
};

const join = (...words: (string | undefined)[]) => words.filter(Boolean).join(', ');

/** The case in a parsing code such as "N-DSF" or "V-PAP-NSM". */
export function caseOf(code: string): Case | undefined {
  const [kind, first = '', second = ''] = code.split(/[- ]/);
  if (kind === 'V') return /^2?[A-Z][A-Z][PR]$/.test(first) ? cases[second[0] ?? ''] : undefined;
  if (!kind || !(kind in kinds)) return undefined;
  return cases[first.replace(/^[123]/, '')[0] ?? ''];
}

/** Turns a parsing code such as "V-2AAI-3S" into plain words and related topics. */
export function parseGreek(code: string): Parsed[] {
  // Two words written as one: "CONJ + G1473=P-1NS".
  return code.split(/\s*\+\s*/).map((part) => parsePart(part.replace(/^.*=/, '')));
}

function parsePart(code: string): Parsed {
  const [kind = '', form = '', rest = ''] = code.split('-');
  if (kind === 'V') {
    const [, tense, voice, mood] = /^2?([A-Z])([A-Z])([A-Z])$/.exec(form) ?? [];
    if (!tense || !voice || !mood || !(tense in tenses)) return { text: 'verb', topics: [] };
    const who = mood === 'P' || mood === 'R'
      ? join(cases[rest[0] ?? ''], numbers[rest[1] ?? ''], genders[rest[2] ?? ''])
      : people[rest] && `"${people[rest]}"`;
    const [moodName, topic] = moods[mood] ?? [''];
    const topics = ['g-tenses', topic, voice === 'A' ? undefined : 'g-voice', topic === 'g-participles' ? 'g-cases' : undefined];
    return { text: join('verb', tenses[tense], voices[voice], moodName, who), topics: topics.filter((t) => t !== undefined) };
  }
  if (code.includes('NUI')) return { text: 'number, the same in every form', topics: [] };
  const word = whole[kind];
  if (word) return { text: code.endsWith('-N') ? 'negative word "not"' : word[0], topics: word[1] ? [word[1]] : [] };
  if (!kinds[kind]) return { text: code, topics: [] };
  const person = /^[123]/.exec(form)?.[0];
  const shape = person ? form.slice(1) : form;
  const job = cases[shape[0] ?? ''];
  const number = numbers[shape[1] ?? ''];
  const who = person && (kind === 'P' || kind === 'F') ? `"${people[`${person}${shape[1]}`]}"` : undefined;
  const degree = rest === 'C' && kind === 'A' ? 'comparing (more)' : rest === 'S' && kind === 'A' ? 'the highest degree (most)' : undefined;
  const isName = kind === 'N' && /^(P|L|PG|LG)$/.test(rest);
  return {
    text: join(isName ? 'name' : kinds[kind], who, job, number, genders[shape[2] ?? ''], degree),
    topics: [...(job ? ['g-cases'] : []), ...(kind === 'T' ? ['g-article'] : []), ...(kind === 'A' ? ['g-adjectives'] : [])],
  };
}

export const greekTopics: Topic[] = [
  {
    id: 'g-letters',
    title: 'The letters and how they sound',
    body: [
      'The recordings use today’s Greek pronunciation. Arabic already gives you four sounds that English speakers find hard: γ غ, δ ذ, θ ث and χ خ.',
      'Many grammar books teach another system, called Erasmian: there η is “ē”, β is “b”, and αι is “ai”. The spelling and meaning are the same.',
      'The marks ´ ` ῀ show the stressed vowel, and today all three sound alike. The small hooks ᾿ and ῾ over a first vowel aren’t pronounced today. ῾ once meant an “h”.',
      'Greek ends a question with ; and marks a pause longer than a comma with ·',
    ],
    examples: [
      { hebrew: 'α  β  γ  δ', arabic: 'أَ  ڤ  غ  ذ', meaning: 'a, v, gh, dh. γ is “y” before an “e” or “i” sound' },
      { hebrew: 'ε  ζ  η  θ', arabic: 'إِ  ز  ي  ث', meaning: 'e, z, i, th' },
      { hebrew: 'ι  κ  λ  μ', arabic: 'ي  ك  ل  م', meaning: 'i, k, l, m' },
      { hebrew: 'ν  ξ  ο  π', arabic: 'ن  كس  أُ  پ', meaning: 'n, x, o, p' },
      { hebrew: 'ρ  σ/ς  τ  υ', arabic: 'ر  س  ت  ي', meaning: 'r, s, t, i. ς is σ at the end of a word' },
      { hebrew: 'φ  χ  ψ  ω', arabic: 'ف  خ  پس  أُ', meaning: 'f, kh, ps, o' },
      { hebrew: 'αι  ει  οι  ου', arabic: 'إِ  ي  ي  و', meaning: 'e, i, i, ou: two letters, one sound' },
      { hebrew: 'αυ  ευ', arabic: 'أَڤ / أَف   إِڤ / إِف', meaning: 'av or af, ev or ef, by the letter that follows' },
    ],
  },
  {
    id: 'g-cases',
    title: 'Cases: the ending shows the job',
    body: [
      'A Greek noun changes its ending to show its job in the sentence, like الرفع والنصب والجر in Arabic. So the order of the words can change without changing who does what.',
      'Nominative is usually the subject, like المرفوع. Accusative is usually the direct object, like المنصوب. Genitive often means “of”, like المضاف إليه. Dative often means “to”, “for”, “in” or “with”.',
      'A preposition also decides the case of the word after it, so the case there isn’t the subject or object of the sentence.',
      'Turn on Cases beside the verse to see each job in its own colour.',
    ],
    examples: [
      { hebrew: 'ὁ λόγος', arabic: 'الْكَلِمَةُ', meaning: 'nominative: the word (does something)' },
      { hebrew: 'τὸν λόγον', arabic: 'الْكَلِمَةَ', meaning: 'accusative: (someone hears) the word' },
      { hebrew: 'τοῦ λόγου', arabic: 'كَلَامُ الْكَلِمَةِ', meaning: 'genitive: of the word' },
      { hebrew: 'τῷ λόγῳ', arabic: 'لِلْكَلِمَةِ', meaning: 'dative: to, for or by the word' },
    ],
  },
  {
    id: 'g-article',
    title: 'The article ὁ, ἡ, τό',
    body: [
      'ὁ is “the”, like الـ in Arabic, but it is a separate word. It matches its noun in gender, number and case, so it is the quickest way to recognise them.',
      'Greek has three genders: masculine ὁ, feminine ἡ and neuter τό. Arabic has two, so a neuter noun needs extra attention.',
      'There is no word for “a”. Without the article a noun is often indefinite, but not always: the setting decides.',
      'Greek often puts the article before a name, where Arabic and English don’t.',
    ],
    examples: [
      { hebrew: 'ὁ κόσμος', arabic: 'الْعَالَم', meaning: 'the world (masculine)' },
      { hebrew: 'ἡ ζωή', arabic: 'الْحَيَاة', meaning: 'the life (feminine)' },
      { hebrew: 'τὸ φῶς', arabic: 'النُّور', meaning: 'the light (neuter)' },
    ],
  },
  {
    id: 'g-adjectives',
    title: 'Adjectives',
    body: [
      'An adjective matches its noun in gender, number and case, much as الصفة تتبع الموصوف in Arabic.',
      'With the article before the adjective it describes the noun. Without it, next to a noun that has the article, it usually says something about the noun: “the word is good”.',
    ],
    examples: [
      { hebrew: 'ὁ ποιμὴν ὁ καλός', arabic: 'الرَّاعِي الصَّالِح', meaning: 'the good shepherd' },
      { hebrew: 'πιστὸς ὁ λόγος', arabic: 'صَادِقَةٌ هِيَ الْكَلِمَة', meaning: 'the saying is trustworthy' },
    ],
  },
  {
    id: 'g-prepositions',
    title: 'Prepositions',
    body: [
      'A preposition is a separate word, and the case after it can change its meaning. So learn each one with its case.',
      'Some always take the same case: ἐν takes the dative, εἰς the accusative, and ἐκ and ἀπό the genitive.',
      'The last vowel often drops before another vowel: διά becomes δι᾽, and ἀπό becomes ἀπ᾽ or ἀφ᾽.',
    ],
    examples: [
      { hebrew: 'ἐν', arabic: 'فِي', meaning: 'in (dative)' },
      { hebrew: 'εἰς', arabic: 'إِلَى', meaning: 'into, to (accusative)' },
      { hebrew: 'διά', arabic: 'بِـ / لِأَجْلِ', meaning: 'through (genitive); because of (accusative)' },
      { hebrew: 'μετά', arabic: 'مَعَ / بَعْدَ', meaning: 'with (genitive); after (accusative)' },
    ],
  },
  {
    id: 'g-tenses',
    title: 'Verb tenses',
    body: [
      'The ending of a verb tells you who does it, as in Arabic. So the pronoun is often left out: λέγω already means “I say”.',
      'The present usually shows something going on, or that is often true. The imperfect shows something that was going on, like كان يفعل.',
      'The aorist tells an action as a whole, and in stories it is usually the simple past, like فعل. It doesn’t by itself mean that something happened only once.',
      'The perfect shows a state that comes from something already done, often close to قد فعل. The future is like سيفعل.',
      'Past tenses usually begin with an extra ἐ-, called the augment.',
    ],
    examples: [
      { hebrew: 'λύω', arabic: 'أَحُلُّ', meaning: 'present: I untie, I am untying' },
      { hebrew: 'ἔλυον', arabic: 'كُنْتُ أَحُلُّ', meaning: 'imperfect: I was untying' },
      { hebrew: 'ἔλυσα', arabic: 'حَلَلْتُ', meaning: 'aorist: I untied' },
      { hebrew: 'λέλυκα', arabic: 'قَدْ حَلَلْتُ', meaning: 'perfect: I have untied' },
      { hebrew: 'λύσω', arabic: 'سَأَحُلُّ', meaning: 'future: I will untie' },
    ],
  },
  {
    id: 'g-voice',
    title: 'Active, middle and passive',
    body: [
      'Active: the subject does it. Passive: it is done to the subject, like المبني للمجهول. Middle: the subject does it and is involved in the result.',
      'Some common verbs have middle or passive endings but an active meaning, such as ἔρχομαι, “I come”. Many books call them deponent.',
    ],
    examples: [
      { hebrew: 'βαπτίζω', arabic: 'أُعَمِّدُ', meaning: 'active: I baptise' },
      { hebrew: 'βαπτίζομαι', arabic: 'أُعَمَّدُ', meaning: 'here passive: I am baptised' },
      { hebrew: 'ἔρχομαι', arabic: 'آتِي', meaning: 'I come (active in meaning)' },
    ],
  },
  {
    id: 'g-moods',
    title: 'Moods and the infinitive',
    body: [
      'The plain form (indicative) states or asks. Command (imperative) is like الأمر.',
      'The subjunctive often comes after ἵνα, “so that”, where Arabic has المضارع المنصوب. It is also used for “let us…” and with οὐ μή for a strong “never”.',
      'The infinitive is like أن + فعل or المصدر.',
      'οὐ makes the indicative negative. μή is used with the other forms.',
    ],
    examples: [
      { hebrew: 'ἵνα πιστεύσητε', arabic: 'لِتُؤْمِنُوا', meaning: 'subjunctive: so that you believe' },
      { hebrew: 'ἀκολούθει μοι', arabic: 'اتْبَعْنِي', meaning: 'command: follow me' },
      { hebrew: 'θέλω ἰδεῖν', arabic: 'أُرِيدُ أَنْ أَرَى', meaning: 'infinitive: I want to see' },
    ],
  },
  {
    id: 'g-participles',
    title: 'Participles',
    body: [
      'A participle is a verb used like an adjective, close to اسم الفاعل and اسم المفعول. It has a tense and voice, and also a case, number and gender.',
      'With the article it often means “the one who…”, like الذي يفعل.',
      'Without the article it often says when or how the main action happens, like الحال in Arabic. A present participle is usually at the same time as the main verb, and an aorist one usually before it.',
    ],
    examples: [
      { hebrew: 'ὁ πιστεύων', arabic: 'الَّذِي يُؤْمِنُ', meaning: 'the one who believes' },
      { hebrew: 'ἀποκριθεὶς εἶπεν', arabic: 'أَجَابَ وَقَالَ', meaning: 'having answered, he said' },
    ],
  },
  {
    id: 'g-hebrew',
    title: 'The Hebrew behind the Greek',
    body: [
      'Before the New Testament, Jews had translated the Hebrew Bible into Greek: the Septuagint (السبعينية). The New Testament often uses Greek words with the meaning they had there.',
      'So a word’s details show which Hebrew words it most often translates. δόξα usually meant “opinion” in older Greek, but it translates כָּבוֹד, so it means “glory”.',
      'It is a clue, not a rule: one Greek word can translate several Hebrew words.',
    ],
    examples: [
      { hebrew: 'λόγος', arabic: 'كَلِمَة', meaning: 'דָּבָר, word or matter' },
      { hebrew: 'σάρξ', arabic: 'جَسَد', meaning: 'בָּשָׂר, flesh' },
      { hebrew: 'δόξα', arabic: 'مَجْد', meaning: 'כָּבוֹד, glory' },
    ],
  },
  {
    id: 'g-text',
    title: 'Which Greek text this is',
    body: [
      'You are reading the Received Text (النص المستلم) in Scrivener’s edition of 1894. The Van Dyck was translated from a text of this family, so the Greek and the Arabic stay close together.',
      'Most modern translations use editions such as Nestle-Aland, which give more weight to older manuscripts. Where they differ in meaning, the word’s details show it.',
    ],
    examples: [],
  },
];
