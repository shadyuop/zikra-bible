<script lang="ts">
  import type { Lemma } from './api';

  let { lemma }: { lemma: Lemma } = $props();

  const r = $derived(lemma.related);

  const labels = {
    same: 'Same root in Arabic',
    shifted: 'Same root, different meaning',
    lookalike: 'Careful: only looks alike',
  };
</script>

{#if r}
  <div class={['related', r.kind === 'lookalike' && 'warn']}>
    <span class="label">{labels[r.kind]}</span>
    <p><strong lang="ar">{r.arabic}</strong> {r.meaning}</p>
    {#if r.note}<p class="muted">{r.note}</p>{/if}
  </div>
{/if}

<style>
  .related { padding: 0.6rem 0.8rem; border-radius: 10px; background: var(--sunken); }
  .warn { background: var(--warn-bg); }
  .label { font-size: 0.85rem; color: var(--muted); }
  strong { font-size: 1.35rem; margin-inline-end: 0.35rem; }
</style>
