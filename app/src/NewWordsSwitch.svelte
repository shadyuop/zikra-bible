<script lang="ts">
  import Track from './Track.svelte';
  import { toggle, view } from './view.svelte';
</script>

<button role="switch" aria-checked={view.newWords} onclick={() => toggle('newWords')}>New words<Track on={view.newWords} /></button>

<style>
  button { display: inline-flex; align-items: center; gap: 0.6rem; padding: 0 0.6rem; border-color: transparent; background: none; font-size: 0.95rem; }
  button[aria-checked='false'] { color: var(--muted); }
  @media (max-width: 44rem) { button { padding: 0 0.25rem; } }
</style>
