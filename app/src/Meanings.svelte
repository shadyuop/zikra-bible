<script lang="ts">
  import { showArabic } from './view.svelte';
  import { study } from './study.svelte';
  import { arabicUnder, language, type Lemma } from './api';

  /** `here` is the meaning in the verse being read. */
  let { lemma, here }: { lemma: Lemma; here: number | null } = $props();

  const FEW = 5;
  let all = $state(false);
  const order = $derived(lemma.senses.map((_, i) => i).sort((a, b) => Number(b === here) - Number(a === here) || a - b));
  const shown = $derived(all ? order : order.slice(0, FEW));
</script>

{#if lemma.senses.length}
  <div>
    <h3>Meanings of this word</h3>
    <ul>
      {#each shown as i (i)}
        {const sense = $derived(lemma.senses[i]!)}
        <li class={{ here: i === here }}>
          <p><strong>{sense.meaning}</strong> <span class="muted small">{sense.count.toLocaleString('en')}×</span>{#if i === here}<span class="tag">in this verse</span>{/if}</p>
          {#if i !== here}
            <p class="example">
              <span lang={language(lemma.id)}>{sense.example.text}</span>
              {#if showArabic() && arabicUnder(sense.example)}<span lang="ar">{arabicUnder(sense.example)}</span>{/if}
              <button class="link small" onclick={() => study.visit(sense.example.verse)}>{study.title(sense.example.verse)}</button>
            </p>
          {/if}
        </li>
      {/each}
    </ul>
    {#if lemma.senses.length > FEW}
      <button class="link small" onclick={() => (all = !all)}>{all ? 'Show fewer' : `Show all ${lemma.senses.length} meanings`}</button>
    {/if}
  </div>
{:else if lemma.definitions.length}
  <details>
    <summary>What this word can mean</summary>
    <p class="muted small">From the dictionary. It doesn’t say which of these the verse means.</p>
    {#each lemma.definitions as group, i (i)}
      {#if group.stem}<h4>{group.stem}</h4>{/if}
      <ul class="plain">{#each group.meanings as meaning (meaning)}<li>{meaning}</li>{/each}</ul>
    {/each}
  </details>
{/if}

<style>
  h4 { margin: 0.6rem 0 0; }
  .plain { gap: 0.15rem; }
  .plain li { padding: 0.25rem 0.75rem; }
  summary { cursor: pointer; font-weight: 600; }
  ul { display: grid; gap: 0.3rem; margin: 0.4rem 0; padding: 0; list-style: none; }
  li { padding: 0.45rem 0.75rem; border-radius: 10px; background: var(--sunken); }
  .here { background: var(--gold-soft); }
  .tag { margin-inline-start: 0.5rem; font-size: 0.8rem; font-weight: 600; }
  .example { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 0.75rem; }
  .example [lang='he'] { font-size: 1.3rem; }
  .example [lang='ar'] { font-size: 1.1rem; }
</style>
