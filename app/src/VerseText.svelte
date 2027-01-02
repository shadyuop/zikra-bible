<script lang="ts">
  import WordText from './WordText.svelte';
  import Choices from './Choices.svelte';
  import MeaningList from './MeaningList.svelte';
  import { hold } from './hold';
  import Icon, { type IconName } from './Icon.svelte';
  import Picture from './Picture.svelte';
  import { phone } from './phone';
  import { isPlaying, reading, say, toggle as playOrStop } from './player.svelte';
  import { study } from './study.svelte';
  import { toggle, toggleUnderWords, underWord, underWords, view, type View } from './view.svelte';
  import { caseOf, jobs } from './greek';
  import { language, OBJECT_MARK, type Kind, type Verse, type Word } from './api';

  let { verse, selected, select }: { verse: Verse; selected: number | undefined; select: (n: number) => void } = $props();

  const greek = $derived(language(verse.words[0]!.lemma_id) === 'grc');
  const options = $derived<[keyof View, string, IconName][]>([
    ['pictures', 'Pictures', 'picture'],
    ['colours', 'Colours', 'colours'],
    ['arabic', 'Meaning', 'languages'],
    ['hear', 'Sound', 'sound'],
    ['sounds', 'Pronounce', 'letters'],
    ...(greek ? [['cases', 'Cases', 'grammar'] as [keyof View, string, IconName]] : []),
  ]);
  const byCase = $derived(greek && view.cases);
  const classes: [Kind[], string, string][] = [
    [['verb'], 'Verb', 'فعل'],
    [['noun'], 'Noun', 'اسم'],
    [['name'], 'Name', 'اسم علم'],
    [['adjective', 'number'], 'Adjective, number', 'صفة وعدد'],
    [['preposition'], 'Preposition', 'حرف جر'],
    [['pronoun'], 'Pronoun', 'ضمير'],
    [['and', 'article', 'particle'], 'Small word', 'أداة'],
  ];
  /** What a word is coloured by: the classes of its parts, or its case. */
  const marks = (w: Word): string[] => (byCase ? [caseOf(w.morph) ?? ''] : w.parts.map((p) => p.kind));
  const used = $derived(new Set(verse.words.flatMap(marks)));
  const legend = $derived(
    (byCase ? jobs.map(([id, label, arabic]): [string[], string, string] => [[id], label, arabic]) : classes)
      .filter(([kinds]) => kinds.some((k) => used.has(k))),
  );
  let choosing = $state(false);

  function choose(word: Word) {
    select(word.n);
    // Without internet some words have no recording yet. Only the buttons for hearing say so.
    if (view.hear && word.audio) say(word.audio).catch(() => {});
  }

  let pointed = $state.raw<string[]>();
  /** The word the reader has reached. */
  const spoken = $derived(reading.verse === verse.id ? reading.word : undefined);
</script>

