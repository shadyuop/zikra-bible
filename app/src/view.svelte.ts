import { marksObject, OBJECT_MARK, vanDyck, type Verse, type Word } from './api';

/** What to show around each word. Remembered on this computer. */
export interface View {
  pictures: boolean;
  colours: boolean;
  /** What each word means, in the chosen translations. */
  arabic: boolean;
  /** Choosing a word also says it. */
  hear: boolean;
  /** How each word is pronounced, in Latin letters. */
  sounds: boolean;
  /** Colours Greek words by case instead of word class. */
  cases: boolean;
  /** Teaches a verse's new words before the verse, marks them in it, and asks for the learner's translation. */
  newWords: boolean;
  /** The translation stands next to the verse, not under it. */
  split: boolean;
}

const defaults: View = { pictures: true, colours: true, arabic: true, hear: true, sounds: false, cases: false, newWords: true, split: false };

function stored<T>(key: string): Partial<T> | undefined {
  try {
    return JSON.parse(localStorage.getItem(key) ?? 'null') ?? undefined;
  } catch {
    return undefined;
  }
}

/** Only what the learner has chosen is kept, so that they get better defaults for the rest. */
const chosenView = stored<View>('chosen-view') ?? earlierView();

/** Up to alpha 4, one change stored every option. Meaning was off at first, so off there was hardly ever a choice. */
function earlierView(): Partial<View> {
  const { arabic, ...rest } = stored<View>('view') ?? {};
  return arabic ? { arabic, ...rest } : rest;
}

export const view = $state<View>({ ...defaults, ...chosenView });

export function toggle(option: keyof View) {
  const set = (name: keyof View, on: boolean) => (view[name] = chosenView[name] = on);
  set(option, !view[option]);
  // Both colour the words, so only one can be on.
  if (view[option] && option === 'cases') set('colours', false);
  if (view[option] && option === 'colours') set('cases', false);
  localStorage.setItem('chosen-view', JSON.stringify(chosenView));
}

/** The translations to choose from, by language. */
export const languages = [
  {
    lang: 'ar', name: 'العربية', english: 'Arabic',
    versions: [
      ['arabic', 'فان دايك', 'Van Dyck'],
      ['mushtaraka', 'المشتركة', 'Good News 2025'],
      ['hayat', 'كتاب الحياة', 'Biblica'],
    ],
  },
  {
    lang: 'en', name: 'English', english: '',
    versions: [
      ['english', 'World English Bible', 'WEB, modern'],
      ['bsb', 'Berean Standard Bible', 'BSB, modern'],
      ['fbv', 'Free Bible Version', 'FBV, everyday words'],
      ['lsv', 'Literal Standard Version', 'LSV, word for word'],
      ['kjv', 'King James Version', 'KJV, 1769'],
    ],
  },
  { lang: 'cop', name: 'Coptic', english: '', versions: [['coptic', 'Ϯⲙⲉⲧⲣⲉⲙⲛ̀ⲭⲏⲙⲓ', 'Bohairic, New Testament only']] },
] as const;

/** The translations to show. At least one is always on. */
export type Translation = (typeof languages)[number]['versions'][number][0];

/** These on, and no others. */
const only = <T extends string>(...on: T[]) => Object.fromEntries(on.map((id) => [id, true])) as Partial<Record<T, boolean>>;

const chosenTranslations = stored<Record<Translation, boolean>>('chosen-translations') ?? earlierTranslations();

/** Up to alpha 4, the Van Dyck and the World English Bible were both on at first, so both on was hardly ever a choice. */
function earlierTranslations(): Partial<Record<Translation, boolean>> {
  const { english, ...rest } = stored<Record<Translation, boolean>>('translations') ?? {};
  return rest.arabic || english === undefined ? rest : { english, ...rest };
}

export const translations = $state<Partial<Record<Translation, boolean>>>({ ...only<Translation>('arabic'), ...chosenTranslations });

export function toggleTranslation(id: Translation) {
  translations[id] = chosenTranslations[id] = !translations[id];
  localStorage.setItem('chosen-translations', JSON.stringify(chosenTranslations));
}

/** What a word means where it is learned on its own: on the cards, among the new words and in the word list. */
export type Meaning = 'interlinear' | 'arabic' | 'english';

