<script lang="ts">
  import Icon from './Icon.svelte';
  import type { Testament } from './api';
  import { place, study, testaments } from './study.svelte';

  /** On other screens it leads back to the verse. */
  let { chosen, away }: { chosen: () => void; away: boolean } = $props();

  let open = $state(false);
  let book = $state('Gen');
  let chapter = $state(1);
  /** A phone shows one list at a time. */
  let step = $state<'book' | 'chapter' | 'verse'>('book');
  let testament = $state<Testament>('old');
  let box = $state<HTMLElement>();
  const current = $derived(place(study.progress!.verse));
  const translated = $derived(new Set(study.progress!.translated));
  const chapters = $derived(study.book(book).chapters);

  function toggle() {
    [book, chapter] = current;
    testament = study.book(book).testament;
    step = 'book';
    open = !open;
  }

  function choose(id: string) {
    book = id;
    chapter = id === current[0] ? current[1] : 1;
    step = 'chapter';
  }

  async function go(verse: number) {
    open = false;
    await study.goTo(`${book}.${chapter}.${verse}`);
    chosen();
  }

  /** Opens the lists at the place being read. */
  function show(element: HTMLElement) {
    for (const chosen of element.querySelectorAll<HTMLElement>('.books [aria-pressed="true"], .chapters [aria-pressed="true"]')) {
      chosen.scrollIntoView({ block: 'center' });
    }
  }
</script>

<svelte:window
  onclick={(e) => { if (open && !box?.contains(e.target as Node)) open = false; }}
  onkeydown={(e) => { if (e.key === 'Escape') open = false; }}
/>

