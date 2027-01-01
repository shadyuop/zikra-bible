<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  /** A panel that rises from the bottom of a phone's screen. */
  let { label, close, children }: { label: string; close: () => void; children: Snippet } = $props();

  function open(dialog: HTMLDialogElement) {
    dialog.showModal();
    dialog.scrollTop = 0;
  }
</script>

<!-- A tap outside the content lands on the dialog itself. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Escape closes a dialog) -->
<dialog aria-label={label} onclose={close} onclick={(e) => { if (e.target === e.currentTarget) close(); }} {@attach open}>
  <div class="content">
    <div class="bar"><button class="icon" aria-label="Close" onclick={close}><Icon name="down" /></button></div>
    {@render children()}
  </div>
</dialog>

<style>
  dialog {
    width: 100%;
    max-width: none;
    max-height: 82dvh;
    margin: auto 0 0;
    padding: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    border: 0;
    border-radius: 22px 22px 0 0;
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 -12px 40px rgb(10 18 40 / 0.25);
    animation: rise 0.22s ease-out;
  }
  dialog::backdrop { background: rgb(8 14 30 / 0.45); }
  .content { padding-bottom: env(safe-area-inset-bottom); }
  .bar { position: sticky; top: 0; z-index: 1; display: grid; justify-items: center; background: var(--surface); }
  .bar button { width: 5rem; border-color: transparent; background: none; color: var(--muted); }
  .content :global(.panel) { padding-top: 0; border: 0; }
  @keyframes rise { from { transform: translateY(40%); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { dialog { animation: none; } }
</style>
