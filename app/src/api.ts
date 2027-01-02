import { convertFileSrc, invoke, isTauri } from '@tauri-apps/api/core';

export type Status = 'new' | 'learning' | 'known';
export type Grade = 'again' | 'hard' | 'good' | 'easy';
export type Assistant = 'claude' | 'chatgpt' | 'gemini';

export type Testament = 'old' | 'new';

type InArabic = Pick<Word, 'arabic' | 'literal'>;

/** The Arabic under a word: what it says, or the Van Dyck's word where that hasn't been written yet. Empty for a bare mark of the object. */
export const arabicUnder = (word: InArabic) => (word.literal === '-' ? '' : (word.literal ?? vanDyck(word)));

export const OBJECT_MARK = 'علامة المفعول به';

/** Whether a word is אֵת, the mark of the object, alone or after "and". With a pronoun its Arabic, such as إِيَّاهُ, says so already. */
export const marksObject = (word: Word) => word.literal === '-' || (word.lemma_id === 'H0853' && word.literal === 'وَ');

/** The Van Dyck's word, without the punctuation after it. */
export const vanDyck = (word: InArabic) => word.arabic?.replace(/[\s،؛؟.:!«»]+$/, '');

/** The language of a dictionary word, from its id such as "G3056". */
export const language = (lemma_id: string) => (lemma_id.startsWith('G') ? 'grc' : 'he');

export type Kind =
  | 'noun' | 'name' | 'verb' | 'adjective' | 'number' | 'preposition' | 'pronoun' | 'and' | 'article' | 'particle';

export interface Picture {
  file: string;
  alt: string;
}

export interface Recording {
  file: string;
  start?: number;
  end?: number;
}

/** Another reading in modern editions of the Greek. Both are empty if they leave the word out. */
export interface Modern {
  text: string | null;
  gloss: string | null;
}

export interface Word {
  n: number;
  text: string;
  /** In the order `morph` describes them. */
  parts: { text: string; kind: Kind }[];
  kind: Kind;
  translit: string;
  gloss: string;
  lemma_id: string;
  /** Which of the dictionary word's `senses` it has here. */
  sense: number | null;
  morph: string;
  /** The Van Dyck's words for it. */
  arabic: string | null;
  /** What it says in Arabic, closer to the original than the Van Dyck: "-" for a mark of the object. Only some books have it. */
  literal?: string;
  audio: Recording | null;
  icon: Picture | null;
  modern: Modern | null;
}

export interface Verse {
  /** A reference such as "Gen.1.2". */
  id: string;
  number: number;
  arabic: string;
  /** Other Arabic translations, in whole verses. */
  /** The other translations, by name. Empty where one leaves the verse out. */
  others: Record<string, string>;
  /** The World English Bible. Empty if it leaves the verse out. */
  english: string;
  /** The Bohairic New Testament. Empty in the Old Testament. */
  coptic: string;
  words: Word[];
  scene: Picture | null;
  /** The verse read by a person. Empty if there is no such recording. */
  readings: Recording[];
  /** Greek words that modern editions have here and this text doesn’t. */
  left_out: string[];
}

export interface Chapter {
  /** The book's code, such as "1Sa". */
  book: string;
  number: number;
  verses: Verse[];
}

export interface Example {
  verse: string;
  text: string;
  arabic: string | null;
  /** As in `Word`. */
  literal?: string;
  audio: Recording | null;
}

export interface Lemma {
  id: string;
  lemma: string;
  kind: Kind;
  glosses: string[];
  /** Uses in each book, by the book's code. */
  counts: Record<string, number>;
  icon: Picture | null;
  example: Example;
  /** The most common first. Empty if the word has only one. */
  senses: { meaning: string; count: number; example: Example }[];
  /** What the dictionary says a word without `senses` can mean, for a verb by stem such as "Piel". */
  definitions: { stem: string | null; meanings: string[] }[];
  related: { kind: 'same' | 'shifted' | 'lookalike'; arabic: string; meaning: string; note: string } | null;
  family: string[];
  root: string | null;
  /** For Greek: Hebrew words that it translates in the Greek Old Testament. */
  hebrew: string[];
}

export interface Book {
  id: string;
  name: string;
  arabic: string;
  testament: Testament;
  chapters: { verses: number }[];
}

export interface Content {
  books: Book[];
  lemmas: Record<string, Lemma>;
}

export interface Progress {
  verse: string;
  /** Learning and known words. Any other word is new. */
  statuses: Record<string, Status>;
  stats: { new: number; learning: number; known: number; due: number; next_due_at: number | null };
  /** For each book, the share of each chapter's words already met. */
  chapters_met: Record<string, number[]>;
  translated: string[];
}

