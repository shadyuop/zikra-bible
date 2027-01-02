<script lang="ts">
  import type { Snippet } from 'svelte';
  import Sheet from './Sheet.svelte';
  import { phone } from './phone';

  /** Choices that open from a button: from the bottom of a phone's screen, or else below the button. Both are in an element of their own. */
  let { title, about, right = false, close, children }: {
    title: string;
    about: string;
    /** It ends where the button ends, not starts where that starts. */
    right?: boolean;
    close: () => void;
    children: Snippet;
  } = $props();

  let menu = $state<HTMLElement>();

  function show(menu: HTMLElement) {
    const beyond = menu.getBoundingClientRect().right + 8 - document.documentElement.clientWidth;
    if (beyond > 0) menu.style.translate = `${-beyond}px`;
    menu.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  }
</script>

<svelte:window
  onclick={(e) => { if (menu && !menu.parentElement!.contains(e.target as Node)) close(); }}
  onkeydown={(e) => { if (e.key === 'Escape') close(); }}
/>

{#snippet choices()}
  <h3>{title}</h3>
  <p class="muted small">{about}</p>
  <div>{@render children()}</div>
{/snippet}

{#if phone.current}
  <Sheet label={title} {close}><div class="panel list">{@render choices()}</div></Sheet>
{:else}
  <div class={['menu panel list', { right }]} role="group" aria-label={title} bind:this={menu} {@attach show}>{@render choices()}</div>
{/if}

<style>
  .list, .list > div { display: grid; gap: 0.9rem; }
  .list > p { margin-top: -0.7rem; }
  .menu { scroll-margin: 5rem 0 1rem; position: absolute; top: calc(100% + 0.5rem); left: 0; z-index: 1; width: 19rem; max-height: min(32rem, 100dvh - 9rem); padding: 1rem; overflow-y: auto; box-shadow: 0 18px 50px rgb(15 28 60 / 0.3); }
  .right { left: auto; right: 0; }
</style>
