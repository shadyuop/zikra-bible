import { convertFileSrc, invoke, isTauri } from '@tauri-apps/api/core';

export type Status = 'new' | 'learning' | 'known';
export type Grade = 'again' | 'hard' | 'good' | 'easy';
export type Assistant = 'claude' | 'chatgpt' | 'gemini';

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
  arabic: string | null;
  audio: Recording | null;
  icon: Picture | null;
}

export interface Verse {
  /** A reference such as "Gen.1.2". */
  id: string;
  number: number;
  arabic: string;
  words: Word[];
  scene: Picture | null;
  /** The verse read by a person. Empty if there is no such recording. */
  readings: Recording[];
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
}

export interface Book {
  id: string;
  name: string;
  arabic: string;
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

type Requests = {
  content: [object, Content];
  chapter: [{ book: string; number: number }, Chapter];
  progress: [object, Progress];
  set_verse: [{ verse: string }, Progress];
  set_status: [{ lemma_id: string; status: Status }, Progress];
  due: [object, { lemma: Lemma }[]];
  grade: [{ lemma_id: string; grade: Grade }, Progress];
  save_attempt: [{ verse: string; text: string }, Attempt];
  latest_attempt: [{ verse: string }, Attempt | null];
  question: [{ verse: string; text: string }, string];
  memory: [object, Note[]];
  save_memory: [{ topic: Topic; original: string; text: string }, Note[]];
};

export const isDesktopApp = isTauri();

export async function call<C extends keyof Requests>(cmd: C, args: Requests[C][0]): Promise<Requests[C][1]> {
  const request = { cmd, ...args };
  if (isDesktopApp) return invoke('call', { request });
  const response = await fetch('/api', { method: 'POST', body: JSON.stringify(request) });
  if (!response.ok) throw new Error(await response.text());
  return response.json();
}

/** Runs Claude Code on this computer and returns its answer. */
export function askClaude(verse: string, text: string): Promise<Answer> {
  if (!isDesktopApp) return Promise.reject(new Error('Asking Claude directly only works in the desktop app.'));
  return invoke('ask_claude', { verse, text });
}

export const openMemoryFolder = () => invoke<void>('open_memory_folder');

/** Pictures and recordings are downloaded the first time and then kept on this computer. */
export const mediaUrl = (file: string) => (isDesktopApp ? convertFileSrc(file, 'media') : `/media/${file}`);

/** Asking through Claude Code on this computer is off in published versions: Anthropic's terms don't clearly allow it. */
export const canAskHere = import.meta.env.VITE_ASK_CLAUDE === '1' && isDesktopApp;

/** Downloads a whole chapter in the background, so that it also works offline. */
export const prepareChapter = (book: string, number: number) =>
  isDesktopApp ? invoke<void>('prepare_chapter', { book, number }) : Promise.resolve();

const assistantUrls: Record<Assistant, string> = {
  claude: 'https://claude.ai/new',
  chatgpt: 'https://chatgpt.com/',
  gemini: 'https://gemini.google.com/app',
};

export async function openAssistant(assistant: Assistant): Promise<void> {
  if (isDesktopApp) await invoke('open_assistant', { url: assistantUrls[assistant] });
  else window.open(assistantUrls[assistant], '_blank', 'noopener');
}

export function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