<div class="place" bind:this={box}>
  {#if away}
    <button class="with-icon current" aria-label="Back to {study.title(study.progress!.verse)}" onclick={chosen}><Icon name="previous" size={18} />{study.title(study.progress!.verse)}</button>
  {:else}
    <button class="with-icon current" aria-expanded={open} onclick={toggle}>{study.title(study.progress!.verse)}<Icon name="down" size={18} /></button>
  {/if}
  {#if open}
    <div class="menu panel" data-step={step} {@attach show}>
      <div class="steps">
        <button aria-pressed={step === 'book'} onclick={() => (step = 'book')}>{study.book(book).name}</button>
        <button aria-pressed={step === 'chapter'} onclick={() => (step = 'chapter')}>Chapter {chapter}</button>
        <button aria-pressed={step === 'verse'} onclick={() => (step = 'verse')}>Verse</button>
      </div>
      <section class="book">
        <h3>Book</h3>
        <div class="testaments" role="group" aria-label="Testament">
          {#each ['old', 'new'] as const as t (t)}
            <button aria-pressed={testament === t} onclick={() => (testament = t)}>{testaments[t]}<small>{t === 'old' ? 'Hebrew' : 'Greek'}</small></button>
          {/each}
        </div>
        <div class="books">
          {#each study.content!.books.filter((b) => b.testament === testament) as b (b.id)}
            <button aria-pressed={book === b.id} onclick={() => choose(b.id)}>{b.name}<span lang="ar">{b.arabic}</span></button>
          {/each}
        </div>
      </section>
      <section class="chapter">
        <h3>Chapter</h3>
        <div class="grid chapters">
          {#each chapters as _, i}
            {const met = $derived(Math.round(100 * study.progress!.chapters_met[book]![i]!))}
            <button
              aria-pressed={chapter === i + 1} aria-label="Chapter {i + 1}, {met}% of words met" title="{met}% of words met"
              onclick={() => { chapter = i + 1; step = 'verse'; }}
            >{i + 1}<span class="met" style:width="{met}%"></span></button>
          {/each}
        </div>
        <p class="muted small">The line shows how many of a chapter’s words you have met.</p>
      </section>
      <section class="verse">
        <h3>Verse in {study.book(book).name} {chapter}</h3>
        <div class="grid">
          {#each { length: chapters[chapter - 1]!.verses }, i}
            {const done = $derived(translated.has(`${book}.${chapter}.${i + 1}`))}
            <button
              class={{ done }} aria-current={current.join() === [book, chapter, i + 1].join() ? 'true' : undefined}
              aria-label="Verse {i + 1}{done ? ', translated' : ''}" onclick={() => go(i + 1)}
            >{i + 1}{#if done}<Icon name="check" size={12} />{/if}</button>
          {/each}
        </div>
      </section>
    </div>
  {/if}
</div>

<style>
  .place { position: relative; }
  .current { font: 600 1.15rem ui-serif, Georgia, serif; }
  .menu {
    position: absolute;
    top: calc(100% + 0.5rem);
    left: 0;
    display: grid;
    grid-template-columns: 1.1fr 1fr 1fr;
    gap: 1.5rem;
    width: min(62rem, calc(100vw - 3rem));
    box-shadow: 0 18px 50px rgb(15 28 60 / 0.22);
  }
  .steps { display: none; }
  .testaments { display: grid; grid-template-columns: 1fr 1fr; gap: 0.35rem; }
  .testaments button { display: grid; justify-items: center; padding: 0.25rem 0.3rem; line-height: 1.25; }
  .testaments small { opacity: 0.75; font-size: 0.78rem; }
  section.book { grid-template-rows: auto auto minmax(0, auto); }
  section { display: grid; grid-template-rows: auto minmax(0, auto); gap: 0.6rem; align-content: start; min-width: 0; }
  .books, .grid { max-height: min(27rem, calc(100vh - 13rem)); overflow-y: auto; }
  .books { display: grid; gap: 0.15rem; }
  .books button { display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; min-height: 2.2rem; padding: 0 0.75rem; border-color: transparent; background: none; text-align: start; }
  .books button:hover { background: var(--sunken); }
  .books button[aria-pressed='true'] { background: var(--accent-soft); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(2.6rem, 1fr)); gap: 0.35rem; }
  .grid button { position: relative; display: flex; align-items: center; justify-content: center; gap: 0.1rem; overflow: hidden; padding: 0; border-color: transparent; background: var(--sunken); font-variant-numeric: tabular-nums; }
  .grid button[aria-pressed='true'] { border-color: var(--accent); background: var(--accent-soft); }
  .grid button[aria-current] { background: var(--accent); color: var(--on-accent); }
  .done { color: var(--describing); font-weight: 600; }
  .met { position: absolute; inset: auto auto 0 0; height: 3px; background: var(--gold); }
  @media (max-width: 52rem) {
    .menu { position: fixed; top: 4rem; left: 1rem; grid-template-columns: 1fr; gap: 1rem; width: calc(100vw - 2rem); max-height: calc(100vh - 5rem); overflow-y: auto; }
    .books, .grid { max-height: 11rem; }
  }
  @media (max-width: 44rem) {
    .current { border-color: transparent; }
    .menu {
      top: calc(3.6rem + env(safe-area-inset-top));
      bottom: var(--tabs);
      left: 0;
      grid-template-rows: auto minmax(0, 1fr);
      width: 100%;
      max-height: none;
      padding: 0.75rem 1rem 0;
      overflow: hidden;
      border: 0;
      border-radius: 0;
      box-shadow: none;
    }
    .steps { display: grid; grid-template-columns: 1.4fr 1fr 0.8fr; gap: 0.4rem; }
    .steps button { padding-inline: 0.4rem; }
    section { display: none; grid-template-rows: minmax(0, 1fr) auto; }
    section.book { grid-template-rows: auto minmax(0, 1fr); }
    h3 { display: none; }
    [data-step='book'] .book, [data-step='chapter'] .chapter, [data-step='verse'] .verse { display: grid; }
    .books, .grid { max-height: none; padding-bottom: 1rem; }
    .books { align-content: start; }
    .books button { min-height: 3rem; font-size: 1.05rem; }
    .grid { grid-template-columns: repeat(5, 1fr); align-content: start; gap: 0.5rem; }
    .grid button { min-height: 3.2rem; font-size: 1.05rem; }
    .chapter p { padding-bottom: 0.75rem; }
  }
</style>
