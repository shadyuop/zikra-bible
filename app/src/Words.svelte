<script lang="ts">
  import Listen from './Listen.svelte';
  import LearnedMeaning from './LearnedMeaning.svelte';
  import Picture from './Picture.svelte';
  import { learnsInArabic } from './view.svelte';
  import { study, testaments, total } from './study.svelte';
  import { language, type Lemma, type Status } from './api';

  const PAGE = 60;
  let filter = $state<Status>('learning');
  let everywhere = $state(false);
  let search = $state('');
  let shown = $state(PAGE);

  const book = $derived(study.book(study.chapter!.book));
  const uses = $derived((l: Lemma) => (everywhere ? total(l) : (l.counts[book.id] ?? 0)));
  const vocabulary = $derived(Object.values(study.content!.lemmas).filter((l) => l.kind !== 'name' && language(l.id) === (study.testament === 'new' ? 'grc' : 'he') && uses(l) > 0));
  const count = (status: Status) => vocabulary.filter((l) => study.status(l.id) === status).length;
  const filters = $derived<[Status, string, number][]>([
    ['new', 'New', count('new')],
    ['learning', 'Learning', count('learning')],
    ['known', 'Known', count('known')],
  ]);

  /** Without vowel marks, so that typed letters match. */
  const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  function matches(l: Lemma, wanted: string) {
    return [l.lemma, ...l.glosses, l.related?.arabic ?? '', l.example.literal ?? '', l.example.arabic ?? ''].some((text) => plain(text).includes(wanted));
  }
  const words = $derived.by(() => {
    const wanted = plain(search.trim());
    return vocabulary
      .filter((l) => study.status(l.id) === filter && (!wanted || matches(l, wanted)))
      .sort((a, b) => uses(b) - uses(a));
  });
  const coverage = $derived.by(() => {
    const sum = (list: Lemma[]) => list.reduce((all, l) => all + uses(l), 0);
    return (100 * sum(vocabulary.filter((l) => study.status(l.id) !== 'new'))) / sum(vocabulary);
  });
</script>

<div class="stack">
  <section class="panel stack">
    <div class="row" role="group" aria-label="Count words in">
      <button aria-pressed={!everywhere} onclick={() => { everywhere = false; shown = PAGE; }}>{book.name}</button>
      <button aria-pressed={everywhere} onclick={() => { everywhere = true; shown = PAGE; }}>{testaments[study.testament]}</button>
    </div>
    <p>You have met the words that make up <strong>{coverage.toFixed(coverage < 10 ? 1 : 0)}%</strong> of {everywhere ? `the ${testaments[study.testament]}` : book.name}, not counting names.</p>
    <div class="bar"><span style:width="{coverage}%"></span></div>
  </section>
  <div class="row">
    <div class="row filters" role="group" aria-label="Show">
      {#each filters as [value, label, count] (value)}
        <button aria-pressed={filter === value} onclick={() => { filter = value; shown = PAGE; }}>{label} ({count.toLocaleString('en')})</button>
      {/each}
    </div>
    <input type="search" aria-label="Search these words" placeholder="Search in {study.testament === 'new' ? 'Greek' : 'Hebrew'}, English or Arabic" dir="auto" bind:value={search} oninput={() => (shown = PAGE)} />
  </div>
  {#if words.length}
    <ul>
      {#each words.slice(0, shown) as l (l.id)}
        <li class="panel">
          {#if l.icon}<Picture picture={l.icon} size={56} />{/if}
          <div class="about">
            <p><span lang={language(l.id)} class="big">{l.lemma}</span></p>
            <div class="meaning"><LearnedMeaning word={l.example} glosses={l.glosses} /></div>
            {#if learnsInArabic() && l.related && l.related.kind !== 'lookalike'}<p class="muted"><span lang="ar" class="arabic">{l.related.arabic}</span> {l.related.meaning}</p>{/if}
            <p class="muted small">{uses(l).toLocaleString('en')}× in {everywhere ? `the ${testaments[study.testament]}` : book.name}. Heard in {study.title(l.example.verse)}.</p>
          </div>
          <Listen compact recording={l.example.audio} label="Hear {l.example.text}" />
        </li>
      {/each}
    </ul>
    {#if words.length > shown}<div><button onclick={() => (shown += PAGE)}>Show more</button></div>{/if}
  {:else}
    <p class="muted">{search.trim() ? 'No words here match your search.' : 'No words here yet.'}</p>
  {/if}
</div>

<style>
  @media (max-width: 44rem) { .filters { flex-wrap: nowrap; width: 100%; gap: 0.35rem; } .filters button { flex: auto; padding-inline: 0.3rem; font-size: 0.9rem; } }
  .bar { height: 0.5rem; overflow: hidden; border-radius: 1rem; background: var(--accent-soft); }
  .bar span { display: block; height: 100%; border-radius: 1rem; background: var(--gold); }
  input { flex: 1; min-width: 14rem; }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr)); gap: 0.75rem; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 1rem; padding: 0.9rem 1rem; }
  .about { flex: 1; min-width: 0; }
  .big { font-size: 1.7rem; line-height: 1.4; }
  .arabic { font-size: 1.15rem; }
  .meaning { display: grid; justify-items: start; font-size: 0.95rem; }
</style>
