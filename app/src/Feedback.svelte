<script lang="ts">
  import { untrack } from 'svelte';
  import { outbox } from './outbox.svelte';
  import { spoken } from './update.svelte';

  /** A small window to write to the makers of the app. */
  let { close }: { close: () => void } = $props();

  const writing = $derived(outbox.state === 'writing' || outbox.state === 'sending');

  // Once, when the window opens. Inside `open` it would run again each time the state changes.
  if (untrack(() => outbox.state) !== 'sending') outbox.state = 'writing';

  const open = (dialog: HTMLDialogElement) => dialog.showModal();

  function send(event: SubmitEvent) {
    event.preventDefault();
    outbox.send();
  }
</script>

<!-- A tap outside the content lands on the dialog itself. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Escape closes a dialog) -->
<dialog aria-labelledby="feedback-title" onclose={close} onclick={(e) => { if (e.target === e.currentTarget) close(); }} {@attach open}>
  <div class="content">
    {#if writing}
      <form onsubmit={send}>
        <h2 id="feedback-title">Send feedback</h2>
        <label>
          A problem, an idea or a wish
          <textarea dir="auto" rows="6" maxlength="5000" required placeholder="اكتب بالعربي أو بالإنجليزي" bind:value={outbox.text}></textarea>
        </label>
        <label>Your name, if you like<input type="text" dir="auto" maxlength="100" bind:value={outbox.name} /></label>
        <p class="muted small">The app’s version ({spoken(__APP_VERSION__)}) and the kind of device go with it.</p>
        {#if outbox.problem}<p class="error" role="alert">{outbox.problem}</p>{/if}
        <div class="row">
          <button class="primary" disabled={outbox.state === 'sending' || !outbox.text.trim()}>{outbox.state === 'sending' ? 'Sending…' : 'Send'}</button>
          <button type="button" onclick={close}>Cancel</button>
        </div>
      </form>
    {:else}
      <div class="done" role="status">
        <h2 id="feedback-title">{outbox.state === 'sent' ? 'Sent. Thank you!' : 'Saved. Thank you!'}</h2>
        {#if outbox.state === 'waiting'}<p>It can’t be sent now. The app sends it by itself when there is internet.</p>{/if}
      </div>
      <div class="row"><button class="primary" onclick={close}>Close</button></div>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(30rem, 100% - 2rem);
    max-height: calc(100dvh - 2rem);
    padding: 0;
    overflow-y: auto;
    border: 0;
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 12px 40px rgb(10 18 40 / 0.25);
  }
  dialog::backdrop { background: rgb(8 14 30 / 0.45); }
  .content, form { display: grid; gap: 1rem; }
  .content { padding: 1.25rem; }
  h2, p { margin: 0; }
  label { display: grid; gap: 0.35rem; }
  .done { display: grid; gap: 0.5rem; }
</style>
