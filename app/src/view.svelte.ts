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
  /** Translations next to each other, not one under another. */
  beside: boolean;
}

const KEY = 'view';
const defaults: View = { pictures: true, colours: true, arabic: false, sounds: false, cases: false, newWords: true, beside: true };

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

/** The translations to show. At least one is always on. */
export type Translation = 'arabic' | 'mushtaraka' | 'hayat' | 'english' | 'coptic';

const TRANSLATIONS_KEY = 'translations';

function savedTranslations(): Partial<Record<Translation, boolean>> {
  try {
    return JSON.parse(localStorage.getItem(TRANSLATIONS_KEY) ?? '{}');
  } catch {
    return {};
  }
}

export const translations = $state<Record<Translation, boolean>>({ arabic: true, mushtaraka: false, hayat: false, english: true, coptic: false, ...savedTranslations() });

export function toggleTranslation(id: Translation) {
  translations[id] = !translations[id];
  localStorage.setItem(TRANSLATIONS_KEY, JSON.stringify(translations));
}

/** Arabic under words and in the word lists goes with any Arabic translation. */
export const showArabic = () => translations.arabic || translations.mushtaraka || translations.hayat;

/** English meanings also stand in where there is nothing in the chosen languages: Coptic has whole verses only. */
export const showEnglish = (arabic: string | null | undefined) => translations.english || !showArabic() || !arabic;
