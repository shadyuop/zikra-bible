<script lang="ts">
  import Listen from './Listen.svelte';
  import { phone } from './phone';
  import Picture from './Picture.svelte';
  import RelatedArabic from './RelatedArabic.svelte';
  import { showEnglish, translations } from './view.svelte';
  import { study, testaments, total } from './study.svelte';
  import { language, type Status, type Verse } from './api';

  let { verse, done }: { verse: Verse; done: () => void } = $props();

  const fresh = $derived([...new Set(verse.words.map((w) => w.lemma_id))].filter((id) => study.isNew(id)));
  const lemma = $derived(fresh[0] ? study.lemma(fresh[0]) : undefined);
  const inVerse = $derived(verse.words.find((w) => w.lemma_id === lemma?.id));

  const uses = (count: number) => `${count.toLocaleString('en')}×`;

  let busy = $state(false);
  async function mark(status: Status) {
    if (!lemma) return;
    busy = true;
    const wasLast = fresh.length === 1;
    const saved = await study.setStatus(lemma.id, status);
    busy = false;
    if (saved && wasLast) done();
  }
</script>

{#if lemma && inVerse}
  <section class="panel stack" aria-label="New words">
    <div class="row top">
      <h2>{fresh.length} new {fresh.length === 1 ? 'word' : 'words'}{phone.current ? '' : ' before you translate'}</h2>
      <button class="link" onclick={done}>Skip to the verse</button>
    </div>
    <div class="card">
      <div class="word">
        {#if lemma.icon}<Picture picture={inVerse.icon ?? lemma.icon} size={phone.current ? 92 : 140} />{/if}
        <span class="hebrew" lang={language(lemma.id)}>{lemma.lemma}</span>
        <!-- Right under the word, before its meanings, so that they never need scrolling. -->
        <div class="choices">
          <button class="primary" disabled={busy} onclick={() => mark('learning')}>Learn this word</button>
          <button disabled={busy} onclick={() => mark('known')}>I already know it</button>
        </div>
      </div>
      <div class="stack about">
        {#if translations.arabic && inVerse.arabic}<p class="here-arabic"><span class="muted small">Van Dyck here</span><span lang="ar" class="arabic">{inVerse.arabic}</span></p>{/if}
        {#if showEnglish(inVerse.arabic)}<p class="meaning">{lemma.glosses.join('; ')}</p>{/if}
        <div class="row here">
          <span class="muted">In this verse: <span lang={language(lemma.id)} class="form">{inVerse.text}</span> {inVerse.translit}</span>
          <Listen recording={inVerse.audio} label="Hear it" />
        </div>
        {#if showEnglish(inVerse.arabic) && inVerse.sense !== null && lemma.senses[inVerse.sense]}
          <p>Meaning here: <strong>{lemma.senses[inVerse.sense]!.meaning}</strong></p>
          <p class="muted">It can also mean: {lemma.senses.filter((_, i) => i !== inVerse.sense).slice(0, 4).map((s) => s.meaning).join('; ')}</p>
        {/if}
        {#if translations.arabic}<RelatedArabic {lemma} />{/if}
        <p class="muted small">{uses(lemma.counts[study.chapter!.book] ?? 0)} in {study.book(study.chapter!.book).name}, {uses(total(lemma))} in the {testaments[study.testament]}</p>
      </div>
    </div>
  </section>
{/if}

<style>
  .top { justify-content: space-between; }
  .card { display: grid; grid-template-columns: minmax(18rem, 1fr) 1.1fr; gap: 1.75rem; align-items: start; min-height: 20rem; }
  .word { display: grid; justify-items: center; gap: 0.5rem; text-align: center; }
  .hebrew { font-size: 3.5rem; line-height: 1.4; }
  .choices { display: grid; grid-template-columns: 1fr 1fr; gap: 0.5rem; width: 100%; margin-top: 0.4rem; }
  .choices button { min-height: 3.2rem; padding-inline: 0.5rem; font-weight: 600; }
  .choices button:not(.primary) { border: 2px solid var(--accent); color: var(--accent); }
  .form { font-size: 1.4rem; }
  .meaning { font-size: 1.4rem; font-weight: 600; }
  .arabic { font-size: 1.6rem; line-height: 1.5; }
  .here-arabic { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 0.6rem; }
  @media (max-width: 44rem) {
    h2 { font-size: 1rem; }
    section { gap: 0.2rem; padding-block: 0.6rem 1rem; }
    .card { grid-template-columns: minmax(0, 1fr); gap: 0.9rem; min-height: 0; }
    .word { gap: 0; }
    .choices button { padding-inline: 0.2rem; font-size: 0.95rem; white-space: nowrap; }
    .hebrew { font-size: 2.9rem; line-height: 1.35; }
    .about { justify-items: center; text-align: center; }
    .here, .here-arabic { justify-content: center; }
  }
</style>
