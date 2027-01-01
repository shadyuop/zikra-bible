<script lang="ts">
  import Icon from './Icon.svelte';
  import { languages, toggleTranslation, translations, type Translation } from './view.svelte';

  let open = $state(false);
  let box = $state<HTMLElement>();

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
      {#each languages as { lang, name, english, versions } (lang)}
        <fieldset>
          <legend><span lang={lang === 'ar' ? 'ar' : 'en'}>{name}</span>{#if english}<small>{english}</small>{/if}</legend>
          {#each versions as [id, version, about] (id)}
            <label>
              <input type="checkbox" checked={translations[id]} disabled={only(id)} onchange={() => toggleTranslation(id)} />
              <span><strong {lang}>{version}</strong><small class="muted">{about}</small></span>
            </label>
          {/each}
        </fieldset>
      {/each}
    </div>
  {/if}
</div>

<style>
  .languages { position: relative; margin-inline-start: auto; }
  button { border-color: transparent; background: none; color: var(--muted); }
  .menu { position: absolute; top: calc(100% + 0.5rem); right: 0; display: grid; gap: 0.9rem; width: min(19rem, calc(100vw - 2rem)); max-height: calc(100dvh - 6rem); padding: 1rem; overflow-y: auto; box-shadow: 0 18px 50px rgb(15 28 60 / 0.22); }
  label { display: flex; align-items: center; gap: 0.8rem; min-height: 2.9rem; cursor: pointer; }
  fieldset { min-width: 0; margin: 0; padding: 0; border: 0; }
  legend { display: inline-flex; align-items: center; gap: 0.5rem; margin-bottom: 0.2rem; padding: 0.15rem 0.8rem; border-radius: 1rem; background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  label span { display: grid; line-height: 1.35; }
  input { width: 1.25rem; height: 1.25rem; accent-color: var(--accent); }
  strong { font-size: 1.1rem; direction: ltr; text-align: left; }
  @media (max-width: 44rem) { .languages { position: absolute; right: 0.5rem; top: calc(0.4rem + env(safe-area-inset-top)); } .menu { right: 0.25rem; max-height: calc(100dvh - var(--tabs) - 5rem); } }
</style>
