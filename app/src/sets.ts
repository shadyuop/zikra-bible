import { language, type Lemma, type Status } from './api';
import { place, study, testaments, total } from './study.svelte';

/** Research finds little difference between small sets and sets of 20, and one larger stack spaces its words better. */
const SIZE = 20;

export type Scope = 'chapter' | 'book' | 'testament';

export interface CardSet {
  /** "Words 1–20" */
  name: string;
  words: Lemma[];
  count: Record<Status, number>;
}

export function scopeName(scope: Scope): string {
  const [book, chapter] = place(study.progress!.verse);
  if (scope === 'testament') return testaments[study.testament];
  return scope === 'book' ? study.book(book).name : `${study.book(book).name} ${chapter}`;
}

/** The words of a chapter, book or testament in sets of 20, the most common first. Names are left out. */
export function setsOf(scope: Scope): CardSet[] {
  const { book, verses } = study.chapter!;
  const uses = new Map<string, number>();
  if (scope === 'chapter') {
    for (const { lemma_id } of verses.flatMap((v) => v.words)) uses.set(lemma_id, (uses.get(lemma_id) ?? 0) + 1);
  } else {
    const wanted = study.testament === 'new' ? 'grc' : 'he';
    for (const l of Object.values(study.content!.lemmas)) {
      const times = language(l.id) !== wanted ? 0 : scope === 'book' ? (l.counts[book] ?? 0) : total(l);
      if (times) uses.set(l.id, times);
    }
  }
  const words = [...uses.keys()]
    .map((id) => study.lemma(id))
    .filter((l) => l.kind !== 'name')
    // Equally common words keep one order, so that a set is always the same.
    .sort((a, b) => uses.get(b.id)! - uses.get(a.id)! || total(b) - total(a) || a.id.localeCompare(b.id));
  const sets: CardSet[] = [];
  for (let at = 0; at < words.length; at += SIZE) {
    const part = words.slice(at, at + SIZE);
    const count = { new: 0, learning: 0, known: 0 };
    for (const l of part) count[study.status(l.id)]++;
    sets.push({ name: part.length > 1 ? `Words ${at + 1}–${at + part.length}` : `Word ${at + 1}`, words: part, count });
  }
  return sets;
}

/** In a random order, so that words aren't remembered by their place. */
export function shuffled<T>(list: T[]): T[] {
  const result = [...list];
  for (let i = result.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [result[i], result[j]] = [result[j]!, result[i]!];
  }
  return result;
}
