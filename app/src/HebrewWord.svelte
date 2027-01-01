<script lang="ts">
  import { view } from './view.svelte';
  import type { Word } from './api';

  let { word }: { word: Word } = $props();
</script>

<!-- No spaces between the parts: they are one word. -->
<span lang="he">{#each word.parts as part}<span class={[part.kind, view.colours && 'coloured']}>{part.text}</span>{/each}</span>
