import {
  call, message, prepareChapter,
  type Book, type Chapter, type Content, type Grade, type Lemma, type Progress, type Status, type Testament, type Verse,
} from './api';

/** "Gen.1.2" as ["Gen", 1, 2] */
export function place(id: string): [book: string, chapter: number, verse: number] {
  const [book, chapter, verse] = id.split('.');
  return [book!, Number(chapter), Number(verse)];
}

/** How often a word is used in its whole testament. */
export const total = (lemma: Lemma) => Object.values(lemma.counts).reduce((sum, n) => sum + n, 0);

export const testaments: Record<Testament, string> = { old: 'Old Testament', new: 'New Testament' };

/** The fixed text and the learner's progress, shared by every screen. */
class Study {
  content = $state.raw<Content>();
  chapter = $state.raw<Chapter>();
  progress = $state.raw<Progress>();
  error = $state('');
  /** The verse left to look at an example. */
  cameFrom = $state<string>();

  load = () =>
    this.run(async () => {
      const [content, progress] = await Promise.all([call('content', {}), call('progress', {})]);
      this.content = content;
      await this.show(progress);
    });

  /** After an import: new progress, and maybe another chapter. */
  reload = () => this.run(async () => this.show(await call('progress', {})));
  refresh = () => this.run(async () => void (this.progress = await call('progress', {})));
  goTo = async (verse: string) => {
    const went = await this.run(async () => this.show(await call('set_verse', { verse })));
    if (went) this.cameFrom = undefined;
  };
  /** Opens an example, and remembers the verse to come back to. */
  visit = async (verse: string) => {
    const from = this.cameFrom ?? this.progress!.verse;
    await this.goTo(verse);
    if (this.progress!.verse !== from) this.cameFrom = from;
  };
  setStatus = (lemma_id: string, status: Status) =>
    this.run(async () => void (this.progress = await call('set_status', { lemma_id, status })));
  grade = (lemma_id: string, grade: Grade) =>
    this.run(async () => void (this.progress = await call('grade', { lemma_id, grade })));

  /** The verse and its chapter change together, so no screen sees one without the other. */
  private async show(progress: Progress) {
    const [book, number] = place(progress.verse);
    if (this.chapter?.book !== book || this.chapter.number !== number) {
      this.chapter = await call('chapter', { book, number });
      prepareChapter(book, number).catch(() => {}); // Each file is also fetched when it is needed.
    }
    this.progress = progress;
  }

  get verse(): Verse {
    const [, , number] = place(this.progress!.verse);
    return this.chapter!.verses.find((v) => v.number === number) ?? this.chapter!.verses[0]!;
  }

  book(id: string): Book {
    return this.content!.books.find((b) => b.id === id)!;
  }

  /** The testament being read. */
  get testament(): Testament {
    return this.book(this.chapter!.book).testament;
  }

  /** "Gen.1.2" as "Genesis 1:2" */
  title(id: string): string {
    const [book, chapter, verse] = place(id);
    return `${this.book(book).name} ${chapter}:${verse}`;
  }

  /** The verse before or after this one, across chapters and books. */
  neighbour(step: 1 | -1): string | undefined {
    const { books } = this.content!;
    const [code, chapter, verse] = place(this.progress!.verse);
    const book = this.book(code);
    if (verse + step >= 1 && verse + step <= book.chapters[chapter - 1]!.verses) {
      return `${code}.${chapter}.${verse + step}`;
    }
    const inBook = book.chapters[chapter - 1 + step] !== undefined;
    const nextBook = inBook ? book : books[books.indexOf(book) + step];
    if (!nextBook) return undefined;
    const nextChapter = inBook ? chapter + step : step === 1 ? 1 : nextBook.chapters.length;
    return `${nextBook.id}.${nextChapter}.${step === 1 ? 1 : nextBook.chapters[nextChapter - 1]!.verses}`;
  }

  lemma(id: string): Lemma {
    return this.content!.lemmas[id]!;
  }

  status(id: string): Status {
    return this.progress?.statuses[id] ?? 'new';
  }

  /** Names are read, not studied. */
  isNew(id: string): boolean {
    return this.status(id) === 'new' && this.lemma(id).kind !== 'name';
  }

  /** Reports a failure on screen; resolves to whether the action worked. */
  async run(action: () => Promise<void>): Promise<boolean> {
    try {
      await action();
      this.error = '';
      return true;
    } catch (e) {
      this.error = message(e);
      return false;
    }
  }
}

export const study = new Study();