<div class="options" role="group" aria-label="Show with each word">
  {#each options as [option, label, icon] (option)}
    {#if option === 'arabic'}
      <div class="more">
        <button
          aria-pressed={view.arabic} title={phone.current ? 'Hold to choose what it shows' : undefined}
          onclick={() => toggle('arabic')} {@attach hold(() => (choosing = true))}
        ><Icon name={icon} size={22} />{label}</button>
        {#if !phone.current}
          <button class="pencil" aria-label="Choose what Meaning shows" title="Choose what Meaning shows" aria-expanded={choosing} onclick={() => (choosing = !choosing)}><Icon name="edit" size={13} /></button>
        {/if}
        {#if choosing}
          <Choices title="Meaning under the words" about="In one or more of these." close={() => (choosing = false)}>
            <MeaningList on={underWords()} toggle={(id) => { toggleUnderWords(id); if (!view.arabic) toggle('arabic'); }} />
          </Choices>
        {/if}
      </div>
    {:else}
      <button aria-pressed={view[option]} title={option === 'hear' ? 'Hear each word you choose' : undefined} onclick={() => toggle(option)}><Icon name={icon} size={22} />{label}</button>
    {/if}
  {/each}
</div>

<div class="text">
  <div class="words" dir={greek ? 'ltr' : 'rtl'}>
    {#each verse.words as word, i (word.n)}
      {const status = $derived(study.status(word.lemma_id))}
      <div
        class={['word', {
          playing: isPlaying(word.audio) || spoken === i,
          faded: pointed && !marks(word).some((m) => pointed!.includes(m)),
        }]}
      >
        <button class="open plain" aria-pressed={selected === word.n} onclick={() => choose(word)}>
          <span class="hebrew"><WordText {word} /></span>
          {#if view.sounds}<span class="under" dir="ltr">{word.translit}</span>{/if}
          {#if view.pictures}<Picture picture={word.icon} size={phone.current ? 46 : 52} />{/if}
          {#if view.arabic}
            {const under = $derived(underWord(word))}
            {#if under.literal}<span class="under arabic" lang="ar">{under.literal}</span>{/if}
            {#if under.mark}<span class="under mark" lang="ar">{OBJECT_MARK}</span>{/if}
            {#if under.arabic}<span class={['under arabic', { second: under.literal }]} lang="ar">{under.arabic}</span>{/if}
            {#if under.english}<span class="under" lang="en" dir="ltr">{word.gloss}</span>{/if}
          {/if}
          {#if !view.newWords}<!-- Only the verse. -->
          {:else if study.isNew(word.lemma_id)}<span class="dot new" title="New word"></span>
          {:else if status === 'learning'}<span class="dot" title="Learning"></span>{/if}
        </button>
        {#if word.audio && !phone.current}
          <button class={['hear icon', { on: isPlaying(word.audio) }]} aria-label="{isPlaying(word.audio) ? 'Stop' : 'Hear'} {word.text}" onclick={() => playOrStop(word.audio!)}>
            <Icon name={isPlaying(word.audio) ? 'stop' : 'sound'} size={15} />
          </button>
        {/if}
      </div>
    {/each}
  </div>

  {#if !view.colours && !byCase && !view.newWords}<!-- Nothing to explain. -->
  {:else if phone.current}
    <details><summary class="muted small">What the colours {view.newWords ? 'and dots ' : ''}mean</summary>{@render legendItems()}</details>
  {:else}
    {@render legendItems()}
  {/if}
</div>

{#snippet legendItems()}
  <div class="legend">
    {#if view.colours || byCase}
      {#each legend as [kinds, label, arabic] (label)}
        <!-- Pointing at a class picks out its words; the same facts are in each word's details. -->
        <span role="note" class={kinds[0]} onpointerenter={() => (pointed = kinds)} onpointerleave={() => (pointed = undefined)}>
          <i></i>{label} <span lang="ar">{arabic}</span>
        </span>
      {/each}
    {/if}
    {#if view.newWords}
      <span><b class="dot new"></b>New word</span>
      <span><b class="dot"></b>Learning</span>
    {/if}
  </div>
{/snippet}

<style>
  .options { display: grid; align-content: start; gap: 0.35rem; }
  .options button {
    display: grid;
    justify-items: center;
    gap: 0.1rem;
    width: 4.6rem;
    padding: 0.45rem 0.25rem;
    border-color: transparent;
    background: none;
    color: var(--muted);
    font-size: 0.78rem;
  }
  .more { position: relative; display: grid; }
  .more > button { -webkit-touch-callout: none; -webkit-user-select: none; user-select: none; }
  .more .pencil { position: absolute; top: -0.35rem; right: -0.55rem; display: grid; place-items: center; width: 1.6rem; min-height: 1.6rem; padding: 0; border: 1px solid var(--line); border-radius: 50%; background: var(--surface); color: var(--accent); box-shadow: 0 1px 4px rgb(20 35 70 / 0.18); }
  .more .pencil:hover, .more .pencil[aria-expanded='true'] { border-color: var(--accent); background: var(--accent-soft); }
  .options button:hover { background: var(--sunken); }
  .options button[aria-pressed='true'] { background: var(--accent-soft); color: var(--accent); }

  :global(.split) .options { grid-template-columns: none; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 0.25rem; }
  :global(.split) .options button { width: auto; padding-inline: 0; font-size: 0.74rem; }

  .text { display: flex; flex-direction: column; justify-content: space-between; gap: 1.25rem; min-width: 0; }
  .words { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 0.5rem 0.3rem; }
  .word { position: relative; border-radius: 12px; transition: opacity 0.15s, background-color 0.15s; }
  .word.faded { opacity: 0.22; }
  .word.playing { background: var(--gold-soft); }
  .open {
    display: grid;
    justify-items: center;
    gap: 0.15rem;
    min-width: 3.4rem;
    padding: 0.35rem 0.6rem 0.85rem;
    border-color: transparent;
    border-radius: 12px;
    background: none;
  }
  .open:hover { background: var(--sunken); }
  .open[aria-pressed='true'] { border-color: var(--accent); background: var(--accent-soft); }
  .hebrew { font-size: 2.35rem; line-height: 1.5; }
  .under { max-width: 9rem; font-size: 0.85rem; line-height: 1.35; color: var(--muted); }
  .arabic { font-size: 1.05rem; line-height: 1.6; color: var(--text); }
  .second { font-size: 0.92rem; color: var(--muted); }
  .mark { max-width: 5rem; text-wrap: balance; font-size: 0.8rem; line-height: 1.5; }

  /* Appears when the word is pointed at or focused. Touch screens can't point, so it stays. */
  .hear {
    position: absolute;
    inset-block-start: -0.55rem;
    inset-inline-end: -0.2rem;
    width: 1.9rem;
    min-height: 1.9rem;
    border-radius: 50%;
    box-shadow: 0 2px 8px rgb(20 35 70 / 0.18);
    opacity: 0;
    transition: opacity 0.12s;
  }
  .word:hover .hear, .word:focus-within .hear, .hear.on { opacity: 1; }
  .hear:hover { background: var(--gold-soft); }
  @media (hover: none) { .hear { opacity: 1; } }

  .dot { display: inline-block; width: 0.5rem; height: 0.5rem; border: 2px solid var(--accent); border-radius: 50%; }
  .dot.new { border-color: var(--new); background: var(--new); }
  .open .dot { position: absolute; bottom: 0.3rem; left: calc(50% - 0.25rem); }

  .legend { display: flex; flex-wrap: wrap; gap: 0.35rem 1rem; font-size: 0.82rem; color: var(--muted); }
  .legend > span { display: inline-flex; align-items: center; gap: 0.35rem; }
  .legend > [role='note'] { cursor: help; }
  .legend i { width: 0.75rem; height: 0.75rem; border-radius: 4px; background: var(--class); }

  @media (max-width: 44rem) {
    .options { grid-template-columns: none; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 0.25rem; }
    /* No room for a pencil: three dots say that there is more behind it. */
    .more > button::after { content: '⋮'; position: absolute; top: 0.1rem; right: 0.3rem; font-size: 0.9rem; line-height: 1.4; }
    .options button { width: auto; min-height: 3.1rem; padding: 0.3rem 0; font-size: 0.74rem; }
    .words { justify-content: center; gap: 0.35rem 0.15rem; }
    .open { min-width: 3rem; padding: 0.3rem 0.45rem 0.85rem; }
    .hebrew { font-size: 2.15rem; }
    :global(.split) .options { grid-column: 1 / -1; order: -3; }
    :global(.split) .text { order: -1; padding: 0.7rem 0.4rem; border: 1px solid var(--line); border-radius: var(--radius); background: var(--surface); }
    :global(.split) .open { min-width: 0; padding-inline: 0.25rem; }
    :global(.split) .hebrew { font-size: 1.75rem; }
    details .legend { margin-top: 0.6rem; }
    summary { min-height: 2rem; }
  }
</style>
