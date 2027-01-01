<script lang="ts">
  import { call, isDesktopApp, openMemoryFolder, type Note, type Topic } from './api';
  import { study } from './study.svelte';
  import Transfer from './Transfer.svelte';

  const titles: Record<Topic, string> = {
    strengths: 'What you do well',
    weaknesses: 'What needs practice',
    grammar: 'Your grammar',
  };

  let saved = $state.raw<Note[]>([]);
  let drafts = $state<Partial<Record<Topic, string>>>({});

  const draft = (note: Note) => drafts[note.topic] ?? note.text;

  const load = () => study.run(async () => void (saved = await call('memory', {})));
  load();

  let clash = $state<Topic>();
  async function save({ topic, text }: Note) {
    clash = undefined;
    const ok = await study.run(async () => {
      saved = await call('save_memory', { topic, original: text, text: drafts[topic]! });
    });
    if (ok) delete drafts[topic];
    else {
      // Work from the version now on disk. The learner's own text stays on screen.
      saved = await call('memory', {}).catch(() => saved);
      if (saved.find((n) => n.topic === topic)?.text !== text) clash = topic;
    }
  }
</script>

<div class="stack">
  <p>These notes go with every question you ask Claude, ChatGPT or Gemini. When you paste the reply back, the app updates them with anything new about your Hebrew or Greek. You can change them too.</p>
  {#each saved as note (note.topic)}
    <section class="panel stack">
      <label class="stack">
        <h2>{titles[note.topic]}</h2>
        <textarea
          rows="6"
          dir="auto"
          value={draft(note)}
          oninput={(e) => (drafts[note.topic] = e.currentTarget.value)}
          placeholder="Nothing yet"
        ></textarea>
      </label>
      {#if draft(note).trim() !== note.text}
        <div class="row">
          <button class="primary" onclick={() => save(note)}>Save</button>
          <button onclick={() => delete drafts[note.topic]}>Undo changes</button>
          {#if clash === note.topic}<span>This note changed while you were editing. Save again to keep yours, or undo to see the new one.</span>{/if}
        </div>
      {/if}
    </section>
  {/each}
  <Transfer unsaved={saved.some((n) => draft(n).trim() !== n.text)} onimport={() => { drafts = {}; clash = undefined; load(); }} />
  {#if isDesktopApp}<div><button onclick={() => study.run(openMemoryFolder)}>Open the notes folder</button></div>{/if}
</div>
