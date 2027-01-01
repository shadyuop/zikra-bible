<script lang="ts">
  import { view } from './view.svelte';
  import { language, type Word } from './api';
  import { caseOf } from './greek';

  let { word }: { word: Word } = $props();
  const byCase = $derived(view.cases && language(word.lemma_id) === 'grc');
</script>

<!-- No spaces between the parts: they are one word. -->
<span lang={language(word.lemma_id)}>{#each word.parts as part}<span class={[byCase ? (caseOf(word.morph) ?? 'caseless') : part.kind, (view.colours || byCase) && 'coloured']}>{part.text}</span>{/each}</span>
