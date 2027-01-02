<script lang="ts">
  import Listen from './Listen.svelte';
  import Meanings from './Meanings.svelte';
  import Picture from './Picture.svelte';
  import RelatedArabic from './RelatedArabic.svelte';
  import { parse, topics } from './grammar';
  import { parseGreek } from './greek';
  import { showEnglish, showArabic, underWord } from './view.svelte';
  import { study } from './study.svelte';
  import { arabicUnder, language, marksObject, OBJECT_MARK, vanDyck, type Status, type Word } from './api';

  let { word, openTopic }: { word: Word; openTopic: (id: string) => void } = $props();

  const lemma = $derived(study.lemma(word.lemma_id));
  const english = $derived(underWord(word).english || showEnglish(arabicUnder(word) || marksObject(word)));
  const status = $derived(study.status(word.lemma_id));
  const greek = $derived(language(word.lemma_id) === 'grc');
  const parsed = $derived(greek ? parseGreek(word.morph) : parse(word.morph));
  const related = $derived(topics.filter((t) => parsed.some((p) => p.topics.includes(t.id))));
  const choices: [Status, string][] = [
    ['new', 'New'],
    ['learning', 'Learning'],
    ['known', 'Known'],
  ];
</script>

<section class="panel stack" aria-label="Word details">
  <div class="top">
    <div>
      <p class="hebrew" lang={language(word.lemma_id)}>{word.text}</p>
      <p class="muted">{word.translit}</p>
    </div>
    {#if word.icon}<Picture picture={word.icon} size={84} />{/if}
  </div>
  <div>
    {#if !greek && word.morph.startsWith('A')}<p class="aramaic"><button class="link" onclick={() => openTopic('aramaic')}>Aramaic word</button></p>{/if}
    {#if english}<p class="meaning">{word.gloss}</p>{/if}
    {#if showArabic() && arabicUnder(word)}<p lang="ar" class="arabic">{arabicUnder(word)}</p>{/if}
    {#if showArabic() && marksObject(word)}<p lang="ar" class="mark">{OBJECT_MARK}</p>{/if}
    {#if showArabic() && vanDyck(word) && vanDyck(word) !== arabicUnder(word)}<p class="muted small">Van Dyck: <span lang="ar">{vanDyck(word)}</span></p>{/if}
  </div>
  <div class="row"><Listen recording={word.audio} label="Hear the word" /></div>

  <ul class="parts">
    {#each word.parts as part, i}
      <li><span lang={language(word.lemma_id)} class={['coloured', part.kind]}>{part.text}</span><span>{greek ? parsed.map((p) => p.text).join(' + ') : parsed[i]?.text}</span></li>
    {/each}
  </ul>
  {#if related.length}
    <div class="row topics">
      {#each related as t (t.id)}<button class="link" onclick={() => openTopic(t.id)}>{t.title}</button>{/each}
    </div>
  {/if}

  <p>Dictionary form: <span lang={language(lemma.id)} class="form">{lemma.lemma}</span> {#if english}{lemma.glosses.join('; ')}{/if}</p>
  {#if english}{#key word}<Meanings {lemma} here={word.sense} />{/key}{/if}
  {#if showArabic()}<RelatedArabic {lemma} />{/if}
  {#if lemma.hebrew.length}
    <div>
      <h3>The Hebrew behind it <button class="link small" onclick={() => openTopic('g-hebrew')}>Why?</button></h3>
      <ul class="family">
        {#each lemma.hebrew as id (id)}
          <li><span lang="he" class="form">{study.lemma(id).lemma}</span> {study.lemma(id).glosses.join('; ')}{#if study.status(id) !== 'new'}<span class="tag">you met it</span>{/if}</li>
        {/each}
      </ul>
    </div>
  {/if}
  {#if word.modern}
    <p class="muted small">
      {#if word.modern.text}Modern editions have <span lang="grc">{word.modern.text}</span> “{word.modern.gloss}” here.{:else}Modern editions leave this word out.{/if}
      <button class="link small" onclick={() => openTopic('g-text')}>Why?</button>
    </p>
  {/if}

  {#if lemma.family.length}
    <div>
      <h3>Same family{#if lemma.root}: <span lang="he" class="form">{lemma.root}</span>{/if}</h3>
      <ul class="family">
        {#each lemma.family as id (id)}
          <li><span lang="he" class="form">{study.lemma(id).lemma}</span> {study.lemma(id).glosses.join('; ')}</li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if lemma.kind !== 'name'}
    <div class="row actions" role="group" aria-label="How well you know this word">
      {#each choices as [value, label] (value)}
        <button aria-pressed={status === value} onclick={() => status !== value && study.setStatus(word.lemma_id, value)}>{label}</button>
      {/each}
    </div>
  {/if}
</section>

<style>
  .top { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
  .hebrew { font-size: 2.7rem; line-height: 1.35; text-align: left; }
  .meaning { font-size: 1.25rem; font-weight: 600; }
  .arabic { font-size: 1.4rem; text-align: left; }
  .mark { font-size: 1.1rem; text-align: left; }
  .form { font-size: 1.35rem; }
  .parts { display: grid; gap: 0.3rem; margin: 0; padding: 0.7rem 0.9rem; border-radius: 10px; background: var(--sunken); list-style: none; }
  .parts li { display: grid; grid-template-columns: 5.5rem 1fr; align-items: center; gap: 0.75rem; }
  .parts [lang] { font-size: 1.6rem; line-height: 1.4; }
  .family { margin: 0.25rem 0 0; padding-inline-start: 1.2rem; }
  .topics { gap: 0.25rem 1rem; }
  .topics button { text-align: start; }
  @media (max-width: 44rem) { .actions { bottom: 0; padding-block: 0.5rem 0.9rem; background: var(--surface); } }
</style>
