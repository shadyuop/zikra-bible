<script lang="ts">
  import Icon from './Icon.svelte';
  import { arabicUnder, language, type Verse } from './api';
  import { isPlaying, reading } from './player.svelte';
  import { showArabic, showEnglish, toggle, translations, view } from './view.svelte';

  /** The verse to read, with its translations and nothing to study. */
  let { verse, selected, select }: { verse: Verse; selected: number | undefined; select: (n: number) => void } = $props();

  const original = $derived(language(verse.words[0]!.lemma_id));
  const spoken = $derived(reading.verse === verse.id ? reading.word : undefined);
  const several = $derived(translations.mushtaraka || translations.hayat);
  const shown = $derived(
    [
      { on: translations.arabic, lang: 'ar', name: several ? 'فان دايك' : 'العربية', text: verse.arabic, none: 'The Van Dyck leaves this verse out.' },
      { on: translations.mushtaraka, lang: 'ar', name: 'المشتركة', text: verse.mushtaraka, none: '' },
      { on: translations.hayat, lang: 'ar', name: 'كتاب الحياة', text: verse.hayat, none: '' },
      { on: translations.english, lang: 'en', name: 'English', text: verse.english, none: 'The World English Bible leaves this verse out.' },
      {
        on: translations.coptic, lang: 'cop', name: 'Ϯⲙⲉⲧⲣⲉⲙⲛ̀ⲭⲏⲙⲓ', text: verse.coptic,
        none: original === 'grc' ? 'The Coptic text leaves this verse out.' : 'Coptic is here only for the New Testament.',
      },
    ].filter((t) => t.on),
  );
</script>

<p class={['original', { glossed: view.under }]} lang={original}>
  {#each verse.words as word, i (word.n)}
    <button
      class={['plain', { spoken: spoken === i || isPlaying(word.audio) }]}
      aria-pressed={selected === word.n} onclick={() => select(word.n)}
    >{word.text}{#if view.under}
        {#if showArabic() && arabicUnder(word)}<span class="under" lang="ar">{arabicUnder(word)}</span>{/if}
        {#if showEnglish(arabicUnder(word))}<span class="under" lang="en" dir="ltr">{word.gloss}</span>{/if}
      {/if}</button>{' '}
  {/each}
</p>

<div class={['translations', { beside: view.beside }]}>
  {#each shown as { lang, name, text, none } (name)}
    <section>
      <h3 class="muted" {lang}>{name}</h3>
      {#if text}<p {lang}>{text}</p>{:else}<p class="muted small">{none}</p>{/if}
    </section>
  {/each}
</div>

<div class="options" role="group" aria-label="Show while reading">
  <button aria-pressed={view.scene} onclick={() => toggle('scene')}><Icon name="picture" size={18} />Picture</button>
  <button aria-pressed={view.under} onclick={() => toggle('under')}><Icon name="letters" size={18} />Word by word</button>
  {#if shown.length > 1}
    <button aria-pressed={view.beside} onclick={() => toggle('beside')}><Icon name="columns" size={18} />Side by side</button>
  {/if}
</div>

<style>
  .options { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .options button { display: inline-flex; align-items: center; gap: 0.4rem; min-height: 2.3rem; padding: 0 0.8rem; font-size: 0.88rem; }
  .options button[aria-pressed='false'] { color: var(--muted); }
  .original { font-size: 2.3rem; line-height: 1.75; }
  .original button { min-height: 0; padding: 0 0.12rem; border: 0; border-radius: 8px; background: none; line-height: 1.4; }
  .original button:hover { background: var(--sunken); }
  .original button.spoken { background: var(--gold-soft); }
  .original button[aria-pressed='true'] { background: var(--accent-soft); }
  .glossed { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 0.7rem 0.5rem; }
  .glossed button { display: grid; justify-items: center; padding: 0.1rem 0.3rem 0.3rem; }
  .under { max-width: 9rem; font: 0.88rem/1.35 system-ui, sans-serif; color: var(--muted); overflow-wrap: anywhere; }
  .under[lang='ar'] { font: 1.1rem/1.6 var(--arabic); color: var(--text); }
  .translations { display: grid; gap: 1.1rem; padding-top: 1.1rem; border-top: 1px solid var(--line); }
  .beside { grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr)); gap: 1.1rem 1.75rem; }
  /* Each language starts from its own side of the page. */
  .beside section:has([lang='ar']) { order: 1; }
  section { min-width: 0; }
  h3 { margin-bottom: 0.2rem; font-size: 0.85rem; }
  section p { overflow-wrap: break-word; }
  p[lang='ar'] { font-size: 1.45rem; line-height: 1.9; }
  p[lang='en'] { font-size: 1.15rem; line-height: 1.65; }
  p[lang='cop'] { font-size: 1.25rem; line-height: 1.8; }
  @media (max-width: 44rem) {
    .original { font-size: 1.95rem; line-height: 1.7; }
    .glossed { gap: 0.5rem 0.25rem; }
    .beside { grid-template-columns: repeat(auto-fit, minmax(8.5rem, 1fr)); gap: 1rem 1.1rem; }
    .beside:has(section:nth-child(3)) section:has([lang='ar']) { grid-column: 1 / -1; }
    /* English or Coptic shares a line only with the other. */
    .beside:has(section:nth-child(3)):not(:has(h3[lang='en']):has(h3[lang='cop'])) section { grid-column: 1 / -1; }
    .beside p[lang='ar'] { font-size: 1.25rem; line-height: 1.8; }
    .beside p[lang='en'] { font-size: 1.02rem; line-height: 1.6; }
    .beside p[lang='cop'] { font-size: 1.08rem; line-height: 1.7; }
  }
</style>
