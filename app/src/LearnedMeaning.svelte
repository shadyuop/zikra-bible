<script lang="ts">
  import { toLearn } from './view.svelte';
  import type { Word } from './api';

  /** A word's meaning, in what the learner chose for cards and word lists. */
  let { word, glosses }: { word: Pick<Word, 'arabic' | 'literal'>; glosses: string[] } = $props();

  const shown = $derived(toLearn(word));
</script>

{#if shown.literal}<p lang="ar" class="arabic">{shown.literal}</p>{/if}
{#if shown.arabic}<p class="van-dyck"><span class="muted small">Van Dyck</span> <span lang="ar" class={{ arabic: !shown.literal }}>{shown.arabic}</span></p>{/if}
{#if shown.english}<p class="english">{glosses.join('; ')}</p>{/if}

<style>
  p { font-size: 1.1em; }
  .van-dyck { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 0.5rem; }
  .arabic { font-size: 1.3em; line-height: 1.5; }
  p.arabic { text-align: start; }
  .english { font-weight: 600; }
</style>
