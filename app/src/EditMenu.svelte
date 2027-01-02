<script lang="ts">
  import type { Snippet } from 'svelte';
  import Choices from './Choices.svelte';
  import Icon from './Icon.svelte';

  /** A small pencil that opens choices. */
  let { label, title, about, over = false, children }: {
    label: string;
    title: string;
    about: string;
    /** It lies over a picture's right corner. */
    over?: boolean;
    children: Snippet;
  } = $props();

  let open = $state(false);
</script>

<div class={['edit', { over }]}>
  <button class="icon" aria-label={label} title={label} aria-expanded={open} onclick={() => (open = !open)}><Icon name="edit" size={17} /></button>
  {#if open}<Choices {title} {about} right={over} close={() => (open = false)} {children} />{/if}
</div>

<style>
  .edit { position: relative; }
  .edit > button { position: relative; width: 2.1rem; min-height: 2.1rem; border-radius: 50%; color: var(--muted); }
  /* Small to look at, but as easy to touch as the other buttons. */
  .edit > button::after { content: ''; position: absolute; inset: -0.4rem; }
  .over { position: absolute; top: 0.6rem; right: 0.6rem; z-index: 1; }
  .over > button { border-color: rgb(255 255 255 / 0.22); background: rgb(10 18 40 / 0.62); -webkit-backdrop-filter: blur(12px); backdrop-filter: blur(12px); color: #fff; }
</style>
