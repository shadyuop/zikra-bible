<script lang="ts">
  import Icon from './Icon.svelte';
  import { toggleTranslation, translations, type Translation } from './view.svelte';

  let open = $state(false);
  let box = $state<HTMLElement>();

  const choices: [Translation, string, string, string][] = [
    ['arabic', 'فان دايك', 'ar', 'Arabic, Van Dyck'],
    ['mushtaraka', 'المشتركة', 'ar', 'Arabic, Good News 2025'],
    ['hayat', 'كتاب الحياة', 'ar', 'Arabic, Biblica'],
    ['english', 'English', 'en', 'World English Bible'],
    ['coptic', 'Ϯⲙⲉⲧⲣⲉⲙⲛ̀ⲭⲏⲙⲓ', 'cop', 'Coptic, whole verses of the New Testament'],
  ];
  const only = (id: Translation) => translations[id] && Object.values(translations).filter(Boolean).length === 1;
</script>

<svelte:window
  onclick={(e) => { if (open && !box?.contains(e.target as Node)) open = false; }}
  onkeydown={(e) => { if (e.key === 'Escape') open = false; }}
/>

<div class="languages" bind:this={box}>
  <button class="icon" aria-label="Translations" title="Translations" aria-expanded={open} onclick={() => (open = !open)}><Icon name="languages" size={22} /></button>
  {#if open}
    <div class="menu panel" role="group" aria-label="Translations to show">
      <h3>Translations to show</h3>
      {#each choices as [id, name, lang, about] (id)}
        <label>
          <input type="checkbox" checked={translations[id]} disabled={only(id)} onchange={() => toggleTranslation(id)} />
          <span><strong {lang}>{name}</strong><small class="muted">{about}</small></span>
        </label>
      {/each}
    </div>
  {/if}
</div>

<style>
  .languages { position: relative; margin-inline-start: auto; }
  button { border-color: transparent; background: none; color: var(--muted); }
  .menu { position: absolute; top: calc(100% + 0.5rem); right: 0; display: grid; gap: 0.25rem; width: min(20rem, calc(100vw - 2rem)); padding: 1rem; box-shadow: 0 18px 50px rgb(15 28 60 / 0.22); }
  label { display: flex; align-items: center; gap: 0.8rem; min-height: 3.2rem; cursor: pointer; }
  label span { display: grid; }
  input { width: 1.25rem; height: 1.25rem; accent-color: var(--accent); }
  strong { font-size: 1.1rem; direction: ltr; text-align: left; }
  @media (max-width: 44rem) { .languages { position: absolute; right: 0.5rem; top: calc(0.4rem + env(safe-area-inset-top)); } .menu { right: 0.25rem; } }
</style>
