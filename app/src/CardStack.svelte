<script lang="ts">
  import Listen from './Listen.svelte';
  import Icon from './Icon.svelte';
  import Picture from './Picture.svelte';
  import RelatedArabic from './RelatedArabic.svelte';
  import { call, language, type Grade, type Lemma } from './api';
  import { shuffled } from './sets';
  import { showEnglish, translations } from './view.svelte';
  import { study } from './study.svelte';

  /** With `look`, the cards are only looked through and no answer is recorded. */
  let { title, words, look = false, close }: { title: string; words: Lemma[]; look?: boolean; close: () => void } = $props();

  const grades: [Grade, string][] = [
    ['again', 'Forgot'],
    ['hard', 'Hard'],
    ['good', 'Good'],
    ['easy', 'Easy'],
  ];
  /** A word that returns sooner than this is asked again in the same sitting, after some other cards. */
  const SOON = 3600;
  const AFTER_FORGOTTEN = 4;
  const AFTER_RECALLED = 8;

  // The cards are fixed when the stack opens; answering them changes what is due.
  // svelte-ignore state_referenced_locally
  let queue = $state.raw(shuffled(words));
  // svelte-ignore state_referenced_locally
  const size = words.length;
  let flipped = $state(false);
  let busy = $state(false);
  let waits = $state.raw<number[]>([]);

  const lemma = $derived(queue[0]);
  const finished = $derived(size - new Set(queue.map((l) => l.id)).size);

  $effect(() => {
    const id = lemma?.id;
    waits = [];
    if (id && !look) study.run(async () => {
      const found = await call('waits', { lemma_id: id });
      if (lemma?.id === id) waits = found;
    });
  });

  function wait(seconds: number): string {
    const days = Math.round(seconds / 86_400);
    if (seconds < 3600) return `${Math.round(seconds / 60)} min`;
    if (days < 31) return days === 1 ? '1 day' : `${days} days`;
    const months = Math.round(days / 30.4);
    return months < 12 ? (months === 1 ? '1 month' : `${months} months`) : `${(days / 365).toFixed(1)} years`;
  }

  async function grade(value: Grade, place: number) {
    if (busy || waits.length === 0) return;
    busy = true;
    const word = lemma!;
    const soon = waits[place]! < SOON;
    if (await study.grade(word.id, value)) {
      const rest = queue.slice(1);
      if (soon) rest.splice(value === 'again' ? AFTER_FORGOTTEN : AFTER_RECALLED, 0, word);
      queue = rest;
      flipped = false;
      // The last word left would otherwise keep its old waits.
      if (rest[0]?.id === word.id) waits = await call('waits', { lemma_id: word.id });
    }
    busy = false;
  }

  function nextCard() {
    queue = queue.slice(1);
    flipped = false;
  }

  function onkeydown(event: KeyboardEvent) {
    if (!lemma || event.metaKey || event.ctrlKey || event.altKey) return;
    const choice = Number(event.key) - 1;
    if (event.key === ' ' && !(event.target as HTMLElement).closest('button')) flipped = !flipped;
    else if (flipped && !look && grades[choice]) grade(grades[choice][0], choice);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<section class="panel stack fill" aria-label={title}>
  <div class="top">
    <button class="icon" aria-label="Back to the sets" onclick={close}><Icon name="previous" /></button>
    <div class="progress">
      <p class="small"><strong>{title}</strong> <span class="muted">{finished} of {size} done</span></p>
      <div class="bar" aria-hidden="true"><span style:width="{(100 * finished) / size}%"></span></div>
    </div>
  </div>
  {#if lemma}
    <div class="stack card">
      <p class="word" lang={language(lemma.id)}>{lemma.lemma}</p>
      {#if flipped}
        {#if lemma.icon}<Picture picture={lemma.icon} size={112} />{/if}
        {#if showEnglish(lemma.example.arabic)}<p class="meaning">{lemma.glosses.join('; ')}</p>{/if}
        {#if translations.arabic && lemma.example.arabic}<p>Van Dyck: <span lang="ar" class="example">{lemma.example.arabic}</span></p>{/if}
        {#if translations.arabic}<RelatedArabic {lemma} />{/if}
        <p class="muted">In {study.title(lemma.example.verse)}: <span lang={language(lemma.id)} class="example">{lemma.example.text}</span></p>
        <Listen recording={lemma.example.audio} label="Hear it in that verse" />
      {:else if study.status(lemma.id) === 'new'}
        <p class="muted small">New word. Guess first, even if you don’t know it.</p>
      {/if}
    </div>
    <div class="actions">
      {#if !flipped}
        <button class="primary" onclick={() => (flipped = true)}>Show meaning</button>
      {:else if look}
        <button class="primary" onclick={nextCard}>Next word</button>
      {:else}
        {#each grades as [value, label], i (value)}
          <button disabled={busy || !waits.length} class={['grade', { primary: value === 'good' }]} onclick={() => grade(value, i)}>{label}<small>{waits.length ? wait(waits[i]!) : ' '}</small></button>
        {/each}
      {/if}
    </div>
  {:else}
    <div class="stack card">
      <h2>Well done</h2>
      <p>{look ? 'You have looked through the whole set.' : 'These words will come back at the right time, in Cards.'}</p>
      <div><button class="primary" onclick={close}>Back to the sets</button></div>
    </div>
  {/if}
</section>

<style>
  section { max-width: 40rem; margin: 0 auto; }
  .top { display: flex; align-items: center; gap: 0.8rem; }
  .progress { flex: 1; display: grid; gap: 0.35rem; }
  .progress p { display: flex; justify-content: space-between; gap: 0.5rem; }
  .bar { overflow: hidden; height: 0.4rem; border-radius: 1rem; background: var(--line); }
  .bar span { display: block; height: 100%; background: var(--accent); }
  .card { justify-items: center; align-content: center; flex: 1; min-height: 16rem; text-align: center; }
  .word { font-size: 4rem; line-height: 1.6; overflow-wrap: anywhere; }
  .meaning { font-size: 1.35rem; font-weight: 600; }
  .example { font-size: 1.3rem; }
  .actions { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 0.5rem; }
  .actions button { min-height: 3.2rem; }
  .grade { display: grid; justify-items: center; align-content: center; line-height: 1.25; }
  .grade small { min-height: 1.1em; opacity: 0.8; font-size: 0.78rem; font-weight: 400; }
</style>