const chosenMeanings = stored<Record<Meaning, boolean>>('chosen-meanings') ?? {};

/** Someone who reads only English keeps English. */
export const meanings = $state<Partial<Record<Meaning, boolean>>>({
  ...only<Meaning>(languages[0].versions.some(([id]) => translations[id]) ? 'interlinear' : 'english'),
  ...chosenMeanings,
});

export function toggleMeaning(id: Meaning) {
  meanings[id] = chosenMeanings[id] = !meanings[id];
  localStorage.setItem('chosen-meanings', JSON.stringify(chosenMeanings));
}

/** Whether this is the last one left on, which has to stay. */
export const isLast = <T extends string>(on: Partial<Record<T, boolean>>, id: T) => !!on[id] && Object.values(on).filter(Boolean).length === 1;

const chosenUnder = $state<{ now?: Partial<Record<Meaning, boolean>> }>({ now: stored<Record<Meaning, boolean>>('chosen-under-words') });

/** What the meaning under each word of a verse is in. Until the learner chooses, it goes with the languages of their translations. */
export const underWords = (): Partial<Record<Meaning, boolean>> =>
  chosenUnder.now ?? { interlinear: showArabic(), arabic: false, english: chosen('en') };

export function toggleUnderWords(id: Meaning) {
  const now = underWords();
  chosenUnder.now = { ...now, [id]: !now[id] };
  localStorage.setItem('chosen-under-words', JSON.stringify(chosenUnder.now));
}

/**
 * A word's meaning in what is on. The New Testament has no interlinear yet, so the Van Dyck stands in for it, and
 * the interlinear for the Van Dyck where that has no word of its own. English stands in where there is no Arabic.
 */
function meaningIn(word: Pick<Word, 'arabic' | 'literal'>, on: Partial<Record<Meaning, boolean>>) {
  const literal = on.interlinear || (on.arabic && !vanDyck(word)) ? word.literal : undefined;
  const arabic = on.arabic || (on.interlinear && !literal) ? vanDyck(word) : undefined;
  return { literal, arabic: arabic?.normalize() === literal?.normalize() ? undefined : arabic, english: on.english || (!literal && !arabic) };
}

/** What to show for a word that is learned on its own. */
export function toLearn(word: Pick<Word, 'arabic' | 'literal'>) {
  const shown = meaningIn(word, meanings);
  return shown.literal === '-' ? { ...shown, literal: OBJECT_MARK } : shown;
}

/** What to show under a word in its verse. `mark` says that it marks the object. */
export function underWord(word: Word) {
  const shown = meaningIn(word, underWords());
  return { ...shown, literal: shown.literal === '-' ? undefined : shown.literal, mark: !!shown.literal && marksObject(word) };
}

/** Related Arabic words help whoever learns the meanings in Arabic. */
export const learnsInArabic = () => !!(meanings.interlinear || meanings.arabic);

/** What is written over a verse's picture while reading: the original, translations, or nothing. */
export type OnPicture = Translation | 'original';

const chosenOnPicture = stored<Record<OnPicture, boolean>>('chosen-on-picture') ?? {};

export const onPicture = $state<Partial<Record<OnPicture, boolean>>>({ ...only<OnPicture>('arabic'), ...chosenOnPicture });

export function toggleOnPicture(id: OnPicture) {
  onPicture[id] = chosenOnPicture[id] = !onPicture[id];
  localStorage.setItem('chosen-on-picture', JSON.stringify(chosenOnPicture));
}

const chosen = (lang: string) => languages.some((l) => l.lang === lang && l.versions.some(([id]) => translations[id]));

/** Meanings under words and in the word lists go with any translation in their language. */
export const showArabic = () => chosen('ar');

/** English meanings also stand in where there is nothing in the chosen languages: Coptic has whole verses only. */
export const showEnglish = (arabic: string | boolean | null | undefined) => chosen('en') || !showArabic() || !arabic;

/** A verse in each of these translations that is on. */
export function inTranslations(verse: Verse, on: Partial<Record<Translation, boolean>>) {
  const own: Record<string, string> = { arabic: verse.arabic, english: verse.english, coptic: verse.coptic };
  return languages.flatMap(({ lang, versions }) =>
    versions.filter(([id]) => on[id]).map(([id, name]) => ({ id, lang, name, text: own[id] ?? verse.others[id] })));
}
