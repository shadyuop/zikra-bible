/** What to show around each word. Remembered on this computer. */
export interface View {
  pictures: boolean;
  colours: boolean;
  /** What each word means, in the chosen translations. */
  arabic: boolean;
  sounds: boolean;
  /** Colours Greek words by case instead of word class. */
  cases: boolean;
  /** Teaches a verse's new words before the verse, marks them in it, and asks for the learner's translation. */
  newWords: boolean;
  /** The translation stands next to the verse, not under it. */
  split: boolean;
}

const KEY = 'view';
const defaults: View = { pictures: true, colours: true, arabic: false, sounds: false, cases: false, newWords: true, split: false };

function saved(): Partial<View> {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? '{}');
  } catch {
    return {};
  }
}

export const view = $state<View>({ ...defaults, ...saved() });

export function toggle(option: keyof View) {
  view[option] = !view[option];
  // Both colour the words, so only one can be on.
  if (view[option] && option === 'cases') view.colours = false;
  if (view[option] && option === 'colours') view.cases = false;
  localStorage.setItem(KEY, JSON.stringify(view));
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

const TRANSLATIONS_KEY = 'translations';

function savedTranslations(): Partial<Record<Translation, boolean>> {
  try {
    return JSON.parse(localStorage.getItem(TRANSLATIONS_KEY) ?? '{}');
  } catch {
    return {};
  }
}

export const translations = $state<Record<Translation, boolean>>({
  arabic: true, mushtaraka: false, hayat: false,
  english: true, bsb: false, fbv: false, lsv: false, kjv: false,
  coptic: false,
  ...savedTranslations(),
});

export function toggleTranslation(id: Translation) {
  translations[id] = !translations[id];
  localStorage.setItem(TRANSLATIONS_KEY, JSON.stringify(translations));
}

const chosen = (lang: string) => languages.some((l) => l.lang === lang && l.versions.some(([id]) => translations[id]));

/** Meanings under words and in the word lists go with any translation in their language. */
export const showArabic = () => chosen('ar');

/** English meanings also stand in where there is nothing in the chosen languages: Coptic has whole verses only. */
export const showEnglish = (arabic: string | null | undefined) => chosen('en') || !showArabic() || !arabic;
