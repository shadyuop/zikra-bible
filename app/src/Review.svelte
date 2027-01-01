<script lang="ts">
  import Listen from './Listen.svelte';
  import Picture from './Picture.svelte';
  import RelatedArabic from './RelatedArabic.svelte';
  import { call, type Grade, type Lemma } from './api';
  import { study } from './study.svelte';

  let queue = $state.raw<Lemma[]>();
  let revealed = $state(false);
  let busy = $state(false);
  const lemma = $derived(queue?.[0]);

  const grades: [Grade, string][] = [
    ['again', 'Forgot'],
    ['hard', 'Hard'],
    ['good', 'Good'],
    ['easy', 'Easy'],
  ];

  async function load() {
    queue = (await call('due', {})).map((d) => d.lemma);
  }
  study.run(load);

  async function grade(value: Grade) {
    busy = true;
    if (await study.grade(lemma!.id, value)) {
      revealed = false;
      queue = queue!.slice(1);
      if (!queue.length) await study.run(load);
    }
    busy = false;
  }

  function when(seconds: number): string {
    return new Date(seconds * 1000).toLocaleString([], { weekday: 'long', day: 'numeric', month: 'long', hour: 'numeric', minute: '2-digit' });
  }
</script>

{#if lemma}
  <section class="panel stack fill" aria-label="Review">
    <p class="muted">{queue!.length} to review</p>
    <p class="hebrew" lang="he">{lemma.lemma}</p>
    {#if revealed}
      <div class="stack answer">
        {#if lemma.icon}<Picture picture={lemma.icon} size={112} />{/if}
        <p class="meaning">{lemma.glosses.join('; ')}</p>
        {#if lemma.example.arabic}<p>Van Dyck: <span lang="ar" class="arabic">{lemma.example.arabic}</span></p>{/if}
        <RelatedArabic {lemma} />
        <p class="muted">In {study.title(lemma.example.verse)}: <span lang="he" class="arabic">{lemma.example.text}</span></p>
        <Listen recording={lemma.example.audio} label="Hear it in that verse" />
      </div>
      <div class="row center actions">
        {#each grades as [value, label] (value)}
          <button disabled={busy} class={{ primary: value === 'good' }} onclick={() => grade(value)}>{label}</button>
        {/each}
      </div>
    {:else}
      <div class="row center actions"><button class="primary" onclick={() => (revealed = true)}>Show meaning</button></div>
    {/if}
  </section>
{:else if queue}
  <section class="panel stack">
    <h2>Nothing to review right now</h2>
    {#if study.progress!.stats.next_due_at}
      <p>Your next word is due {when(study.progress!.stats.next_due_at)}.</p>
    {:else}
      <p>Choose “Learn this word” while reading, and it will come back here ten minutes later.</p>
    {/if}
  </section>
{/if}

<style>
  section { max-width: 40rem; margin: 0 auto; }
  .hebrew { font-size: 4rem; line-height: 1.6; text-align: center; }
  .answer { justify-items: center; text-align: center; }
  .meaning { font-size: 1.35rem; font-weight: 600; }
  .arabic { font-size: 1.3rem; }
  .center { justify-content: center; }
</style>
