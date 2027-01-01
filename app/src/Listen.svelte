<script lang="ts">
  import Icon from './Icon.svelte';
  import { isPlaying, toggle } from './player.svelte';
  import type { Recording } from './api';

  let { recording, label, compact = false }: { recording: Recording | null; label: string; compact?: boolean } = $props();
  const playing = $derived(isPlaying(recording));
</script>

{#if recording}
  <button
    class={[compact ? 'icon' : 'with-icon', { playing }]}
    aria-label={compact ? (playing ? 'Stop' : label) : undefined}
    onclick={() => toggle(recording)}
  >
    <Icon name={playing ? 'stop' : 'sound'} size={18} />{#if !compact}{playing ? 'Stop' : label}{/if}
  </button>
{/if}

<style>
  .playing { border-color: var(--gold); background: var(--gold-soft); }
</style>
