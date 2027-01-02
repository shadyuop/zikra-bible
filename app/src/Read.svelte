<script lang="ts">
  import Icon from './Icon.svelte';
  import Sheet from './Sheet.svelte';
  import { phone } from './phone';
  import EditMenu from './EditMenu.svelte';
  import VersionList from './VersionList.svelte';
  import NewWords from './NewWords.svelte';
  import Translate from './Translate.svelte';
  import VerseGlass from './VerseGlass.svelte';
  import VerseText from './VerseText.svelte';
  import WordDetails from './WordDetails.svelte';
  import { language, mediaUrl } from './api';
  import { expect, howRead, reading, speeds } from './player.svelte';
  import { study } from './study.svelte';
  import { swipe } from './swipe';
  import { inTranslations, onPicture, toggleOnPicture, view } from './view.svelte';

  let { openTopic }: { openTopic: (id: string) => void } = $props();

  const verse = $derived(study.verse);
  const previous = $derived(study.neighbour(-1));
  const next = $derived(study.neighbour(1));
  const newWords = $derived(new Set(verse.words.map((w) => w.lemma_id).filter((id) => study.isNew(id))).size);

  // Each verse starts with its new words, if it has any and they are wanted.
  let skipped = $state('');
  const previewing = $derived(view.newWords && newWords > 0 && skipped !== verse.id);

  /** The word that NewWords shows now. */
  const learning = $derived(verse.words.find((w) => study.isNew(w.lemma_id))?.lemma_id);

  let selected = $state<{ verse: string; n: number }>();
  const word = $derived(selected?.verse === verse.id ? verse.words.find((w) => w.n === selected!.n) : undefined);
  let missingScene = $state('');
  const scene = $derived(missingScene === verse.id ? null : verse.scene);

  const translated = $derived(inTranslations(verse, onPicture).filter((t) => t.text));

  const heard = $derived(howRead(verse));
  $effect(() => expect(verse));
  const playing = $derived(reading.playing && reading.verse === verse.id);
  const wholeChapter = $derived(verse.readings.some((r) => r.end !== undefined));
  const loading = $derived(playing && reading.loading);
  const speedName = $derived(speeds.find(([s]) => s === reading.speed)![1]);
  const nextSpeed = () => reading.setSpeed(speeds[(speeds.findIndex(([s]) => s === reading.speed) + 1) % speeds.length]![0]);
  const clock = (seconds: number) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, '0')}`;

  // Turning them on shows this verse's new words, even if they were skipped before.
  $effect(() => {
    if (!view.newWords) skipped = '';
  });

  // Leaving a verse stops its recording.
  $effect(() => {
    verse.id;
    return () => reading.stop();
  });

  async function move(step: 1 | -1) {
    const verse = step === 1 ? next : previous;
    if (!verse) return;
    await study.goTo(verse);
    scrollTo(0, 0);
  }

  /** As a page turns: to the right in Hebrew, to the left in Greek. */
  function swiped(to: 'left' | 'right') {
    const forward = language(verse.words[0]!.lemma_id) === 'he' ? 'right' : 'left';
    move(to === forward ? 1 : -1);
  }

  function onkeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement;
    if (event.metaKey || event.ctrlKey || event.altKey || target.closest('input, textarea, select')) return;
    if (event.key === 'ArrowLeft' && previous) move(-1);
    else if (event.key === 'ArrowRight' && next) move(1);
    else if (event.key === ' ' && heard !== 'none' && !target.closest('button, summary')) reading.toggle(verse);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<div class={['layout', { previewing, split: view.split && !previewing, rtl: language(verse.words[0]!.lemma_id) === 'he' }]} {@attach swipe(swiped)}>
  <div class="stack main">
    {#if study.cameFrom}
      <div><button class="with-icon" onclick={() => study.goTo(study.cameFrom!)}><Icon name="previous" size={18} />Back to {study.title(study.cameFrom)}</button></div>
    {/if}
    {#if previewing}
      <NewWords {verse} done={() => (skipped = verse.id)} />
    {:else}
      <section class="panel verse" aria-label={study.title(verse.id)}>
        <VerseText {verse} selected={word?.n} select={(n) => (selected = { verse: verse.id, n })} />
      </section>
      {#if view.newWords && newWords}
        <div><button class="link" onclick={() => (skipped = '')}>Study the {newWords} new {newWords === 1 ? 'word' : 'words'}</button></div>
      {/if}
      {#key verse.id}<Translate {verse} />{/key}
    {/if}
  </div>

  <aside class="stack">
    <section class="scene" aria-label="Picture and recording">
      <div class="picture">
        {#if scene}
          <img src={mediaUrl(scene.file)} alt={scene.alt} width="1200" height="900" onerror={() => (missingScene = verse.id)} />
        {/if}
        {#if previewing}<VerseGlass {verse} {learning} />
        {:else if onPicture.original || translated.length}<VerseGlass {verse} original={onPicture.original ?? false} {translated} />
        {:else}<p>{study.title(verse.id)}</p>{/if}
        {#if !previewing}
          <EditMenu over label="Edit what is written on the picture" title="Write on the picture" about="Turn them all off to see only the picture.">
            <VersionList on={onPicture} toggle={toggleOnPicture} first={{ id: 'original', name: 'Hebrew or Greek', about: 'The original' }} />
          </EditMenu>
        {/if}
      </div>
      <div class="player">
      <div class="controls">
        <button class="icon" aria-label="Previous verse" disabled={!previous} onclick={() => move(-1)}><Icon name="previous" /></button>
        <button class="primary with-icon listen" disabled={heard === 'none'} onclick={() => reading.toggle(verse)}>
          <Icon name={playing ? 'pause' : 'play'} size={18} />
          {heard === 'none' ? 'No recording' : loading ? 'Loading…' : playing ? 'Pause' : 'Listen'}
        </button>
        <button class="icon" aria-label="Next verse" disabled={!next} onclick={() => move(1)}><Icon name="next" /></button>
        {#if phone.current && heard !== 'none'}
          <button class="speed" aria-label="Reading speed: {speedName}. Change" onclick={nextSpeed}>{speedName}<small>{reading.speed}×</small></button>
        {/if}
      </div>
      {#if heard !== 'none'}
        <div class="reader">
          <div class="position">
            <input
              type="range" aria-label="Position in the reading" min="0" max={reading.duration || 1} step="0.01"
              disabled={!reading.duration} value={reading.time} oninput={(e) => reading.seek(e.currentTarget.valueAsNumber)}
            />
            <span class="muted small">{clock(reading.time)} / {reading.duration ? clock(reading.duration) : '–:––'}</span>
          </div>
          {#if !phone.current}
            <div class="speeds" role="group" aria-label="Reading speed">
              {#each speeds as [speed, label] (speed)}
                <button aria-pressed={reading.speed === speed} onclick={() => reading.setSpeed(speed)}>{label} <small>{speed}×</small></button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
      </div>
      {#if loading && wholeChapter}
        <p class="voice muted small" role="status">Downloading this verse’s reading. The whole chapter is then saved for listening offline. <button class="link small" onclick={() => reading.byWords(verse)}>Hear it word by word meanwhile</button></p>
      {/if}
      {#if heard === 'words'}
        <p class="voice muted small">
          No one has recorded this verse, so a computer voice reads it word by word.
          {#if verse.words.some((w) => !w.audio)}Words without a recording are skipped.{/if}
        </p>
      {/if}
    </section>
    {#if !previewing}
      {#if word && phone.current}
        <Sheet label="Word details" close={() => (selected = undefined)}><WordDetails {word} {openTopic} /></Sheet>
      {:else if word}
        <WordDetails {word} {openTopic} />
      {:else if !phone.current}
        <p class="panel muted">Choose a word to see its meaning, grammar and related Arabic.</p>
      {/if}
    {/if}
  </aside>
</div>

<style>
  /* Up and down stay with the browser; sideways turns to another verse. */
  .layout { touch-action: pan-y pinch-zoom; display: grid; grid-template-columns: minmax(0, 1fr) 23rem; gap: 1.25rem; align-items: start; }
  .verse { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 1.25rem; min-height: 21rem; padding: 1.25rem 1.5rem 1.25rem 1rem; }
  /* The original on the side where its lines start, with its translation next to it. */
  .split .main { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); align-items: stretch; }
  .split .main > :global(*) { grid-column: 1 / -1; order: 1; }
  .split .main > .verse, .split .main > :global(.translation) { grid-column: auto; order: 0; }
  .split.rtl .main > :global(.translation) { order: -1; }
  .split .verse { grid-template-columns: minmax(0, 1fr); align-content: start; gap: 0.9rem; padding: 1rem; }
  .scene { border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface); }
  /* It grows to hold a long verse written over it. */
  .picture { position: relative; display: grid; align-items: end; aspect-ratio: 4 / 3; border-radius: calc(var(--radius) - 1px) calc(var(--radius) - 1px) 0 0; background: linear-gradient(#23345c, #5b6f9a); }
  .picture img { position: absolute; inset: 0; width: 100%; height: 100%; border-radius: inherit; object-fit: cover; }
  .previewing .picture { min-height: 17rem; aspect-ratio: auto; }
  .picture > p {
    position: absolute;
    inset: auto 0 0;
    padding: 2.5rem 1.1rem 0.8rem;
    background: linear-gradient(transparent, rgb(8 14 30 / 0.75));
    color: #fff;
    font: 600 1.35rem ui-serif, Georgia, serif;
  }
  .controls { display: flex; gap: 0.5rem; padding: 0.75rem; }
  .reader { display: grid; gap: 0.6rem; padding: 0 0.75rem 0.75rem; }
  .position { display: flex; align-items: center; gap: 0.6rem; font-variant-numeric: tabular-nums; }
  .position input { flex: 1; min-width: 0; accent-color: var(--accent); }
  .speeds { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.25rem; padding: 0.25rem; border-radius: 12px; background: var(--sunken); }
  .speeds button { min-height: 2.1rem; padding: 0 0.25rem; border-color: transparent; border-radius: 9px; background: none; font-size: 0.9rem; white-space: nowrap; }
  .speeds button[aria-pressed='true'] { background: var(--surface); box-shadow: 0 1px 4px rgb(20 35 70 / 0.18); }
  .speeds small { color: var(--muted); font-weight: 400; }
  .voice { padding: 0 0.9rem 0.75rem; }
  .listen { flex: 1; justify-content: center; }
  @media (max-width: 60rem) {
    .layout { grid-template-columns: minmax(0, 1fr); }
    .picture { aspect-ratio: 16 / 9; }
    /* The picture first, as the start of the verse; the details of a word stay close below the text. */
    .layout, aside, .main { display: flex; flex-direction: column; align-items: stretch; }
    aside, .main { display: contents; }
    .scene { order: -2; }
    .verse { order: -1; }
    .layout.split { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); align-items: stretch; }
    .split .main { display: contents; }
    .split aside > :global(*) { grid-column: 1 / -1; order: 1; }
    .split .main > .verse, .split .main > :global(.translation) { order: -1; }
    .split.rtl .main > :global(.translation) { order: -2; }
    .split aside > .scene { order: -4; }
  }
  /* In a short window the new word comes first, so that its two choices need no scrolling. */
  @media (min-width: 44.01rem) and (max-width: 60rem) and (max-height: 58rem) { .previewing .scene { order: 1; } }
  @media (max-width: 44rem) {
    .layout { gap: 0.9rem; }
    /* The end of the page stays clear of the player. */
    :global(main:has(.layout)) { margin-bottom: var(--player); }
    .scene { margin: -1rem -1rem 0; border: 0; border-radius: 0; background: none; }
    .picture { min-height: max(17rem, 62.5vw); aspect-ratio: auto; border-radius: 0; }
    .picture > p { display: none; }
    .voice { padding: 0.6rem 1rem 0; }
    .verse { grid-template-columns: minmax(0, 1fr); gap: 0.9rem; min-height: 0; padding: 0.9rem; }
    /* The buttons need the whole width, so the verse's panel lets go of them. */
    .split .verse { display: contents; }
    .player {
      position: fixed;
      inset: auto 0 var(--tabs);
      z-index: 2;
      display: flex;
      flex-direction: column-reverse;
      justify-content: center;
      min-height: var(--player);
      border-top: 1px solid var(--line);
      background: var(--surface);
    }
    .controls { padding: 0.1rem 0.75rem 0.5rem; }
    .reader { padding: 0.35rem 1rem 0; }
    .position { font-size: 0.85rem; }
    .speed { display: grid; align-content: center; width: 4.4rem; padding: 0; font-size: 0.85rem; line-height: 1.15; }
    .speed small { color: var(--muted); }
    /* New words come one at a time and need the whole screen. */
    .previewing { padding-bottom: 0; }
    .previewing .picture { min-height: 13rem; }
    .previewing :is(.player, .voice) { display: none; }
  }
</style>
