<script lang="ts">
  import type { Verse } from './api';
  import { translations } from './view.svelte';

  /** The verse in each translation the learner chose. */
  let { verse }: { verse: Verse } = $props();
  const arabic = $derived(
    (
      [['arabic', 'فان دايك'], ['mushtaraka', 'المشتركة'], ['hayat', 'كتاب الحياة']] as const
    ).filter(([id]) => translations[id]).map(([id, name]) => [name, verse[id]]),
  );
  const newTestament = $derived(verse.words[0]!.lemma_id.startsWith('G'));
</script>

<div class="stack">
  {#each arabic as [name, text] (name)}
    <p lang="ar" class="arabic">{#if arabic.length > 1}<small class="muted">{name}</small>{/if}{text}</p>
  {/each}
  {#if translations.english}
    {#if verse.english}<p lang="en" class="english">{verse.english}</p>
    {:else}<p class="muted small">The World English Bible leaves this verse out.</p>{/if}
  {/if}
  {#if translations.coptic}
    {#if verse.coptic}<p lang="cop" class="coptic">{verse.coptic}</p>
    {:else}<p class="muted small">{newTestament ? 'The Coptic text leaves this verse out.' : 'Coptic is here only for the New Testament.'}</p>{/if}
  {/if}
</div>

<style>
  .arabic { font-size: 1.45rem; line-height: 1.9; }
  .arabic small { display: block; font-size: 0.95rem; line-height: 1.5; }
  .english { font-size: 1.1rem; line-height: 1.6; }
  .coptic { font-size: 1.3rem; line-height: 1.8; }
</style>
