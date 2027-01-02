<script lang="ts" module>
  /** Translations not saved yet, by verse, so that leaving a verse doesn't lose them. */
  const drafts = new Map<string, string>();
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import { untrack } from 'svelte';
  import { askClaude, call, canAskHere, message, openAssistant, type Answer, type Assistant, type Attempt, type Verse } from './api';
  import { study } from './study.svelte';
  import Icon from './Icon.svelte';
  import { isLast, toggle, toggleTranslation, translations, view } from './view.svelte';
  import EditMenu from './EditMenu.svelte';
  import VersionList from './VersionList.svelte';
  import Translations from './Translations.svelte';

  let { verse }: { verse: Verse } = $props();

  let text = $state(untrack(() => drafts.get(verse.id)) ?? '');
  let showReference = $state(false);
  let attempt = $state.raw<Attempt | null>(null);
  let question = $state('');
  let assistant = $state<Assistant>('claude');
  let asking = $state(false);
  let answer = $state('');
  let notice = $state('');
  let pasting = $state(false);
  let pasted = $state('');

  const names: Record<Assistant, string> = { claude: 'Claude', chatgpt: 'ChatGPT', gemini: 'Gemini' };
  /** An empty question asks about the learner's translation, which is hidden without the new words. */
  const unasked = $derived(!view.newWords && !question.trim());
  const unsaved = $derived(text.trim() !== (attempt?.text ?? ''));

  study.run(async () => {
    attempt = await call('latest_attempt', { verse: verse.id });
    text ||= attempt?.text ?? '';
  });

  $effect(() => {
    if (unsaved && text.trim()) drafts.set(verse.id, text);
    else drafts.delete(verse.id);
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

  function show(reply: Answer, saved = '') {
    answer = reply.text;
    const notes = reply.updated.length ? `Notes updated: ${reply.updated.join(', ')}. See them under Memory.` : '';
    notice = [saved, notes, reply.problem].filter(Boolean).join(' ');
  }

  /** Fills in what was copied. If the phone doesn't allow that, the learner pastes it themselves. */
  async function paste() {
    answer = notice = '';
    pasting = true;
    pasted = await navigator.clipboard.readText().catch(() => '');
  }

  async function saveReply() {
    try {
      const reply = await call('take_reply', { verse: verse.id, reply: pasted });
      attempt = await call('latest_attempt', { verse: verse.id });
      const kept = attempt?.feedback.some((f) => f.text === reply.text);
      show(reply, !reply.text ? '' : kept ? 'The reply is saved under your translation.' : 'The reply isn’t kept, because this verse has no translation yet.');
      if (kept) answer = ''; // It is already on screen, above.
      pasting = false;
      pasted = '';
    } catch (e) {
      notice = message(e);
    }
  }

  async function ask() {
    asking = true;
    answer = notice = '';
    try {
      await saveBeforeAsking();
      show(await askClaude(verse.id, question));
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
      notice = `Copied. Paste it into ${names[assistant]} and send it. Then copy the reply and come back here.`;
    } catch (e) {
      notice = message(e);
    }
  }
</script>

{#if view.newWords}
  <section class="panel stack translation">
    {@render head('Your translation')}
    <textarea aria-label="Your translation" rows="3" dir="auto" bind:value={text} placeholder="Arabic or English"></textarea>
    <div class="row">
      <button class="primary" disabled={!unsaved || !text.trim()} onclick={() => study.run(save)}>
        {attempt && !unsaved ? 'Saved' : 'Save translation'}
      </button>
      <button onclick={() => (showReference = !showReference)}>{showReference ? 'Hide' : 'Show'} translations</button>
      {#if showReference}{@render versions()}{/if}
    </div>
    {#if showReference}<Translations {verse} />{/if}
    {#each attempt?.feedback ?? [] as f}
      <div class="feedback">
        <h3>Feedback on your translation</h3>
        <p dir="auto">{f.text}</p>
      </div>
    {/each}
  </section>
{:else}
  <section class="panel stack translation">
    {@render head('Translation', versions)}
    <Translations {verse} />
  </section>
{/if}

<section class="panel stack">
  <label class="stack">
    <h2>Ask for help</h2>
    <textarea rows="2" dir="auto" bind:value={question} placeholder={view.newWords ? 'Leave empty to have your translation checked' : 'Ask about this verse'}></textarea>
  </label>
  <div class="row">
    {#if canAskHere}
      <button class="primary" disabled={asking || unasked} onclick={ask}>{asking ? 'Claude is thinking…' : 'Ask Claude here'}</button>
      <span class="muted">or</span>
    {/if}
    <select aria-label="Assistant" bind:value={assistant}>
      {#each Object.entries(names) as [id, name] (id)}<option value={id}>{name}</option>{/each}
    </select>
    <button disabled={unasked} onclick={copyAndOpen}>Copy and open {names[assistant]}</button>
    {#if !pasting}<button onclick={paste}>Paste the reply</button>{/if}
  </div>
  {#if pasting}
    <label class="stack">
      <span>The reply</span>
      <textarea rows="6" dir="auto" bind:value={pasted} placeholder="Hold here and choose Paste"></textarea>
    </label>
    <div class="row">
      <button class="primary" disabled={!pasted.trim()} onclick={saveReply}>Save the reply</button>
      <button onclick={() => { pasting = false; pasted = notice = ''; }}>Cancel</button>
    </div>
  {/if}
  <div aria-live="polite">
    {#if answer}<p class="answer" dir="auto">{answer}</p>{/if}
    {#if notice}<p class={{ muted: !!answer }}>{notice}</p>{/if}
  </div>
</section>

{#snippet versions()}
  <EditMenu label="Choose translations" title="Translations" about="These are used in the whole app.">
    <VersionList on={translations} toggle={toggleTranslation} locked={(id) => isLast(translations, id)} />
  </EditMenu>
{/snippet}

{#snippet head(title: string, edit?: Snippet)}
  <div class="head">
    <div class="title"><h2>{title}</h2>{@render edit?.()}</div>
    <button aria-label={view.split ? 'Put this under the verse' : 'Put this beside the verse'} onclick={() => toggle('split')}>
      <Icon name={view.split ? 'rows' : 'columns'} size={18} />{view.split ? 'Under' : 'Beside'}
    </button>
  </div>
{/snippet}

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.25rem 0.75rem; }
  .title { display: flex; align-items: center; gap: 0.5rem; }
  .head > button { display: inline-flex; align-items: center; gap: 0.4rem; min-height: 2.3rem; padding: 0 0.8rem; color: var(--muted); font-size: 0.88rem; }
  .translation { align-content: start; }
  .feedback { padding: 0.75rem 0.9rem; border-radius: 6px; background: var(--bg); }
  .feedback p, .answer { white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
