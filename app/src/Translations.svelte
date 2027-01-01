<script lang="ts">
  import { language, type Verse } from './api';
  import { languages, translations } from './view.svelte';

  /** The verse in each translation the learner chose. */
  let { verse }: { verse: Verse } = $props();

  const own = $derived<Record<string, string>>({ arabic: verse.arabic, english: verse.english, coptic: verse.coptic });
  const shown = $derived(
    languages.flatMap(({ lang, versions }) => versions.filter(([id]) => translations[id]).map(([id, name]) => ({ id, lang, name, text: own[id] ?? verse.others[id] }))),
  );
</script>

<div class="translations">
  {#each shown as { id, lang, name, text } (id)}
    <section>
      <h3 class="muted" {lang}>{name}</h3>
      {#if text}<p {lang}>{text}</p>
      {:else if lang === 'cop' && language(verse.words[0]!.lemma_id) !== 'grc'}<p class="muted small">Coptic is here only for the New Testament.</p>
      {:else}<p class="muted small">This translation leaves the verse out.</p>{/if}
    </section>
  {/each}
</div>

<style>
  .translations { display: grid; gap: 1.1rem; }
  section { min-width: 0; }
  h3 { margin-bottom: 0.2rem; font-size: 0.85rem; }
  section p { overflow-wrap: break-word; }
  p[lang='ar'] { font-size: 1.45rem; line-height: 1.9; }
  p[lang='en'] { font-size: 1.15rem; line-height: 1.65; }
  p[lang='cop'] { font-size: 1.25rem; line-height: 1.8; }
  @media (max-width: 44rem) {
    :global(.split) p[lang='ar'] { font-size: 1.25rem; line-height: 1.8; }
    :global(.split) p[lang='en'] { font-size: 1.02rem; line-height: 1.55; }
    :global(.split) p[lang='cop'] { font-size: 1.08rem; line-height: 1.7; }
  }
</style>
