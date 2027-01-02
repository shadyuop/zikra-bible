<script lang="ts">
  import { isDesktopApp } from './api';
  import { spoken, update } from './update.svelte';
</script>

{#if update.version && !update.later}
  <section class="new" aria-label="New version">
    <div>
      <strong>Sirag Bible {spoken(update.version)} is ready.</strong>
      {#if isDesktopApp}
        <span>The app closes and opens again, so first save what you are writing. Your progress stays.</span>
      {:else}
        <span>Your browser downloads it. Open the file to install it over this version. Your progress stays.</span>
      {/if}
      {#if update.notice}<span role="alert">{update.notice}</span>{/if}
    </div>
    <div class="row">
      <button class="primary" disabled={update.busy} onclick={update.install}>{update.busy && isDesktopApp ? 'Updating…' : 'Update'}</button>
      <button disabled={update.busy} onclick={() => (update.later = true)}>Later</button>
    </div>
  </section>
{/if}

<style>
  .new { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem 1.5rem; margin-bottom: 1rem; padding: 0.8rem 1rem; border-radius: var(--radius); background: var(--accent-soft); }
  .new div:first-child { flex: 1 1 18rem; }
  span { display: block; }
</style>
