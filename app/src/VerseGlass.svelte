<script lang="ts">
  import Icon from './Icon.svelte';
  import { phone } from './phone';
  import { howRead, isPlaying, reading, toggle } from './player.svelte';
  import { study } from './study.svelte';
  import { language, type Verse } from './api';

  /** A verse over its picture: the original, with the word being learned picked out, or what the learner chose to see. */
  let { verse, learning, original = true, translated = [] }: {
    verse: Verse;
    learning?: string;
    original?: boolean;
    translated?: { id: string; lang: string; text: string | undefined }[];
  } = $props();

  let box = $state<HTMLElement>();
  let text = $state<HTMLElement>();

  // A long verse scrolls inside its panel: keep the word being read or learned in sight.
  $effect(() => {
    const shown = spoken ?? verse.words.findIndex((w) => w.lemma_id === learning);
    const word = text?.children[shown] as HTMLElement | undefined;
    if (box && word) box.scrollTop = word.offsetTop - (box.clientHeight - word.offsetHeight) / 2;
  });

  const spoken = $derived(reading.verse === verse.id ? reading.word : undefined);
  const playing = $derived(reading.playing && reading.verse === verse.id);
</script>

<div class={['glass', { reading: !learning }]}>
  <div class="title">
    <h2>{study.title(verse.id)}</h2>
    <!-- On a phone the player is hidden while the new words need its place. -->
    {#if learning && phone.current && howRead(verse) !== 'none'}
      <button class="icon" aria-label={playing ? 'Pause' : 'Listen to the verse'} onclick={() => reading.toggle(verse)}><Icon name={playing ? 'pause' : 'play'} size={18} /></button>
    {/if}
  </div>
  <div class="texts" bind:this={box}>
  {#if original}<p class={{ long: verse.words.length > 16 }} lang={language(verse.words[0]!.lemma_id)} bind:this={text}>
    {#each verse.words as word, i (word.n)}
      <button
        class={['plain', { learning: word.lemma_id === learning, spoken: spoken === i || isPlaying(word.audio) }]}
        aria-label="Hear {word.text}" disabled={!word.audio} onclick={() => toggle(word.audio!)}
      >{word.text}</button>{' '}
    {/each}
  </p>{/if}
  {#each translated as { id, lang, text } (id)}{#if text}<p class={['translated', { long: text.length > 220 }]} {lang}>{text}</p>{/if}{/each}
  </div>
</div>

<style>
  .glass {
    position: relative;
    margin: 0.75rem;
    padding: 0.7rem 0.9rem 0.9rem;
    border: 1px solid rgb(255 255 255 / 0.22);
    border-radius: 14px;
    background: rgb(10 18 40 / 0.62);
    -webkit-backdrop-filter: blur(12px) saturate(1.2);
    backdrop-filter: blur(12px) saturate(1.2);
    color: #fff;
  }
  /* A long verse stays clear of the button in the picture's corner. */
  .reading { margin-top: 3.7rem; }
  .title { display: flex; align-items: center; justify-content: space-between; min-height: 2rem; }
  h2 { font: 600 1.05rem ui-serif, Georgia, serif; }
  .title button { min-height: 2.4rem; width: 2.4rem; border: 0; border-radius: 50%; background: rgb(255 255 255 / 0.2); color: #fff; }
  .texts { position: relative; display: grid; gap: 0.5rem; }
  p { font-size: 1.75rem; line-height: 1.6; text-align: center; }
  .long { font-size: 1.35rem; }
  /* The longest verses would push the new word off a phone's screen. */
  @media (max-width: 44rem) {
    .texts { max-height: min(30dvh, 100dvh - 34rem); overflow-y: auto; }
    p { font-size: 1.6rem; line-height: 1.5; }
    .long { font-size: 1.3rem; }
    /* The place is at the top of the screen already, and the verse is the only thing to read. */
    .reading .title { display: none; }
    .reading .texts { max-height: 42dvh; }
  }
  .translated { font-size: 1.1rem; line-height: 1.55; }
  .translated[lang='ar'] { font-size: 1.4rem; line-height: 1.75; }
  .translated.long { font-size: 1rem; }
  .translated.long[lang='ar'] { font-size: 1.2rem; }
  p button { min-height: 0; padding: 0 0.2rem; border: 0; border-radius: 8px; background: none; color: inherit; line-height: inherit; }
  p button:disabled { opacity: 1; }
  p button.learning { background: var(--gold); color: #2b1f00; }
  p button.spoken:not(.learning) { background: rgb(255 255 255 / 0.28); }
  p button.spoken.learning { outline: 2px solid #fff; }
</style>
