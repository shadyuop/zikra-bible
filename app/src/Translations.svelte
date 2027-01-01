<script lang="ts">
  import Icon from './Icon.svelte';
  import { language, type Verse } from './api';
  import { toggle, translations, view } from './view.svelte';

  /** The verse in each translation the learner chose. */
  let { verse }: { verse: Verse } = $props();

  const several = $derived(translations.mushtaraka || translations.hayat);
  const shown = $derived(
    [
      { on: translations.arabic, lang: 'ar', name: several ? 'فان دايك' : 'العربية', text: verse.arabic, none: 'The Van Dyck leaves this verse out.' },
      { on: translations.mushtaraka, lang: 'ar', name: 'المشتركة', text: verse.mushtaraka, none: '' },
      { on: translations.hayat, lang: 'ar', name: 'كتاب الحياة', text: verse.hayat, none: '' },
      { on: translations.english, lang: 'en', name: 'English', text: verse.english, none: 'The World English Bible leaves this verse out.' },
      {
        on: translations.coptic, lang: 'cop', name: 'Ϯⲙⲉⲧⲣⲉⲙⲛ̀ⲭⲏⲙⲓ', text: verse.coptic,
        none: language(verse.words[0]!.lemma_id) === 'grc' ? 'The Coptic text leaves this verse out.' : 'Coptic is here only for the New Testament.',
      },
    ].filter((t) => t.on),
  );
</script>

<div class={['translations', { beside: view.beside }]}>
  {#each shown as { lang, name, text, none } (name)}
    <section>
      <h3 class="muted" {lang}>{name}</h3>
      {#if text}<p {lang}>{text}</p>{:else}<p class="muted small">{none}</p>{/if}
    </section>
  {/each}
</div>
{#if shown.length > 1}
  <div><button class="side" aria-pressed={view.beside} onclick={() => toggle('beside')}><Icon name="columns" size={18} />Side by side</button></div>
{/if}

<style>
  .side { display: inline-flex; align-items: center; gap: 0.4rem; min-height: 2.3rem; padding: 0 0.8rem; font-size: 0.88rem; }
  .side[aria-pressed='false'] { color: var(--muted); }
  .translations { display: grid; gap: 1.1rem; }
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
    .beside { grid-template-columns: repeat(auto-fit, minmax(8.5rem, 1fr)); gap: 1rem 1.1rem; }
    .beside:has(section:nth-child(3)) section:has([lang='ar']) { grid-column: 1 / -1; }
    /* English or Coptic shares a line only with the other. */
    .beside:has(section:nth-child(3)):not(:has(h3[lang='en']):has(h3[lang='cop'])) section { grid-column: 1 / -1; }
    .beside p[lang='ar'] { font-size: 1.25rem; line-height: 1.8; }
    .beside p[lang='en'] { font-size: 1.02rem; line-height: 1.6; }
    .beside p[lang='cop'] { font-size: 1.08rem; line-height: 1.7; }
  }
</style>
