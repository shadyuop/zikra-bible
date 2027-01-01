<script lang="ts">
  import { toggle, view } from './view.svelte';
</script>

<div class="mode" role="group" aria-label="Mode">
  <button aria-pressed={view.reading} onclick={() => { if (!view.reading) toggle('reading'); }}>Reading</button>
  <button aria-pressed={!view.reading} onclick={() => { if (view.reading) toggle('reading'); }}>Learning</button>
</div>

<style>
  .mode { display: grid; grid-template-columns: 1fr 1fr; gap: 0.2rem; padding: 0.2rem; border-radius: 11px; background: var(--sunken); }
  button { min-height: 2.1rem; padding: 0 1rem; border-color: transparent; border-radius: 9px; background: none; color: var(--muted); font-size: 0.92rem; }
  button[aria-pressed='true'] { background: var(--surface); box-shadow: 0 1px 4px rgb(20 35 70 / 0.18); }
  @media (max-width: 44rem) { .mode { flex: 0 0 min(100%, 20rem); } button { min-height: 2.2rem; } }
</style>
