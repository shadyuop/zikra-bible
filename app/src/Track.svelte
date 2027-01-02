<script lang="ts">
  /** How a switch looks. The button around it does the switching. */
  let { on }: { on: boolean } = $props();
</script>

<span class={['track', { on }]}></span>

<style>
  .track { position: relative; flex: none; width: 2.7rem; height: 1.6rem; border-radius: 1rem; background: var(--muted); transition: background-color 0.15s; }
  .track::after {
    content: '';
    position: absolute;
    inset: 0.2rem auto 0.2rem 0.2rem;
    width: 1.2rem;
    border-radius: 50%;
    background: #fff;
    transition: translate 0.15s;
  }
  .on { background: var(--accent); }
  .on::after { translate: 1.1rem; }
  @media (prefers-reduced-motion: reduce) { .track, .track::after { transition: none; } }
</style>
