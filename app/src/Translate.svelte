<script lang="ts">
  import { askClaude, call, canAskHere, message, openAssistant, type Assistant, type Attempt, type Verse } from './api';
  import { study } from './study.svelte';

  let { verse }: { verse: Verse } = $props();

  let text = $state('');
  let attempt = $state.raw<Attempt | null>(null);
  let showReference = $state(false);
  let question = $state('');
  let assistant = $state<Assistant>('claude');
  let asking = $state(false);
  let answer = $state('');
  let notice = $state('');

  const names: Record<Assistant, string> = { claude: 'Claude', chatgpt: 'ChatGPT', gemini: 'Gemini' };
  const unsaved = $derived(text.trim() !== (attempt?.text ?? ''));

  study.run(async () => {
    attempt = await call('latest_attempt', { verse: verse.id });
    text = attempt?.text ?? '';
  });

  // Claude can save feedback from its own window while this screen is open.
  $effect(() => {
    const timer = setInterval(async () => {
      const latest = await call('latest_attempt', { verse: verse.id }).catch(() => undefined);
      if (latest && latest.id === attempt?.id) attempt = latest;
    }, 4000);
    return () => clearInterval(timer);
  });

  async function save() {
    attempt = await call('save_attempt', { verse: verse.id, text });
  }

  /** Saves the latest wording first, so the assistant sees what is on screen. */
  async function saveBeforeAsking() {
    if (unsaved && text.trim()) await save();
  }

  async function ask() {
    asking = true;
    answer = notice = '';
    try {
      await saveBeforeAsking();
      const reply = await askClaude(verse.id, question);
      answer = reply.text;
      const saved = reply.updated.length ? `Claude updated its notes: ${reply.updated.join(', ')}. See them under Memory.` : '';
      notice = [saved, reply.problem].filter(Boolean).join(' ');
    } catch (e) {
      notice = message(e);
    }
    asking = false;
  }

  async function copyAndOpen() {
    answer = notice = '';
    try {
      await saveBeforeAsking();
      await navigator.clipboard.writeText(await call('question', { verse: verse.id, text: question }));
      await openAssistant(assistant);
      notice = `Copied. Paste it into ${names[assistant]} and send it.`;
    } catch (e) {
      notice = message(e);
    }
  }
</script>

<section class="panel stack">
  <label class="stack">
    <h2>Your translation</h2>
    <textarea rows="3" dir="auto" bind:value={text} placeholder="Arabic or English"></textarea>
  </label>
  <div class="row">
    <button class="primary" disabled={!unsaved || !text.trim()} onclick={() => study.run(save)}>
      {attempt && !unsaved ? 'Saved' : 'Save translation'}
    </button>
    <button onclick={() => (showReference = !showReference)}>{showReference ? 'Hide' : 'Show'} Van Dyck</button>
  </div>
  {#if showReference}<p lang="ar" class="reference">{verse.arabic}</p>{/if}
  {#each attempt?.feedback ?? [] as f}
    <div class="feedback">
      <h3>Feedback saved by Claude</h3>
      <p dir="auto">{f.text}</p>
    </div>
  {/each}
</section>

<section class="panel stack">
  <label class="stack">
    <h2>Ask for help</h2>
    <textarea rows="2" dir="auto" bind:value={question} placeholder="Leave empty to have your translation checked"></textarea>
  </label>
  <div class="row">
    {#if canAskHere}
      <button class="primary" disabled={asking} onclick={ask}>{asking ? 'Claude is thinking…' : 'Ask Claude here'}</button>
      <span class="muted">or</span>
    {/if}
    <select aria-label="Assistant" bind:value={assistant}>
      {#each Object.entries(names) as [id, name] (id)}<option value={id}>{name}</option>{/each}
    </select>
    <button onclick={copyAndOpen}>Copy and open {names[assistant]}</button>
  </div>
  <div aria-live="polite">
    {#if answer}<p class="answer" dir="auto">{answer}</p>{/if}
    {#if notice}<p class={{ muted: !!answer }}>{notice}</p>{/if}
  </div>
</section>

<style>
  .reference { font-size: 1.45rem; line-height: 1.9; }
  .feedback { padding: 0.75rem 0.9rem; border-radius: 6px; background: var(--bg); }
  .feedback p, .answer { white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
