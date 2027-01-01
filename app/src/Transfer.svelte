<script lang="ts">
  import { call, saveProgress, type Saved } from './api';
  import { study } from './study.svelte';

  let { unsaved, onimport }: { unsaved: boolean; onimport: () => void } = $props();

  let chosen = $state.raw<{ file: string; holds: Saved }>();
  /** The progress the last import replaced. */
  let before = $state.raw<string>();
  let done = $state('');
  let busy = $state(false);

  const many = (n: number, one: string) => `${n.toLocaleString()} ${one}${n === 1 ? '' : 's'}`;
  const list = new Intl.ListFormat('en');
  const contents = (s: Saved) =>
    list.format([
      `${many(s.known, 'known word')}`,
      `${s.learning.toLocaleString()} being learned`,
      many(s.reviews, 'review'),
      many(s.translations, 'translation'),
      many(s.notes, 'note'),
    ]);

  async function act(action: () => Promise<void>) {
    if (busy) return;
    busy = true;
    done = '';
    await study.run(action);
    busy = false;
  }

  const save = () => act(async () => void (done = (await saveProgress()) ? 'Your progress is saved in the file.' : ''));

  async function choose(input: HTMLInputElement) {
    const picked = input.files?.[0];
    input.value = ''; // So the same file can be chosen again.
    chosen = undefined;
    if (!picked) return;
    await act(async () => {
      const file = await picked.text();
      chosen = { file, holds: await call('check_import', { file }) };
    });
  }

  const replace = (file: string, message: string, undo: boolean) =>
    act(async () => {
      const replaced = await call('import', { file });
      before = undo ? replaced : undefined;
      chosen = undefined;
      done = message;
      onimport();
      await study.reload();
    });
</script>

<section class="panel stack">
  <h2>Move or keep your progress</h2>
  <p>Export saves your words, review times, translations and notes in one file. Import it on another device to continue there. Anyone who has the file can read your notes and translations.</p>
  <div class="row">
    <button onclick={save} disabled={busy}>Export</button>
    <label class="button" aria-disabled={busy}>Import<input type="file" accept=".json,application/json" disabled={busy} onchange={(e) => choose(e.currentTarget)} /></label>
  </div>
  {#if chosen}
    {const holds = $derived(chosen.holds)}
    <div class="ask stack" role="group" aria-label="Import this file?">
      <p>
        <strong>This file is from {new Date(holds.saved_at * 1000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}.</strong>
        It has {contents(holds)}.
      </p>
      <p>Importing it replaces all the progress on this device{unsaved ? ', including the notes you haven’t saved above' : ''}. A copy of what you have now is kept.</p>
      <div class="row">
        <button class="primary" disabled={busy} onclick={() => replace(chosen!.file, 'The file is imported.', true)}>Replace my progress</button>
        <button disabled={busy} onclick={() => (chosen = undefined)}>Cancel</button>
      </div>
    </div>
  {/if}
  {#if done}
    <div class="row" role="status">
      <span>{done}</span>
      {#if before}<button disabled={busy} onclick={() => replace(before!, 'Your earlier progress is back.', false)}>Undo import</button>{/if}
    </div>
  {/if}
</section>

<style>
  .button { position: relative; display: inline-flex; align-items: center; cursor: pointer; }
  .button input { position: absolute; inset: 0; width: 100%; opacity: 0; cursor: pointer; }
  .button:focus-within { outline: 2px solid var(--accent); outline-offset: 2px; }
  .ask { padding: 1rem; border-radius: var(--radius); background: var(--sunken); }
</style>
