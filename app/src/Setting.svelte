<script lang="ts">
  import Icon, { type IconName } from './Icon.svelte';
  import Track from './Track.svelte';

  /** One thing to switch on or off in the settings. */
  let { icon, label, about, on, toggle, locked = false }: {
    icon?: IconName;
    label: string;
    about: string;
    on: boolean;
    toggle: () => void;
    locked?: boolean;
  } = $props();
</script>

<button role="switch" aria-checked={on} disabled={locked} onclick={toggle}>
  {#if icon}<Icon name={icon} size={22} />{/if}
  <span class="what">{label}<small class="muted">{about}</small></span>
  <Track {on} />
</button>

<style>
  button { display: flex; align-items: center; gap: 0.9rem; width: 100%; min-height: 3.6rem; padding: 0.5rem 0; border: 0; border-radius: 0; background: none; text-align: start; }
  button:not(:last-child) { border-bottom: 1px solid var(--line); }
  /* The last one on has to stay, but it is as readable as the others. */
  button:disabled { opacity: 1; }
  button:disabled :global(.track) { opacity: 0.45; }
  button :global(svg) { color: var(--accent); }
  .what { flex: 1; display: grid; line-height: 1.35; }
</style>