export interface Attempt {
  id: number;
  verse: string;
  text: string;
  created_at: number;
  feedback: { text: string; created_at: number }[];
}

export type Topic = 'strengths' | 'weaknesses' | 'grammar';

export interface Note {
  topic: Topic;
  text: string;
}

export interface Answer {
  text: string;
  updated: Topic[];
  problem: string | null;
}

/** What a progress file holds. */
export interface Saved {
  saved_at: number;
  learning: number;
  known: number;
  reviews: number;
  translations: number;
  notes: number;
}

type Requests = {
  content: [object, Content];
  chapter: [{ book: string; number: number }, Chapter];
  progress: [object, Progress];
  set_verse: [{ verse: string }, Progress];
  set_status: [{ lemma_id: string; status: Status }, Progress];
  due: [object, { lemma: Lemma }[]];
  /** Seconds until the word returns, for each grade from forgotten to easy. */
  waits: [{ lemma_id: string }, number[]];
  grade: [{ lemma_id: string; grade: Grade }, Progress];
  save_attempt: [{ verse: string; text: string }, Attempt];
  latest_attempt: [{ verse: string }, Attempt | null];
  question: [{ verse: string; text: string }, string];
  /** Saves a reply the learner pasted from another app. */
  take_reply: [{ verse: string; reply: string }, Answer];
  memory: [object, Note[]];
  save_memory: [{ topic: Topic; original: string; text: string }, Note[]];
  export: [object, string];
  check_import: [{ file: string }, Saved];
  /** Returns the progress it replaced, as a file. */
  import: [{ file: string }, string];
  /** Keeps feedback for the makers of the app until it can be sent. */
  keep_message: [{ text: string; name: string; version: string; device: string }, null];
  /** Sends the feedback that is waiting. Returns how many messages still wait. */
  send_messages: [object, number];
};

const inApp = isTauri();
export const isDesktopApp = inApp && !/Android|iPhone|iPad/.test(navigator.userAgent);

export async function call<C extends keyof Requests>(cmd: C, args: Requests[C][0]): Promise<Requests[C][1]> {
  const request = { cmd, ...args };
  if (inApp) return cmd === 'send_messages' ? invoke(cmd) : invoke('call', { request });
  const response = await fetch('/api', { method: 'POST', body: JSON.stringify(request) });
  if (!response.ok) throw new Error(await response.text());
  return response.json();
}

/** Runs Claude Code on this computer and returns its answer. */
export function askClaude(verse: string, text: string): Promise<Answer> {
  if (!isDesktopApp) return Promise.reject(new Error('Asking Claude directly only works in the desktop app.'));
  return invoke('ask_claude', { verse, text });
}

/** Saves the learner's progress as a file. False if they cancel. */
export async function saveProgress(): Promise<boolean> {
  const day = new Date();
  const two = (n: number) => String(n).padStart(2, '0');
  const name = `sirag-bible-${day.getFullYear()}-${two(day.getMonth() + 1)}-${two(day.getDate())}.json`;
  if (inApp) return invoke('save_progress', { name });
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([await call('export', {})], { type: 'application/json' }));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
  return true;
}

export const openMemoryFolder = () => invoke<void>('open_memory_folder');

/** Pictures and recordings are downloaded the first time and then kept on this computer. */
export const mediaUrl = (file: string) => (inApp ? convertFileSrc(file, 'media') : `/media/${file}`);

/** Asking through Claude Code on this computer is off in published versions: Anthropic's terms don't clearly allow it. */
export const canAskHere = import.meta.env.VITE_ASK_CLAUDE === '1' && isDesktopApp;

/** Downloads a whole chapter in the background, so that it also works offline. */
export const prepareChapter = (book: string, number: number) =>
  inApp ? invoke<void>('prepare_chapter', { book, number }) : Promise.resolve();

const assistantUrls: Record<Assistant, string> = {
  claude: 'https://claude.ai/new',
  chatgpt: 'https://chatgpt.com/',
  gemini: 'https://gemini.google.com/app',
};

/** Opens a page in the browser. The app only allows the assistants and the feedback form. */
export async function openPage(url: string): Promise<void> {
  if (inApp) await invoke('open_page', { url });
  else window.open(url, '_blank', 'noopener');
}

export const openAssistant = (assistant: Assistant) => openPage(assistantUrls[assistant]);

/** The number of a newer version on GitHub, if there is one. */
export const findUpdate = async () => (inApp ? ((await invoke<string | null>('find_update')) ?? undefined) : undefined);

/** On a computer this restarts the app. On Android it downloads the file in the browser. */
export const installUpdate = () => invoke<void>('install_update');

export function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
