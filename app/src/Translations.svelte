<script lang="ts">
  import type { Verse } from './api';
  import { translations } from './view.svelte';

  /** The verse in each translation the learner chose. */
  let { verse }: { verse: Verse } = $props();
  const newTestament = $derived(verse.words[0]!.lemma_id.startsWith('G'));
</script>

<div class="stack">
  {#if translations.arabic}<p lang="ar" class="arabic">{verse.arabic}</p>{/if}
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
  .english { font-size: 1.1rem; line-height: 1.6; }
  .coptic { font-size: 1.3rem; line-height: 1.8; }
</style>
