<script lang="ts">
  import { toggle, view } from './view.svelte';
</script>

<button role="switch" aria-checked={view.newWords} onclick={() => toggle('newWords')}>New words<span class="track"></span></button>

<style>
  button { display: inline-flex; align-items: center; gap: 0.6rem; padding: 0 0.6rem; border-color: transparent; background: none; font-size: 0.95rem; }
  button[aria-checked='false'] { color: var(--muted); }
  .track { position: relative; width: 2.7rem; height: 1.6rem; border-radius: 1rem; background: var(--muted); transition: background-color 0.15s; }
  .track::after {
    content: '';
    position: absolute;
    inset: 0.2rem auto 0.2rem 0.2rem;
    width: 1.2rem;
    border-radius: 50%;
    background: #fff;
    transition: translate 0.15s;
  }
  [aria-checked='true'] .track { background: var(--accent); }
  [aria-checked='true'] .track::after { translate: 1.1rem; }
  @media (max-width: 44rem) { button { padding: 0 0.25rem; } }
  @media (prefers-reduced-motion: reduce) { .track, .track::after { transition: none; } }
</style>
